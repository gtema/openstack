// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// SPDX-License-Identifier: Apache-2.0
//! Persistence and renewal of OAuth2 tokens.
//!
//! Access and refresh token live in `~/.osc/<auth_hash>.refresh`, apart from
//! the Keystone token cache: an expired access token must not take the
//! refresh token with it. Refresh tokens rotate on every use and reusing a
//! spent one revokes the whole session, therefore an exclusive file lock is
//! held from reading the token until its replacement is saved.

use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File, TryLockError};
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use openstack_sdk_auth_core::auth_helper::AuthHelper;
use openstack_sdk_auth_core::{OAuth2Error, OAuth2Tokens, OpenStackOAuth2Flow};
use secrecy::{ExposeSecret, SecretString};
use tempfile::NamedTempFile;
use tokio::sync::Mutex;
use tracing::warn;

/// An access token expiring within this many seconds is renewed.
const EXPIRY_MARGIN: i64 = 30;
/// Waiting for the token lock longer than this is told to the user.
const LOCK_NOTICE_AFTER: Duration = Duration::from_secs(1);
/// Told after a login which cannot be renewed.
const NO_REFRESH_TOKEN: &str = "Warning: no refresh token was issued, you have to log in again \
     when the access token expires. Check that the client may use the `refresh_token` grant, some \
     providers also require `offline_access` in `scope`.";

/// Why a token is requested.
#[derive(Clone, Copy, Debug)]
pub enum Renew<'a> {
    /// Reuse the access token while it is valid.
    IfExpired,
    /// Redeem the refresh token even if the access token is still valid.
    ///
    /// Right after a forced renewal one further call returns the same token,
    /// however much later it comes: connecting and switching the project then
    /// renews once.
    Force,
    /// The server rejected this access token.
    Rejected(&'a SecretString),
}

/// Settings kept with the tokens. None of them is secret.
const LOGIN_VALUES: [&str; 5] = [
    "client_id",
    "oauth2_domain_id",
    "identity_provider",
    "protocol",
    "discovery_endpoint",
];

/// `values`, completed with those of the login.
fn with_login_values(
    values: &HashMap<String, SecretString>,
    tokens: Option<&OAuth2Tokens>,
) -> HashMap<String, SecretString> {
    let mut res: HashMap<String, SecretString> = tokens
        .iter()
        .flat_map(|t| &t.login_values)
        .map(|(k, v)| (k.clone(), SecretString::from(v.as_str())))
        .collect();
    res.extend(values.clone());
    res
}

fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

/// OAuth2 tokens of one cloud connection.
#[derive(Clone, Debug)]
pub struct TokenStore {
    /// Token file. `None` when the auth cache is disabled.
    path: Option<PathBuf>,
    memory: Arc<Mutex<Option<Memory>>>,
    /// The token file the store does not use anymore, except to log out.
    detached: Option<PathBuf>,
    /// The user has been asked for the login values again.
    asked_again: Arc<AtomicBool>,
}

struct Memory {
    tokens: OAuth2Tokens,
    /// Writing the file failed, it may hold a spent refresh token.
    unsaved: bool,
    /// A forced renewal has just been done, the next one is satisfied by it.
    renewed: bool,
}

impl std::fmt::Debug for Memory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("OAuth2Tokens")
    }
}

impl TokenStore {
    /// Store for the connection identified by `auth_hash`. Without `base_dir`
    /// tokens are only kept in memory.
    pub fn new(base_dir: Option<PathBuf>, auth_hash: &str) -> Self {
        Self {
            path: base_dir.map(|dir| dir.join(format!("{auth_hash}.refresh"))),
            memory: Arc::new(Mutex::new(None)),
            detached: None,
            asked_again: Default::default(),
        }
    }

    /// The current tokens in a store which does not use the file anymore. The
    /// refresh token stays with the file: spending it without saving the
    /// rotated one would revoke the session of the next process. A logout still
    /// revokes and removes it.
    pub fn without_file(&self) -> Self {
        let mut tokens = self.tokens();
        if self.path.is_some()
            && let Some(tokens) = &mut tokens
        {
            tokens.refresh_token = None;
        }
        Self {
            path: None,
            memory: Arc::new(Mutex::new(tokens.map(|tokens| Memory {
                tokens,
                unsaved: false,
                renewed: false,
            }))),
            detached: self.path.clone().or_else(|| self.detached.clone()),
            asked_again: self.asked_again.clone(),
        }
    }

    /// Whether the login values were asked again already. Marks them as asked.
    pub fn ask_again_once(&self) -> bool {
        !self.asked_again.swap(true, Ordering::SeqCst)
    }

    /// The current tokens. Does not wait for a renewal in progress.
    pub fn tokens(&self) -> Option<OAuth2Tokens> {
        match self.memory.try_lock() {
            Ok(memory) => self.load(&memory),
            Err(_) => self.read_file(),
        }
    }

    /// Return a usable access token: the stored one, a refreshed one, or one
    /// from an interactive login (only when `helper` has a user).
    pub async fn acquire(
        &self,
        flow: &'static dyn OpenStackOAuth2Flow,
        http_client: &reqwest::Client,
        identity_url: &url::Url,
        values: &HashMap<String, SecretString>,
        renew: Renew<'_>,
        helper: &dyn AuthHelper,
    ) -> Result<OAuth2Tokens, OAuth2Error> {
        let mut memory = self.memory.clone().lock_owned().await;
        // Without the lock the file must not be touched: a rotated refresh
        // token which cannot be saved would be replayed by the next process.
        let mut lock_error = None;
        let (writer, mut lock, locked) = match self.lock(Some(helper)).await {
            Ok(lock) => (self.clone(), lock, true),
            Err(err) => {
                warn!("Cannot use the token file, tokens are not saved: {err}");
                lock_error = Some(err.to_string());
                let memory_only = Self {
                    path: None,
                    memory: self.memory.clone(),
                    detached: None,
                    asked_again: self.asked_again.clone(),
                };
                (memory_only, None, false)
            }
        };
        let stored = self.load(&memory);
        // Values typed in at the login are not asked for again.
        let values = with_login_values(values, stored.as_ref());
        let credential_id = flow.credential_id(identity_url, &values)?;
        let stored = stored.filter(|t| t.credential_id == credential_id);

        let forced = matches!(renew, Renew::Force);
        let login_values: BTreeMap<String, String> = LOGIN_VALUES
            .iter()
            .filter_map(|k| Some((k.to_string(), values.get(*k)?.expose_secret().to_string())))
            .collect();
        if let Some(mut tokens) = stored {
            let same = |m: &Memory| {
                m.tokens.access_token.expose_secret() == tokens.access_token.expose_secret()
            };
            // Without the lock only a refresh token which is not in the file
            // may be spent.
            let may_refresh = locked || memory.as_ref().is_some_and(|m| m.unsaved && same(m));
            let rejected = match renew {
                Renew::IfExpired => false,
                Renew::Force => {
                    let renewed = memory.as_ref().is_some_and(|m| m.renewed && same(m));
                    if renewed && let Some(m) = memory.as_mut() {
                        m.renewed = false;
                    }
                    !renewed
                }
                // Unless another caller has replaced it already.
                Renew::Rejected(stale) => {
                    stale.expose_secret() == tokens.access_token.expose_secret()
                }
            };
            let valid = tokens.expires_at > now() + EXPIRY_MARGIN;
            // Without a user a forced renewal cannot fall back to a login.
            let keep = matches!(renew, Renew::Force)
                && tokens.refresh_token.is_none()
                && !helper.is_interactive();
            if valid && (!rejected || keep) {
                // The user may have corrected what they typed at the login.
                if locked && tokens.login_values != login_values {
                    tokens.login_values = login_values;
                    return Ok(writer.save(&mut memory, tokens).await);
                }
                return Ok(tokens);
            }
            if tokens.refresh_token.is_some() && may_refresh {
                // The server spends the refresh token: redeeming and saving
                // must finish even when the caller is cancelled. The task owns
                // the locks until then.
                let (store, http_client, values) =
                    (writer.clone(), http_client.clone(), values.clone());
                let login_values = login_values.clone();
                let task = tokio::spawn(async move {
                    let res = match flow.refresh(&http_client, &values, &tokens).await {
                        Ok(mut new) => {
                            new.login_values = login_values;
                            let new = store.save(&mut memory, new).await;
                            if let Some(m) = memory.as_mut() {
                                m.unsaved |= !locked;
                                m.renewed = forced;
                            }
                            Ok(Some(new))
                        }
                        Err(OAuth2Error::InvalidGrant(reason)) => {
                            warn!("Refresh token is not usable anymore: {reason}");
                            *memory = None;
                            store.remove().map(|()| None).map_err(Into::into)
                        }
                        // Anything else may be temporary: keep the refresh token.
                        Err(err) => Err(err),
                    };
                    (memory, lock, res)
                });
                let (guard, file_lock, res) = task.await.map_err(io::Error::other)?;
                (memory, lock) = (guard, file_lock);
                if let Some(new) = res? {
                    return Ok(new);
                }
            }
        }

        if !helper.is_interactive() {
            return Err(OAuth2Error::LoginRequired);
        }
        let mut new = flow
            .login(http_client, identity_url, &values, helper)
            .await?;
        new.login_values = login_values;
        if new.refresh_token.is_none() {
            helper.show_message(NO_REFRESH_TOKEN);
        }
        let mut new = writer.save(&mut memory, new).await;
        if let Some(m) = memory.as_mut() {
            m.unsaved |= !locked;
            m.renewed = forced;
        }
        new.fresh_login = true;
        if memory.as_ref().is_some_and(|m| m.unsaved) {
            let reason = lock_error.map(|e| format!(" ({e})")).unwrap_or_default();
            helper.show_message(&format!(
                "The login could not be saved{reason}. The next command requires a new one."
            ));
        }
        drop(lock);
        Ok(new)
    }

    /// The token file, `None` when tokens are only kept in memory.
    pub fn path(&self) -> Option<&std::path::Path> {
        self.path.as_deref()
    }

    /// The saved tokens, which may be expired but renewable. Never contacts the
    /// server.
    pub fn peek(&self) -> Option<OAuth2Tokens> {
        self.read_file()
            .filter(|t| t.refresh_token.is_some() || t.expires_at > now())
    }

    /// Revoke the tokens at the server and forget them. `None` when there was
    /// nothing to revoke, `Some(false)` when the server offers no revocation.
    /// The local copy is deleted even if the server cannot be reached.
    pub async fn revoke(
        &self,
        flow: &dyn OpenStackOAuth2Flow,
        http_client: &reqwest::Client,
        values: &HashMap<String, SecretString>,
    ) -> Result<Option<bool>, OAuth2Error> {
        let mut memory = self.memory.lock().await;
        let file = Self {
            path: self.path.clone().or_else(|| self.detached.clone()),
            ..self.clone()
        };
        let _lock = file.lock(None).await?;
        let mut found: Vec<OAuth2Tokens> = file.load(&memory).into_iter().collect();
        // A detached store may hold another token than its former file.
        if self.detached.is_some()
            && let Some(m) = memory.as_ref()
            && found
                .iter()
                .all(|t| t.access_token.expose_secret() != m.tokens.access_token.expose_secret())
        {
            found.push(m.tokens.clone());
        }
        if found.is_empty() {
            return Ok(None);
        }
        let mut res = Ok(true);
        for tokens in &found {
            let values = with_login_values(values, Some(tokens));
            let revoked = flow.revoke(http_client, &values, tokens).await;
            res = res.and_then(|all| revoked.map(|one| all && one));
        }
        *memory = None;
        file.remove()?;
        res.map(Some)
    }

    /// The former token file of a store which does not use it anymore.
    pub fn detached_path(&self) -> Option<&std::path::Path> {
        self.detached.as_deref()
    }

    /// Exclusive lock across processes, released when the file is dropped.
    /// Polls, so that the async runtime is never blocked.
    async fn lock(&self, helper: Option<&dyn AuthHelper>) -> io::Result<Option<File>> {
        let Some(path) = &self.path else {
            return Ok(None);
        };
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(path.with_extension("refresh.lock"))?;
        let started = Instant::now();
        let mut announced = false;
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Some(file)),
                Err(TryLockError::WouldBlock) => {
                    if !announced && started.elapsed() >= LOCK_NOTICE_AFTER {
                        announced = true;
                        let message = "Waiting for another process to finish the login";
                        match helper.filter(|h| h.is_interactive()) {
                            Some(helper) => helper.show_message(message),
                            None => warn!("{message}"),
                        }
                    }
                    tokio::time::sleep(Duration::from_millis(50)).await;
                }
                Err(TryLockError::Error(err)) => return Err(err),
            }
        }
    }

    fn load(&self, memory: &Option<Memory>) -> Option<OAuth2Tokens> {
        // Another process may have rotated the token, the file is preferred.
        let file = self.read_file();
        match memory {
            Some(m) if self.path.is_none() => Some(m.tokens.clone()),
            // Unless it is older than what could not be written.
            Some(m) if m.unsaved => file
                .filter(|f| f.expires_at > m.tokens.expires_at)
                .or_else(|| Some(m.tokens.clone())),
            _ => file,
        }
    }

    fn read_file(&self) -> Option<OAuth2Tokens> {
        let data = fs::read(self.path.as_ref()?).ok()?;
        serde_json::from_slice(&data)
            .inspect_err(|err| warn!("Ignoring unreadable token file: {err}"))
            .ok()
    }

    /// Atomically replace the token file. The temporary file is created with
    /// owner only permissions.
    async fn write(&self, tokens: &OAuth2Tokens) -> io::Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        let dir = path
            .parent()
            .ok_or_else(|| io::Error::other("token file has no directory"))?;
        fs::create_dir_all(dir)?;
        let mut file = NamedTempFile::new_in(dir)?;
        file.write_all(&serde_json::to_vec(tokens)?)?;
        file.as_file().sync_all()?;
        file.persist(path)?;
        Ok(())
    }

    async fn save(&self, memory: &mut Option<Memory>, tokens: OAuth2Tokens) -> OAuth2Tokens {
        let unsaved = match self.write(&tokens).await {
            Ok(()) => false,
            Err(err) => {
                warn!("Cannot save the tokens, next run requires a new login: {err}");
                // Other processes must not replay the spent refresh token.
                if let Err(err) = self.remove() {
                    warn!("Cannot remove the outdated tokens: {err}");
                }
                true
            }
        };
        *memory = Some(Memory {
            tokens: tokens.clone(),
            unsaved,
            renewed: false,
        });
        tokens
    }

    fn remove(&self) -> io::Result<()> {
        match self.path.as_ref().map(fs::remove_file) {
            Some(Err(err)) if err.kind() != io::ErrorKind::NotFound => Err(err),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use async_trait::async_trait;
    use openstack_sdk_auth_core::auth_helper::{AuthHelperError, Dialoguer, Noop};
    use secrecy::{ExposeSecret, SecretString};

    use super::*;

    #[derive(Default)]
    struct Fake {
        logins: AtomicUsize,
        refreshes: AtomicUsize,
        revoked: AtomicUsize,
        no_refresh_token: bool,
        refresh_error: Option<&'static str>,
    }

    fn tokens(access: &str, refresh: Option<&str>, lifetime: i64) -> OAuth2Tokens {
        OAuth2Tokens {
            credential_id: "cred".into(),
            access_token: SecretString::from(access),
            expires_at: now() + lifetime,
            refresh_token: refresh.map(SecretString::from),
            token_endpoint: "http://as/token".into(),
            revocation_endpoint: None,
            user: None,
            login_values: Default::default(),
            fresh_login: false,
        }
    }

    #[async_trait]
    impl OpenStackOAuth2Flow for Fake {
        fn credential_id(
            &self,
            _: &url::Url,
            values: &HashMap<String, SecretString>,
        ) -> Result<String, OAuth2Error> {
            Ok(values
                .get("client_id")
                .map_or("cred".into(), |v| v.expose_secret().to_string()))
        }

        async fn login(
            &self,
            _: &reqwest::Client,
            url: &url::Url,
            values: &HashMap<String, SecretString>,
            _: &dyn AuthHelper,
        ) -> Result<OAuth2Tokens, OAuth2Error> {
            let n = self.logins.fetch_add(1, Ordering::SeqCst) + 1;
            let refresh = (!self.no_refresh_token).then_some("rt-login");
            let mut t = tokens(&format!("login-{n}"), refresh, 900);
            t.credential_id = self.credential_id(url, values)?;
            Ok(t)
        }

        async fn refresh(
            &self,
            _: &reqwest::Client,
            _: &HashMap<String, SecretString>,
            old: &OAuth2Tokens,
        ) -> Result<OAuth2Tokens, OAuth2Error> {
            let n = self.refreshes.fetch_add(1, Ordering::SeqCst) + 1;
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            match self.refresh_error {
                Some("invalid_grant") => Err(OAuth2Error::InvalidGrant("spent".into())),
                Some(_) => Err(OAuth2Error::Server {
                    status: 503,
                    error: "unavailable".into(),
                }),
                None => {
                    let mut t = tokens(&format!("refreshed-{n}"), Some("rt-new"), 900);
                    t.credential_id = old.credential_id.clone();
                    Ok(t)
                }
            }
        }

        async fn revoke(
            &self,
            _: &reqwest::Client,
            _: &HashMap<String, SecretString>,
            _: &OAuth2Tokens,
        ) -> Result<bool, OAuth2Error> {
            self.revoked.fetch_add(1, Ordering::SeqCst);
            Ok(true)
        }
    }

    async fn run(
        store: &TokenStore,
        flow: &'static Fake,
        renew: Renew<'_>,
        interactive: bool,
    ) -> Result<String, OAuth2Error> {
        let url = url::Url::parse("http://ks/v3").unwrap();
        let helper: Box<dyn AuthHelper> = if interactive {
            Box::new(Dialoguer::default())
        } else {
            Box::new(Noop::default())
        };
        store
            .acquire(
                flow,
                &reqwest::Client::new(),
                &url,
                &HashMap::new(),
                renew,
                &helper,
            )
            .await
            .map(|t| t.access_token.expose_secret().to_string())
    }

    fn store(dir: &tempfile::TempDir) -> TokenStore {
        TokenStore::new(Some(dir.path().to_path_buf()), "hash")
    }

    fn saved(dir: &tempfile::TempDir) -> Option<OAuth2Tokens> {
        store(dir).read_file()
    }

    async fn seed(dir: &tempfile::TempDir, t: OAuth2Tokens) {
        store(dir).write(&t).await.unwrap();
    }

    #[tokio::test]
    async fn login_saves_tokens_with_owner_only_permissions() {
        let dir = tempfile::tempdir().unwrap();
        let flow = fake();
        assert_eq!(
            run(&store(&dir), flow, Renew::IfExpired, true)
                .await
                .unwrap(),
            "login-1"
        );
        assert_eq!(
            saved(&dir).unwrap().refresh_token.unwrap().expose_secret(),
            "rt-login"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let meta = std::fs::metadata(dir.path().join("hash.refresh")).unwrap();
            assert_eq!(meta.permissions().mode() & 0o777, 0o600);
        }
    }

    #[derive(Clone, Default)]
    struct Messages(Arc<std::sync::Mutex<Vec<String>>>);

    #[async_trait]
    impl AuthHelper for Messages {
        fn clone_box(&self) -> Box<dyn AuthHelper> {
            Box::new(self.clone())
        }

        fn show_message(&self, message: &str) {
            self.0.lock().unwrap().push(message.to_string());
        }

        async fn get(&self, _: String, _: Option<String>) -> Result<String, AuthHelperError> {
            Err(AuthHelperError::Other("none".into()))
        }

        async fn get_secret(
            &self,
            _: String,
            _: Option<String>,
        ) -> Result<SecretString, AuthHelperError> {
            Err(AuthHelperError::Other("none".into()))
        }
    }

    async fn login_messages(flow: &'static Fake) -> Vec<String> {
        let dir = tempfile::tempdir().unwrap();
        let messages = Messages::default();
        store(&dir)
            .acquire(
                flow,
                &reqwest::Client::new(),
                &url::Url::parse("http://ks/v3").unwrap(),
                &HashMap::new(),
                Renew::IfExpired,
                &messages,
            )
            .await
            .unwrap();
        messages.0.lock().unwrap().clone()
    }

    #[tokio::test]
    async fn login_without_refresh_token_is_told_to_the_user() {
        let flow = Box::leak(Box::new(Fake {
            no_refresh_token: true,
            ..Default::default()
        }));
        let messages = login_messages(flow).await;
        assert_eq!(messages.len(), 1, "{messages:?}");
        assert!(messages[0].contains("no refresh token"));
        assert!(messages[0].contains("offline_access"));

        assert!(login_messages(fake()).await.is_empty());
    }

    #[tokio::test]
    async fn valid_access_token_is_reused() {
        let dir = tempfile::tempdir().unwrap();
        seed(&dir, tokens("cached", Some("rt"), 900)).await;
        let flow = fake();
        assert_eq!(
            run(&store(&dir), flow, Renew::IfExpired, false)
                .await
                .unwrap(),
            "cached"
        );
        assert_eq!(flow.refreshes.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn expired_access_token_is_refreshed_and_rotation_saved() {
        let dir = tempfile::tempdir().unwrap();
        seed(&dir, tokens("old", Some("rt-old"), -1)).await;
        let flow = fake();
        assert_eq!(
            run(&store(&dir), flow, Renew::IfExpired, false)
                .await
                .unwrap(),
            "refreshed-1"
        );
        assert_eq!(
            saved(&dir).unwrap().refresh_token.unwrap().expose_secret(),
            "rt-new"
        );
    }

    #[tokio::test]
    async fn rejected_token_is_refreshed_unless_already_replaced() {
        let dir = tempfile::tempdir().unwrap();
        seed(&dir, tokens("current", Some("rt"), 900)).await;
        let flow = fake();
        let stale = SecretString::from("older");
        assert_eq!(
            run(&store(&dir), flow, Renew::Rejected(&stale), false)
                .await
                .unwrap(),
            "current"
        );
        let current = SecretString::from("current");
        assert_eq!(
            run(&store(&dir), flow, Renew::Rejected(&current), false)
                .await
                .unwrap(),
            "refreshed-1"
        );
    }

    #[tokio::test]
    async fn forced_renewal_uses_the_refresh_token() {
        let dir = tempfile::tempdir().unwrap();
        seed(&dir, tokens("current", Some("rt"), 900)).await;
        let flow = fake();
        assert_eq!(
            run(&store(&dir), flow, Renew::Force, false).await.unwrap(),
            "refreshed-1"
        );
    }

    #[tokio::test]
    async fn concurrent_callers_refresh_once() {
        let dir = tempfile::tempdir().unwrap();
        seed(&dir, tokens("old", Some("rt"), -1)).await;
        let flow = fake();
        // Separate stores, as separate processes would have.
        let (a, b) = (store(&dir), store(&dir));
        let (x, y) = tokio::join!(
            run(&a, flow, Renew::IfExpired, false),
            run(&b, flow, Renew::IfExpired, false)
        );
        assert_eq!(x.unwrap(), "refreshed-1");
        assert_eq!(y.unwrap(), "refreshed-1");
        assert_eq!(flow.refreshes.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn invalid_grant_falls_back_to_login() {
        let dir = tempfile::tempdir().unwrap();
        seed(&dir, tokens("old", Some("rt"), -1)).await;
        let flow = failing("invalid_grant");
        assert_eq!(
            run(&store(&dir), flow, Renew::IfExpired, true)
                .await
                .unwrap(),
            "login-1"
        );
    }

    #[tokio::test]
    async fn invalid_grant_without_user_deletes_the_tokens() {
        let dir = tempfile::tempdir().unwrap();
        seed(&dir, tokens("old", Some("rt"), -1)).await;
        let flow = failing("invalid_grant");
        assert!(matches!(
            run(&store(&dir), flow, Renew::IfExpired, false).await,
            Err(OAuth2Error::LoginRequired)
        ));
        assert!(saved(&dir).is_none());
    }

    #[tokio::test]
    async fn server_error_keeps_the_refresh_token() {
        let dir = tempfile::tempdir().unwrap();
        seed(&dir, tokens("old", Some("rt-keep"), -1)).await;
        let flow = failing("503");
        assert!(matches!(
            run(&store(&dir), flow, Renew::IfExpired, true).await,
            Err(OAuth2Error::Server { status: 503, .. })
        ));
        assert_eq!(flow.logins.load(Ordering::SeqCst), 0);
        assert_eq!(
            saved(&dir).unwrap().refresh_token.unwrap().expose_secret(),
            "rt-keep"
        );
    }

    #[tokio::test]
    async fn tokens_of_another_client_are_not_used() {
        let dir = tempfile::tempdir().unwrap();
        let mut other = tokens("foreign", Some("rt"), 900);
        other.credential_id = "other".into();
        seed(&dir, other).await;
        let flow = fake();
        assert_eq!(
            run(&store(&dir), flow, Renew::IfExpired, true)
                .await
                .unwrap(),
            "login-1"
        );
        assert_eq!(flow.refreshes.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn disabled_cache_keeps_tokens_in_memory_only() {
        let flow = fake();
        let store = TokenStore::new(None, "hash");
        run(&store, flow, Renew::IfExpired, true).await.unwrap();
        assert_eq!(
            run(&store, flow, Renew::IfExpired, false).await.unwrap(),
            "login-1"
        );
    }

    #[tokio::test]
    async fn cancelled_caller_does_not_lose_the_rotated_token() {
        let dir = tempfile::tempdir().unwrap();
        seed(&dir, tokens("old", Some("rt-spent"), -1)).await;
        let (store, flow) = (store(&dir), fake());
        // The refresh of `Fake` takes 50ms.
        let cancelled = tokio::time::timeout(
            Duration::from_millis(20),
            run(&store, flow, Renew::IfExpired, false),
        )
        .await;
        assert!(cancelled.is_err());
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_eq!(
            saved(&dir).unwrap().refresh_token.unwrap().expose_secret(),
            "rt-new"
        );
    }

    fn fake() -> &'static Fake {
        Box::leak(Box::default())
    }

    fn failing(error: &'static str) -> &'static Fake {
        Box::leak(Box::new(Fake {
            refresh_error: Some(error),
            ..Default::default()
        }))
    }

    #[tokio::test]
    async fn revoke_calls_server_and_deletes() {
        let dir = tempfile::tempdir().unwrap();
        seed(&dir, tokens("a", Some("rt"), 900)).await;
        let flow = fake();
        let revoked = store(&dir)
            .revoke(flow, &reqwest::Client::new(), &HashMap::new())
            .await
            .unwrap();
        assert_eq!(revoked, Some(true));
        assert_eq!(flow.revoked.load(Ordering::SeqCst), 1);
        assert!(saved(&dir).is_none());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn tokens_which_cannot_be_saved_are_not_replayed() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        seed(&dir, tokens("old", Some("rt-spent"), -1)).await;
        std::fs::File::create(dir.path().join("hash.refresh.lock")).unwrap();
        let mode = |m| std::fs::Permissions::from_mode(m);
        std::fs::set_permissions(dir.path(), mode(0o500)).unwrap();
        let flow = fake();
        let store = store(&dir);

        let first = run(&store, flow, Renew::IfExpired, false).await;
        let second = run(&store, flow, Renew::IfExpired, false).await;
        std::fs::set_permissions(dir.path(), mode(0o700)).unwrap();

        assert_eq!(first.unwrap(), "refreshed-1");
        assert_eq!(second.unwrap(), "refreshed-1");
        assert_eq!(flow.refreshes.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn expired_tokens_without_refresh_token_are_not_peeked() {
        let dir = tempfile::tempdir().unwrap();
        seed(&dir, tokens("a", None, -1)).await;
        assert!(store(&dir).peek().is_none());
        seed(&dir, tokens("a", Some("rt"), -1)).await;
        assert!(store(&dir).peek().is_some());
    }

    #[derive(Clone, Default)]
    struct Recorder(Arc<std::sync::Mutex<Vec<String>>>);

    #[async_trait]
    impl AuthHelper for Recorder {
        fn clone_box(&self) -> Box<dyn AuthHelper> {
            Box::new(self.clone())
        }
        fn show_message(&self, message: &str) {
            self.0.lock().unwrap().push(message.to_string());
        }
        async fn get(&self, _: String, _: Option<String>) -> Result<String, AuthHelperError> {
            Ok(String::new())
        }
        async fn get_secret(
            &self,
            _: String,
            _: Option<String>,
        ) -> Result<SecretString, AuthHelperError> {
            Ok(SecretString::from(""))
        }
    }

    #[tokio::test]
    async fn waiting_for_another_login_is_announced() {
        let dir = tempfile::tempdir().unwrap();
        seed(&dir, tokens("cached", Some("rt"), 900)).await;
        let other = std::fs::File::create(dir.path().join("hash.refresh.lock")).unwrap();
        other.lock().unwrap();
        let release = async {
            tokio::time::sleep(Duration::from_millis(1500)).await;
            drop(other);
        };
        let (store, flow, helper) = (store(&dir), fake(), Recorder::default());
        let url = url::Url::parse("http://ks/v3").unwrap();
        let client = reqwest::Client::new();
        let values = HashMap::new();

        let (res, ()) = tokio::join!(
            store.acquire(flow, &client, &url, &values, Renew::IfExpired, &helper),
            release
        );

        res.unwrap();
        let messages = helper.0.lock().unwrap();
        assert_eq!(messages.len(), 1);
        assert!(messages[0].contains("another process"), "{}", messages[0]);
    }

    #[tokio::test]
    async fn unusable_token_directory_does_not_prevent_the_login() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("not-a-directory");
        std::fs::write(&file, "").unwrap();
        let store = TokenStore::new(Some(file), "hash");
        let flow = fake();
        assert_eq!(
            run(&store, flow, Renew::IfExpired, true).await.unwrap(),
            "login-1"
        );
        assert_eq!(
            run(&store, flow, Renew::IfExpired, false).await.unwrap(),
            "login-1"
        );
    }

    /// A lock file which cannot be opened.
    fn break_lock(dir: &tempfile::TempDir) {
        let lock = dir.path().join("hash.refresh.lock");
        let _ = std::fs::remove_file(&lock);
        std::fs::create_dir(lock).unwrap();
    }

    #[tokio::test]
    async fn valid_saved_token_is_used_without_the_lock() {
        let dir = tempfile::tempdir().unwrap();
        seed(&dir, tokens("cached", Some("rt"), 900)).await;
        break_lock(&dir);
        let res = run(&store(&dir), fake(), Renew::IfExpired, false).await;
        assert_eq!(res.unwrap(), "cached");
    }

    #[tokio::test]
    async fn saved_refresh_token_is_not_spent_without_the_lock() {
        let dir = tempfile::tempdir().unwrap();
        seed(&dir, tokens("old", Some("rt"), 0)).await;
        break_lock(&dir);
        let (store, flow) = (store(&dir), fake());
        let res = run(&store, flow, Renew::IfExpired, true).await;
        assert_eq!(res.unwrap(), "login-1");
        assert_eq!(flow.refreshes.load(Ordering::SeqCst), 0);
        // The new token is kept although the file holds another one.
        let res = run(&store, flow, Renew::IfExpired, false).await;
        assert_eq!(res.unwrap(), "login-1");
    }

    #[tokio::test]
    async fn repeated_forced_renewal_logs_in_once() {
        let flow: &'static Fake = Box::leak(Box::new(Fake {
            no_refresh_token: true,
            ..Default::default()
        }));
        let store = TokenStore::new(None, "hash");
        for expected in ["login-1", "login-1", "login-2"] {
            let res = run(&store, flow, Renew::Force, true).await;
            assert_eq!(res.unwrap(), expected);
        }
    }

    #[tokio::test]
    async fn store_without_the_file_cannot_spend_its_refresh_token() {
        let dir = tempfile::tempdir().unwrap();
        seed(&dir, tokens("cached", Some("rt"), 900)).await;
        let detached = store(&dir).without_file();
        assert!(detached.tokens().unwrap().refresh_token.is_none());
    }

    fn provider(value: &str) -> HashMap<String, SecretString> {
        HashMap::from([("identity_provider".into(), SecretString::from(value))])
    }

    #[tokio::test]
    async fn corrected_login_value_is_saved() {
        // A valid token is reused, an expired one is refreshed.
        for lifetime in [900, 0] {
            let dir = tempfile::tempdir().unwrap();
            let mut old = tokens("cached", Some("rt"), lifetime);
            old.login_values
                .insert("identity_provider".into(), "typo".into());
            seed(&dir, old).await;

            let url = url::Url::parse("http://ks/v3").unwrap();
            store(&dir)
                .acquire(
                    fake(),
                    &reqwest::Client::new(),
                    &url,
                    &provider("idp"),
                    Renew::IfExpired,
                    &Noop::default(),
                )
                .await
                .unwrap();

            let saved = store(&dir).tokens().unwrap();
            assert_eq!(saved.login_values["identity_provider"], "idp", "{lifetime}");
        }
    }

    #[tokio::test]
    async fn detached_store_still_logs_out_of_the_file() {
        let dir = tempfile::tempdir().unwrap();
        seed(&dir, tokens("cached", Some("rt"), 900)).await;
        let detached = store(&dir).without_file();
        let flow = fake();

        let res = detached
            .revoke(flow, &reqwest::Client::new(), &HashMap::new())
            .await
            .unwrap();

        assert_eq!(res, Some(true));
        assert_eq!(flow.revoked.load(Ordering::SeqCst), 1);
        assert!(store(&dir).tokens().is_none());
    }

    #[tokio::test]
    async fn login_which_cannot_be_saved_is_told() {
        let dir = tempfile::tempdir().unwrap();
        break_lock(&dir);
        let helper = Recorder::default();
        let url = url::Url::parse("http://ks/v3").unwrap();

        store(&dir)
            .acquire(
                fake(),
                &reqwest::Client::new(),
                &url,
                &HashMap::new(),
                Renew::IfExpired,
                &helper,
            )
            .await
            .unwrap();

        let messages = helper.0.lock().unwrap();
        assert!(
            messages.iter().any(|m| m.contains("not be saved")),
            "{messages:?}"
        );
    }
}
