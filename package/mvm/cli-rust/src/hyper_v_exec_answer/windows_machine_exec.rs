//! What:
//!     Runs one command in a ready Windows Hyper-V machine through PowerShell Direct,
//!     streaming its progress lines,
//!     retrying one session-open failure before the command starts,
//!     and reporting today's lost-command sentence when its result is unknown.
//! Why:
//!     The Windows guest route uploads one host script,
//!     reads progress lines over the SSH layer and maps them to the command's streams and status.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hyper-v/windows-machine-exec.ts, windows-machine-exec-attempt.ts and windows-machine-host-script.ts
//! ```

/// Import the host caller and base64 encoder.
use crate::ssh_to_a_host::{
    HostSsh,
    base64_encode,
};

/// Import the exec script builders.
use super::windows_guest_scripts::{
    windows_guest_host_script,
    windows_machine_exec_script,
};

/// Import the marker reader and guest stop helper.
use super::windows_machine_stop::{
    WindowsMarker,
    stop_windows_guest_process,
    windows_machine_marker_of,
};

/// Import the one attempt runner.
use super::windows_exec_attempt::{
    WindowsExecAttempt,
    run_windows_exec_attempt,
};

/// Import JavaScript's own whitespace trim.
use monochromatic_javascript_text::trim_javascript;

/// Import the environment reader for the start bound and retry pause.
use std::env;
/// Import the standard input reader trait.
use std::io::Read as _;
/// Import the clock span type for the retry pause.
use std::time::Duration;

/// Environment variable naming the start bound of a Windows exec in milliseconds,
/// copied from `WINDOWS_MACHINE_EXEC_START_TIMEOUT_ENV` in `package/mvm/cli/src/backend/hyper-v/windows-machine-exec-bounds.ts:15`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOWS_MACHINE_EXEC_START_TIMEOUT_ENV = 'MVM_WINDOWS_EXEC_START_TIMEOUT_MS';
/// ```
const WINDOWS_MACHINE_EXEC_START_TIMEOUT_ENV: &str = "MVM_WINDOWS_EXEC_START_TIMEOUT_MS";

/// Environment variable naming the retry pause in milliseconds,
/// copied from `WINDOWS_MACHINE_EXEC_RETRY_DELAY_ENV` in `package/mvm/cli/src/backend/hyper-v/windows-machine-exec-bounds.ts:20`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOWS_MACHINE_EXEC_RETRY_DELAY_ENV = 'MVM_WINDOWS_EXEC_RETRY_DELAY_MS';
/// ```
const WINDOWS_MACHINE_EXEC_RETRY_DELAY_ENV: &str = "MVM_WINDOWS_EXEC_RETRY_DELAY_MS";

/// Default longest wait for the command to start,
/// copied from `DEFAULT_START_TIMEOUT_MS` in `package/mvm/cli/src/backend/hyper-v/windows-machine-exec-bounds.ts:30`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_START_TIMEOUT_MS = 60_000;
/// ```
const DEFAULT_START_TIMEOUT_MS: u64 = 60_000;

/// Default pause before the one more try,
/// copied from `DEFAULT_RETRY_DELAY_MS` in `package/mvm/cli/src/backend/hyper-v/windows-machine-exec-bounds.ts:35`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_RETRY_DELAY_MS = 2_000;
/// ```
const DEFAULT_RETRY_DELAY_MS: u64 = 2_000;

/// Exit status a shell reports for an interrupted command,
/// copied from `SIGINT_EXIT_STATUS` in `package/mvm/cli/src/backend/hyper-v/windows-machine-exec.ts:30`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGINT_EXIT_STATUS = 130;
/// ```
const SIGINT_EXIT_STATUS: i32 = 130;

/// Text the guest script reports when the Hyper-V socket target process ended before the session opened,
/// copied from `TRANSIENT_SESSION_FAILURE_TEXT` in `package/mvm/cli/src/backend/hyper-v/windows-machine-exec.ts:38`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRANSIENT_SESSION_FAILURE_TEXT = 'The Hyper-V socket target process has ended';
/// ```
const TRANSIENT_SESSION_FAILURE_TEXT: &str = "The Hyper-V socket target process has ended";

/// Read one positive whole number setting or its fallback.
fn positive_number(
    variable: &str,
    fallback: u64,
) -> u64 {
    let value: String = env::var(variable).unwrap_or_default();
    if value.is_empty() {
        return fallback;
    }
    let Ok(number) = value.trim().parse::<f64>() else {
        return fallback;
    };
    if !number.is_finite() || number.fract() != 0.0 || number <= 0.0 || number > (u64::MAX as f64) {
        return fallback;
    }
    return number as u64;
}

/// Longest this computer waits for the session to open and the command to start.
pub(super) fn start_timeout_ms() -> u64 {
    return positive_number(
        WINDOWS_MACHINE_EXEC_START_TIMEOUT_ENV,
        DEFAULT_START_TIMEOUT_MS,
    );
}

/// Milliseconds between the first session-open failure and the one more try.
fn retry_delay_ms() -> u64 {
    return positive_number(WINDOWS_MACHINE_EXEC_RETRY_DELAY_ENV, DEFAULT_RETRY_DELAY_MS);
}

/// Read one whole number the way JavaScript's `Number` does after trimming.
pub(super) fn parse_js_whole_number(text: &str) -> Option<i64> {
    let trimmed: &str = trim_javascript(text);
    if trimmed.is_empty() {
        return Some(0);
    }
    let Ok(number) = trimmed.parse::<f64>() else {
        return Option::None;
    };
    if !number.is_finite() || number.fract() != 0.0 {
        return Option::None;
    }
    if number < (i64::MIN as f64) || number > (i64::MAX as f64) {
        return Option::None;
    }
    return Some(number as i64);
}

/// Build today's lost-command sentence.
fn lost_command_message(
    alias: &str,
    name: &str,
    reason: &str,
) -> String {
    return format!(
        "the command in Windows machine {name} on host {alias} was lost before it answered; the command may still be running in the machine, and its result is unknown: {reason}"
    );
}

/// Read this process's whole standard input as standard base64 text.
fn forwarded_standard_input_base64() -> String {
    let mut bytes: Vec<u8> = Vec::new();
    let mut input = std::io::stdin();
    let _ = input.read_to_end(&mut bytes);
    return base64_encode(bytes.as_slice());
}

/// Run one command in a ready Windows machine and answer its exit status.
/// What:
///     `pub(crate) fn run_windows_command` reads the machine marker,
///     builds the guest script,
///     forwards optional standard input,
///     runs one attempt,
///     and retries once only before the command started.
///     Its sibling is today's `windowsMachineExec`.
/// Why:
///     The command's bytes stream to the caller while it runs and its status becomes this program's status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function windowsMachineExec({ alias, name, note, standardInput, words }): Promise<ExecResult> { ... }
/// ```
pub(crate) fn run_windows_command(
    host: &mut HostSsh,
    alias: &str,
    name: &str,
    folder: &str,
    machine_id: &str,
    words: &[String],
    forward_stdin: bool,
    scp_command: &(String, Vec<String>),
) -> Result<i32, String> {
    if super::signals_asking_a_hyper_v_exec_to_end::asked_to_end() {
        return Ok(SIGINT_EXIT_STATUS);
    }
    let marker: WindowsMarker = windows_machine_marker_of(host, alias, folder)?;
    let inner: String = windows_machine_exec_script(machine_id, words);
    let script: String =
        windows_guest_host_script(marker.credentials_path.as_str(), inner.as_str());
    let forwarded: String = if forward_stdin {
        forwarded_standard_input_base64()
    } else {
        String::new()
    };
    let mut retried: bool = false;
    loop {
        let input: Option<&str> = if forwarded.is_empty() {
            Option::None
        } else {
            Some(forwarded.as_str())
        };
        let attempt: WindowsExecAttempt =
            run_windows_exec_attempt(host, alias, folder, input, script.as_str(), scp_command)?;
        if attempt.started && attempt.exit_code.is_some() {
            return Ok(attempt.exit_code.unwrap_or(0));
        }
        if attempt.start_timed_out {
            let detail_tail: String = if attempt.detail.is_empty() {
                String::new()
            } else {
                format!(": {}", attempt.detail)
            };
            let reason: String = format!(
                "PowerShell Direct did not open the session and start the command within {} ms{detail_tail}",
                start_timeout_ms()
            );
            return Err(lost_command_message(alias, name, reason.as_str()));
        }
        if attempt.aborted {
            if let Some(pid) = attempt.pid {
                stop_windows_guest_process(
                    host,
                    alias,
                    marker.credentials_path.as_str(),
                    folder,
                    machine_id,
                    pid,
                    scp_command,
                );
            }
            return Ok(SIGINT_EXIT_STATUS);
        }
        if !attempt.started && !retried && attempt.detail.contains(TRANSIENT_SESSION_FAILURE_TEXT) {
            std::thread::sleep(Duration::from_millis(retry_delay_ms()));
            retried = true;
            continue;
        }
        return Err(lost_command_message(alias, name, attempt.detail.as_str()));
    }
}
