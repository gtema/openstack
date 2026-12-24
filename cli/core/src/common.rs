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

//! Common helpers.
use eyre::OptionExt;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::error::Error;
use std::io::IsTerminal;

use indicatif::{ProgressBar, ProgressStyle};
use std::path::Path;
use tokio::fs;
use tokio::io::{self, copy};
use tokio_util::compat::{FuturesAsyncReadCompatExt, TokioAsyncReadCompatExt};
use tokio_util::io::InspectReader;

use openstack_sdk_core::types::BoxedAsyncRead;
use structable::{StructTable, StructTableOptions};

use crate::error::OpenStackCliError;

/// Newtype for the `HashMap<String, String>`
#[derive(Deserialize, Default, Debug, Clone, Serialize)]
pub struct HashMapStringString(pub HashMap<String, String>);

impl StructTable for HashMapStringString {
    fn instance_headers<O: StructTableOptions>(
        &self,
        _options: &O,
    ) -> Option<::std::vec::Vec<::std::string::String>> {
        Some(self.0.keys().map(Into::into).collect())
    }

    fn data<O: StructTableOptions>(
        &self,
        _options: &O,
    ) -> ::std::vec::Vec<Option<::std::string::String>> {
        self.0.values().map(|x| Some(x.into())).collect()
    }
}

// /// Try to deserialize data and return `Default` if that fails
// pub fn deser_ok_or_default<'a, T, D>(deserializer: D) -> Result<T, D::Error>
// where
//     T: Deserialize<'a> + Default,
//     D: Deserializer<'a>,
// {
//     let v: Value = Deserialize::deserialize(deserializer)?;
//     Ok(T::deserialize(v).unwrap_or_default())
// }

/// Parse a single key-value pair
pub fn parse_key_val<T, U>(s: &str) -> Result<(T, U), Box<dyn Error + Send + Sync + 'static>>
where
    T: std::str::FromStr,
    T::Err: Error + Send + Sync + 'static,
    U: std::str::FromStr,
    U::Err: Error + Send + Sync + 'static,
{
    let (k, v) = s
        .split_once('=')
        .ok_or_else(|| format!("invalid KEY=value: no `=` found in `{s}`"))?;
    Ok((k.parse()?, v.parse()?))
}

/// Parse a single key-value pair where value can be null
pub fn parse_key_val_opt<T, U>(
    s: &str,
) -> Result<(T, Option<U>), Box<dyn Error + Send + Sync + 'static>>
where
    T: std::str::FromStr,
    T::Err: Error + Send + Sync + 'static,
    U: std::str::FromStr,
    U::Err: Error + Send + Sync + 'static,
{
    let (k, v) = s
        .split_once('=')
        .ok_or_else(|| format!("invalid KEY=value: no `=` found in `{s}`"))?;

    let key = k.parse()?;
    let val = (!v.is_empty()).then(|| v.parse()).transpose()?;

    Ok((key, val))
}

pub fn parse_json(s: &str) -> Result<Value, Box<dyn Error + Send + Sync + 'static>>
where
{
    Ok(serde_json::from_str(s)?)
}

/// Derive a safe local file name from a server-supplied name.
///
/// Only the final path component is kept (both `/` and `\` are treated as
/// separators) so that a remote name can never point outside the current
/// directory. Empty names, `.`, `..`, `-` (the stdout sentinel of
/// [`download_file`]), control characters and, on Windows, `:` (drive and
/// stream specifiers), reserved device names and trailing dots/spaces are
/// rejected.
pub fn sanitize_download_name(name: &str) -> Result<String, OpenStackCliError> {
    let base = name.rsplit(['/', '\\']).next().unwrap_or_default();
    if base.is_empty()
        || base == "."
        || base == ".."
        || base == "-"
        || base.chars().any(char::is_control)
        || (cfg!(windows) && is_windows_unsafe_name(base))
    {
        return Err(eyre::eyre!(
            "server supplied name `{}` cannot be used as a local file name, use `--file`",
            name.escape_debug()
        )
        .into());
    }
    Ok(base.to_string())
}

/// Names Windows treats specially: drive/stream specifiers (`:`), trailing
/// dots or spaces and reserved device names (also with an extension).
fn is_windows_unsafe_name(name: &str) -> bool {
    if name.contains(':') || name.ends_with('.') || name.ends_with(' ') {
        return true;
    }
    let stem = name.split('.').next().unwrap_or_default().trim_end();
    let up = stem.to_ascii_uppercase();
    matches!(up.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ["COM", "LPT"].iter().any(|p| {
            up.strip_prefix(p)
                .is_some_and(|n| matches!(n.as_bytes(), [b'1'..=b'9']))
        })
}

/// Download content from the reqwests response stream.
///
/// * `file` - destination explicitly chosen by the user. `-` writes to
///   stdout, anything else is used as is and an existing file is overwritten.
/// * `default_name` - server supplied resource name used when `file` is not
///   given. It is untrusted: only its last path component is used (see
///   [`sanitize_download_name`]) and an existing file or symlink is never
///   overwritten.
///
/// Progress bar is displayed while downloading.
pub async fn download_file(
    file: Option<String>,
    default_name: &str,
    size: u64,
    data: BoxedAsyncRead,
) -> Result<(), OpenStackCliError> {
    match file {
        Some(dst_name) => download_file_inner(dst_name, size, data, false, None).await,
        None => {
            download_file_inner(
                sanitize_download_name(default_name)?,
                size,
                data,
                true,
                None,
            )
            .await
        }
    }
}

/// Download secret content. Same as [`download_file`] with an explicitly chosen
/// destination, but a file is only accessible by its owner.
pub async fn download_secret_file(
    dst_name: String,
    size: u64,
    data: BoxedAsyncRead,
) -> Result<(), OpenStackCliError> {
    let file = if dst_name == "-" {
        None
    } else {
        Some(open_owner_only(Path::new(&dst_name)).await?)
    };
    download_file_inner(dst_name, size, data, false, file).await
}

/// Open an empty file which is only accessible by its owner. The content must be
/// written through the returned handle, since the path may be replaced meanwhile.
async fn open_owner_only(path: &Path) -> Result<fs::File, OpenStackCliError> {
    let mut options = fs::OpenOptions::new();
    // Truncate only after the permissions are restricted
    options.write(true).create(true).truncate(false);
    #[cfg(unix)]
    options.mode(0o600);
    let file = options.open(path).await?;
    // Devices and pipes (e.g. `/dev/null`) keep their permissions and content
    if file.metadata().await?.is_file() {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;

            file.set_permissions(std::fs::Permissions::from_mode(0o600))
                .await?;
        }
        file.set_len(0).await?;
    }
    Ok(file)
}

async fn download_file_inner(
    dst_name: String,
    size: u64,
    data: BoxedAsyncRead,
    create_new: bool,
    file: Option<fs::File>,
) -> Result<(), OpenStackCliError> {
    let progress_bar = ProgressBar::new(size);

    let mut inspect_reader =
        InspectReader::new(data.compat(), |bytes| progress_bar.inc(bytes.len() as u64));
    if dst_name == "-" {
        progress_bar.set_style(
            ProgressStyle::default_bar()
                .progress_chars("#>-")
                .template("[{bar:40.cyan/blue}] {bytes}/{total_bytes} at {bytes_per_sec}")?,
        );

        let mut writer = io::stdout();
        copy(&mut inspect_reader, &mut writer).await?;
    } else {
        let path = Path::new(&dst_name);
        let fname = path
            .file_name()
            .ok_or_eyre("download file name must be known")?
            .to_str()
            .ok_or_eyre("download file name must be a string")?;
        progress_bar.set_message(String::from(fname));
        progress_bar.set_style(
            ProgressStyle::default_bar()
                .progress_chars("#>-")
                .template(
                    "[{bar:40.cyan/blue}] {bytes}/{total_bytes} at {bytes_per_sec} - {msg}",
                )?,
        );

        let mut writer = if let Some(file) = file {
            file
        } else if create_new {
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
                .await
                .map_err(|e| {
                    if e.kind() == std::io::ErrorKind::AlreadyExists {
                        eyre::eyre!(
                            "`{}` already exists, use `--file` to choose the destination",
                            dst_name.escape_debug()
                        )
                        .into()
                    } else {
                        OpenStackCliError::from(e)
                    }
                })?
        } else {
            fs::File::create(path).await?
        };
        io::copy(&mut inspect_reader, &mut writer).await?;
    }
    progress_bar.finish();
    Ok(())
}

/// Construct BoxedAsyncRead with progress bar from stdin
pub async fn build_upload_asyncread_from_stdin() -> Result<BoxedAsyncRead, OpenStackCliError> {
    let progress_bar = ProgressBar::new(0);

    progress_bar.set_style(
        ProgressStyle::default_bar()
            .progress_chars("#>-")
            .template("[{bar:40.cyan/blue}] {bytes}/{total_bytes} at {bytes_per_sec}")?,
    );

    let inspect_reader = InspectReader::new(io::stdin(), move |bytes| {
        progress_bar.inc(bytes.len() as u64)
    });
    Ok(BoxedAsyncRead::new(inspect_reader.compat()))
}

/// Construct BoxedAsyncRead with progress bar from the file
pub async fn build_upload_asyncread_from_file(
    file_path: &str,
) -> Result<BoxedAsyncRead, OpenStackCliError> {
    let progress_bar = ProgressBar::new(0);

    progress_bar.set_style(
        ProgressStyle::default_bar()
            .progress_chars("#>-")
            .template("[{bar:40.cyan/blue}] {bytes}/{total_bytes} at {bytes_per_sec}")?,
    );
    let reader = fs::File::open(&file_path).await?;

    progress_bar.set_length(reader.metadata().await?.len());
    let inspect_reader =
        InspectReader::new(reader, move |bytes| progress_bar.inc(bytes.len() as u64));

    Ok(BoxedAsyncRead::new(inspect_reader.compat()))
}

/// Wrap file or stdout for being uploaded with reqwests library.
/// When dst_name = "-" - write content to the stdout.
/// Otherwise write into the destination and display progress_bar
pub async fn build_upload_asyncread(
    src_name: Option<String>,
) -> Result<BoxedAsyncRead, OpenStackCliError> {
    if !std::io::stdin().is_terminal() && src_name.is_none() {
        // Reading from stdin
        build_upload_asyncread_from_stdin().await
    } else {
        match src_name
            .ok_or(OpenStackCliError::InputParameters(
                "upload source name must be provided when stdin is not being piped".into(),
            ))?
            .as_str()
        {
            "-" => build_upload_asyncread_from_stdin().await,
            file_name => build_upload_asyncread_from_file(file_name).await,
        }
    }
}

// #[derive(Debug, PartialEq, PartialOrd)]
// pub(crate) struct ServiceApiVersion(pub u8, pub u8);
//
// impl TryFrom<String> for ServiceApiVersion {
//     type Error = ();
//     fn try_from(ver: String) -> Result<Self, Self::Error> {
//         let parts: Vec<u8> = ver.split('.').flat_map(|v| v.parse::<u8>()).collect();
//         Ok(ServiceApiVersion(parts[0], parts[1]))
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[tokio::test]
    async fn test_download_secret_file_is_owner_only() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let existing = dir.path().join("existing");
        std::fs::write(&existing, "old content").unwrap();
        std::fs::set_permissions(&existing, std::fs::Permissions::from_mode(0o644)).unwrap();

        for path in [dir.path().join("new"), existing] {
            let data = BoxedAsyncRead::new(std::io::Cursor::new(b"secret".to_vec()).compat());
            download_secret_file(path.to_str().unwrap().into(), 6, data)
                .await
                .unwrap();

            assert_eq!(std::fs::read(&path).unwrap(), b"secret");
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600, "{path:?}");
        }
    }

    #[test]
    fn test_parse_key_val() {
        assert_eq!(
            ("foo".to_string(), "bar".to_string()),
            parse_key_val::<String, String>("foo=bar").unwrap()
        );
    }

    #[test]
    fn test_sanitize_download_name() {
        assert_eq!(
            "ubuntu.qcow2",
            sanitize_download_name("ubuntu.qcow2").unwrap()
        );
        assert_eq!(
            "authorized_keys",
            sanitize_download_name("../.ssh/authorized_keys").unwrap()
        );
        assert_eq!(
            "abs-pwned",
            sanitize_download_name("/tmp/abs-pwned").unwrap()
        );
        assert_eq!("x", sanitize_download_name("a\\..\\x").unwrap());
        assert_eq!("c", sanitize_download_name("a/b/c").unwrap());
        for bad in [
            "",
            ".",
            "..",
            "-",
            "x/-",
            "a/",
            "a/..",
            "/",
            "a\0b",
            "\x1b]0;x\x07",
            "a\nb",
        ] {
            assert!(sanitize_download_name(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn test_is_windows_unsafe_name() {
        for bad in [
            "C:x", "D:..", "a:stream", "x.", "x ", "CON", "nul", "Aux.txt", "com1", "LPT9.log",
        ] {
            assert!(is_windows_unsafe_name(bad), "{bad:?}");
        }
        for ok in ["ubuntu.qcow2", "console", "COM0", "COM10", "com", "a.b"] {
            assert!(!is_windows_unsafe_name(ok), "{ok:?}");
        }
    }

    #[tokio::test]
    async fn test_download_file_new_no_clobber() {
        let dir = std::env::temp_dir().join(format!("osc-dl-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let dst = dir.join("existing");
        std::fs::write(&dst, "ORIGINAL").unwrap();
        let data: BoxedAsyncRead =
            BoxedAsyncRead::new(std::io::Cursor::new(b"NEW".to_vec()).compat());
        let res = download_file_inner(dst.to_str().unwrap().into(), 3, data, true, None).await;
        assert!(res.is_err());
        assert_eq!("ORIGINAL", std::fs::read_to_string(&dst).unwrap());

        let data: BoxedAsyncRead =
            BoxedAsyncRead::new(std::io::Cursor::new(b"NEW".to_vec()).compat());
        download_file(Some(dst.to_str().unwrap().into()), "", 3, data)
            .await
            .unwrap();
        assert_eq!("NEW", std::fs::read_to_string(&dst).unwrap());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_parse_key_val_opt() {
        assert_eq!(
            ("foo".to_string(), Some("bar".to_string())),
            parse_key_val_opt::<String, String>("foo=bar").unwrap()
        );
        assert_eq!(
            ("foo".to_string(), None),
            parse_key_val_opt::<String, String>("foo=").unwrap()
        );
    }
}
