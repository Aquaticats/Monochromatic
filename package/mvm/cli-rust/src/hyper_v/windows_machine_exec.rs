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

/// Import who asked for this command and its ending request.
/// What:
///     `WhoAsked` holds this process's ending request and answers whether a signal asked to end.
///     Its sibling is the library's `AskedToEnd`,
/// which holds the ending request alone.
/// Why:
///     The Hyper-V provider still reads this process's value until it takes the caller's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the host caller and base64 encoder.
use crate::starting_programs_and_ssh::ssh_to_a_host::{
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
/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's open standard input.
///     Its sibling is this process's own value for other providers not moved yet.
/// Why:
///     A Windows exec forwards the input of who asked rather than the server's input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;
/// Import the clock span type for the retry pause.
use std::time::Duration;

/// Environment variable naming the retry pause in milliseconds,
/// copied from `WINDOWS_MACHINE_EXEC_RETRY_DELAY_ENV` in `package/mvm/cli/src/backend/hyper-v/windows-machine-exec-bounds.ts:20`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WINDOWS_MACHINE_EXEC_RETRY_DELAY_ENV = 'MVM_WINDOWS_EXEC_RETRY_DELAY_MS';
/// ```
const WINDOWS_MACHINE_EXEC_RETRY_DELAY_ENV: &str = "MVM_WINDOWS_EXEC_RETRY_DELAY_MS";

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

/// Milliseconds between the first session-open failure and the one more try.
fn retry_delay_ms(who: &WhoAsked) -> u64 {
    return positive_number(
        who,
        WINDOWS_MACHINE_EXEC_RETRY_DELAY_ENV,
        DEFAULT_RETRY_DELAY_MS,
    );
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

/// Read who asked's whole standard input as standard base64 text.
fn forwarded_standard_input_base64(who: &WhoAsked) -> String {
    let bytes: Vec<u8> = who.read_standard_input().unwrap_or_default();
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
    if WhoAsked::of_this_process().asked_to_end() {
        return Ok(SIGINT_EXIT_STATUS);
    }
    let marker: WindowsMarker = windows_machine_marker_of(host, alias, folder)?;
    let inner: String = windows_machine_exec_script(machine_id, words);
    let script: String =
        windows_guest_host_script(marker.credentials_path.as_str(), inner.as_str());
    let forwarded: String = if forward_stdin {
        forwarded_standard_input_base64(&host.who)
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
                start_timeout_ms(&host.who)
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
            std::thread::sleep(Duration::from_millis(retry_delay_ms(&host.who)));
            retried = true;
            continue;
        }
        return Err(lost_command_message(alias, name, attempt.detail.as_str()));
    }
}

/// Import the attempt start bound and number reader.
use crate::hyper_v::windows_exec_attempt_bounds::{
    positive_number,
    start_timeout_ms,
};
