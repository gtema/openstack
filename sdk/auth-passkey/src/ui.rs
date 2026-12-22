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
//! Terminal interaction with the authenticator.
//!
//! Replaces the `ui-cli` feature of `webauthn-authenticator-rs`, which depends
//! on a vulnerable `rpassword` version (GHSA-2p6r-x3vv-xqm2).

use std::io::{Write, stderr};

use webauthn_authenticator_rs::{
    types::{CableRequestType, CableState, EnrollSampleStatus},
    ui::UiCallback,
};

/// [`UiCallback`] writing messages to `stderr` and asking for the PIN on the
/// terminal.
#[derive(Debug)]
pub(crate) struct TerminalUi;

/// Print a message for the user. Failing to do so must not abort the ceremony.
fn notify(message: std::fmt::Arguments<'_>) {
    writeln!(stderr(), "{message}").ok();
}

impl UiCallback for TerminalUi {
    fn request_pin(&self) -> Option<String> {
        dialoguer::Password::new()
            .with_prompt("Enter PIN")
            .interact()
            .ok()
    }

    fn request_touch(&self) {
        notify(format_args!("Touch the authenticator"));
    }

    fn processing(&self) {
        notify(format_args!("Processing..."));
    }

    fn fingerprint_enrollment_feedback(
        &self,
        remaining_samples: u32,
        feedback: Option<EnrollSampleStatus>,
    ) {
        notify(format_args!("Need {remaining_samples} more sample(s)"));
        if let Some(feedback) = feedback {
            notify(format_args!("Last impression was {feedback:?}"));
        }
    }

    // The caBLE callbacks are not reachable since the `cable` feature is not
    // enabled.
    fn cable_qr_code(&self, _request_type: CableRequestType, url: String) {
        notify(format_args!("{url}"));
    }

    fn dismiss_qr_code(&self) {}

    fn cable_status_update(&self, state: CableState) {
        notify(format_args!("caBLE status: {state:?}"));
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::error::Error;
    use std::process::{Command, Stdio};
    use std::thread::sleep;
    use std::time::{Duration, Instant};

    use nix::sys::termios::{LocalFlags, tcgetattr};
    use rexpect::{
        process::{PtyProcess, WaitStatus},
        reader::Options,
        session::StreamSession,
    };
    use webauthn_authenticator_rs::ui::UiCallback;

    use super::TerminalUi;

    /// Environment variable telling [`pin_prompt_child`] what to expect.
    const EXPECT_ENV: &str = "PASSKEY_TEST_EXPECT_PIN";
    const PIN: &str = "842613";
    const TIMEOUT: Duration = Duration::from_secs(10);

    /// Arguments making the test binary run [`pin_prompt_child`] only.
    const CHILD_ARGS: [&str; 4] = [
        "--exact",
        "ui::tests::pin_prompt_child",
        "--ignored",
        "--nocapture",
    ];

    /// Not a test on its own: the PIN prompt needs control over the terminal
    /// of the whole process, therefore other tests run it in a subprocess.
    #[test]
    #[ignore = "helper spawned by the PIN prompt tests"]
    fn pin_prompt_child() {
        let Ok(expected) = std::env::var(EXPECT_ENV) else {
            return;
        };
        let expected = (!expected.is_empty()).then_some(expected);

        // No values in the message: the parent searches the output for the PIN.
        assert!(TerminalUi.request_pin() == expected, "unexpected PIN");
    }

    #[test]
    fn pin_is_read_from_terminal_without_echo() -> Result<(), Box<dyn Error>> {
        // The pseudo terminal of `rexpect` starts with echo disabled. Enable
        // it, otherwise the PIN would be hidden no matter how it is read.
        let mut command = Command::new("sh");
        command
            .args(["-c", r#"stty echo && exec "$0" "$@""#])
            .arg(std::env::current_exe()?)
            .args(CHILD_ARGS)
            .env(EXPECT_ENV, PIN);

        let mut process = PtyProcess::new(command)?;
        process.set_kill_timeout(Some(TIMEOUT.as_millis().try_into()?));
        let pty = process.get_file_handle()?;
        let mut session = StreamSession::new(
            pty.try_clone()?,
            pty.try_clone()?,
            Options::new().timeout_ms(Some(TIMEOUT.as_millis().try_into()?)),
        );

        session.exp_string("Enter PIN")?;
        // Input sent before the prompt disables echo is discarded.
        let deadline = Instant::now() + TIMEOUT;
        while tcgetattr(&pty)?.local_flags.contains(LocalFlags::ECHO) {
            assert!(Instant::now() < deadline, "PIN prompt keeps echo enabled");
            sleep(Duration::from_millis(10));
        }
        session.send_line(PIN)?;

        let output = session.exp_eof()?;
        assert!(!output.contains(PIN), "PIN was echoed: {output:?}");
        assert!(
            matches!(process.wait()?, WaitStatus::Exited(_, 0)),
            "PIN was not returned: {output}"
        );
        Ok(())
    }

    #[test]
    fn pin_request_is_cancelled_without_terminal() -> Result<(), Box<dyn Error>> {
        let output = Command::new(std::env::current_exe()?)
            .args(CHILD_ARGS)
            .env(EXPECT_ENV, "")
            .stdin(Stdio::null())
            .output()?;

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
        Ok(())
    }
}
