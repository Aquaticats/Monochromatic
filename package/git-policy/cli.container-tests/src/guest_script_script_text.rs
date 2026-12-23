//! What:
//!  The script strings a guest driver writes or hands to a guest shell:
//!  single-word quoting,
//!  the guest command line with its hostname check and timeout,
//!  and the step and launcher files of a detached script.
//! Why:
//!  A script holding quotes would end its shell word early without closing,
//!  escaping and reopening each quote,
//!  and a detached script must report its own status and its launcher must refuse a guest name it does not match.
//!  Captured through the assigned script modules that produce these strings;
//!  the sibling command-line module is not itself a captured boundary.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shellQuote, guestCommandLine, detachedScriptFiles, stepStartRecordPathOf
//! // from './mvm-guest-command-line.ts'
//! ```

/// Import the backend words record whose root and action words are placed into the generated script files.
use crate::guest_script_backend_words::GuestScriptBackendWords;
/// Import the margin the guest command line subtracts from the step's whole seconds so the guest times out before the host does.
use crate::guest_script_time_bounds::GUEST_TIMEOUT_MARGIN_SECONDS;
/// Import the conversion factor that turns the timeout milliseconds into the whole seconds the guest shell's `timeout` takes.
use crate::guest_script_time_bounds::MILLISECONDS_PER_SECOND;
/// Import the status the step-start record reader answers when the shell never wrote the record.
use crate::guest_script_time_bounds::STEP_START_NEVER_RECORDED_STATUS;
/// Import the interval at which the launcher polls for the step-start record.
use crate::guest_script_time_bounds::STEP_START_RECORD_POLL_SECONDS;
/// Import how long the launcher waits for the step-start record before refusing.
use crate::guest_script_time_bounds::STEP_START_RECORD_WAIT_SECONDS;
/// Import the marker the step file writes on its last line once the script ended.
use crate::guest_script_time_bounds::ENDED_MARK;
/// Import the JavaScript-compatible trimmer so generated script text drops whitespace the way `trim()` does.
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::text_operations_like_javascript::trim_javascript;

/// Which of a detached script's two files carries the guest-name check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuestNameCheck = 'launcher' | 'step' | 'none';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuestNameCheck {
    /// The launcher checks the hostname before starting the step file.
    Launcher,
    /// The step file checks the hostname and writes its status line.
    Step,
    /// Neither file checks the hostname.
    None,
}

/// The two files one detached guest script runs from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface DetachedScriptFiles { readonly step: string; readonly launch: string }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetachedScriptFiles {
    /// The bounded script itself,
    /// which runs detached inside the guest.
    pub step: String,
    /// The launcher the host starts,
    /// which returns once the script is detached.
    pub launch: String,
}

/// Quote one block of shell so a guest's `sh -ec` reads it as one word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shellQuote(script: string): string {
///   return `'${script.replaceAll("'", "'\\''")}'`;
/// }
/// ```
pub fn shell_quote(script: &str) -> String {
    let escaped: String = script.replace('\'', "'\\''");
    return format!("'{escaped}'");
}

/// Whole seconds a millisecond bound gives a shell's `timeout`,
/// rounding down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function secondsOf({ milliseconds }): number {
///   return Math.floor(milliseconds / 1_000);
/// }
/// ```
pub fn seconds_of(milliseconds: i64) -> i64 {
    return milliseconds.div_euclid(MILLISECONDS_PER_SECOND);
}

/// Whole seconds the guest's own `timeout` is given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function guestSecondsOf({ timeoutMilliseconds }): number {
///   return Math.floor(timeoutMilliseconds / 1_000) - 60;
/// }
/// ```
pub fn guest_seconds_of(timeout_milliseconds: i64) -> i64 {
    return seconds_of(timeout_milliseconds) - GUEST_TIMEOUT_MARGIN_SECONDS;
}

/// The command line a guest runs:
/// its hostname checked first,
/// then the script under the guest's `timeout`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function guestCommandLine({ name, timeoutMilliseconds, script, backend }): string {
///   return `test "$(hostname)" = ${backend.hostnameOf(name)} && ${[...backend.rootWords, 'timeout', guestSeconds, 'sh', '-ec', shellQuote(script)].join(' ')}`;
/// }
/// ```
pub fn guest_command_line(
    name: &str,
    timeout_milliseconds: i64,
    script: &str,
    backend: &GuestScriptBackendWords,
) -> String {
    let mut guest_words: Vec<String> = backend.root_words.clone();
    guest_words.push(String::from("timeout"));
    guest_words.push(guest_seconds_of(timeout_milliseconds).to_string());
    guest_words.push(String::from("sh"));
    guest_words.push(String::from("-ec"));
    guest_words.push(shell_quote(script));
    let hostname: String = backend.hostname_of(name);
    return format!(
        "test \"$(hostname)\" = {hostname} && {}",
        guest_words.join(" ")
    );
}

/// The start record path a detached script's step writes first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stepStartRecordPathOf({ log, backend }): string {
///   return `${backend.guestSharedFolder}/${log}.started`;
/// }
/// ```
pub fn step_start_record_path_of(
    log: &str,
    backend: &GuestScriptBackendWords,
) -> String {
    return format!("{}/{log}.started", backend.guest_shared_folder);
}

/// The step and launcher files one detached guest script runs from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function detachedScriptFiles({ name, script, log, timeoutMilliseconds, nameCheck, backend }): DetachedScriptFiles
/// ```
pub fn detached_script_files(
    name: &str,
    script: &str,
    log: &str,
    timeout_milliseconds: i64,
    name_check: GuestNameCheck,
    backend: &GuestScriptBackendWords,
) -> DetachedScriptFiles {
    let hostname_check: String = format!("test \"$(hostname)\" = {}", backend.hostname_of(name));
    let shared_folder: &str = backend.guest_shared_folder.as_str();
    let shared_log: String = format!("{shared_folder}/{log}");
    let step_path: String = format!("{shared_folder}/{log}.step.sh");
    let start_record: String = step_start_record_path_of(log, backend);
    let start_looks: i64 = STEP_START_RECORD_WAIT_SECONDS / STEP_START_RECORD_POLL_SECONDS;
    let step_prefix: &Vec<String> = match &backend.action_words {
        Some(words) => words,
        None => &backend.root_words,
    };
    let mut step_words: Vec<String> = step_prefix.clone();
    step_words.push(String::from("timeout"));
    step_words.push(guest_seconds_of(timeout_milliseconds).to_string());
    step_words.push(String::from("sh"));
    step_words.push(String::from("-ec"));
    step_words.push(shell_quote(script));
    let mut step_lines: Vec<String> = vec![format!("echo \"$$\" > {start_record}")];
    if name_check == GuestNameCheck::Step {
        step_lines.push(format!(
            "{hostname_check} || {{ echo \"{ENDED_MARK}1\" >> {shared_log}; exit 1; }}"
        ));
    }
    step_lines.push(format!("{} > {shared_log} 2>&1", step_words.join(" ")));
    step_lines.push(String::from("status=$?"));
    step_lines.push(format!("echo \"{ENDED_MARK}$status\" >> {shared_log}"));
    step_lines.push(String::new());
    let mut launch_words: Vec<String> = backend.root_words.clone();
    launch_words.push(String::from("sh"));
    launch_words.push(step_path);
    let mut launch_lines: Vec<String> = Vec::new();
    if name_check == GuestNameCheck::Launcher {
        launch_lines.push(format!("{hostname_check} || exit 1"));
    }
    launch_lines.push(format!("rm --force {start_record}"));
    launch_lines.push(format!(
        "setsid nohup {} < /dev/null > /dev/null 2>&1 &",
        launch_words.join(" ")
    ));
    launch_lines.push(String::from("looks=0"));
    launch_lines.push(format!(
        "while [ ! -e {start_record} ] && [ \"$looks\" -lt {start_looks} ]; do"
    ));
    launch_lines.push(format!("sleep {STEP_START_RECORD_POLL_SECONDS}"));
    launch_lines.push(String::from("looks=$((looks+1))"));
    launch_lines.push(String::from("done"));
    launch_lines.push(format!(
        "[ -e {start_record} ] || exit {STEP_START_NEVER_RECORDED_STATUS}"
    ));
    launch_lines.push(String::from("exit 0"));
    launch_lines.push(String::new());
    return DetachedScriptFiles {
        step: step_lines.join("\n"),
        launch: launch_lines.join("\n"),
    };
}

/// Whether a log's last line is the line a detached script writes when it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endedLineHolds({ text }): boolean {
///   return text.trim().startsWith('DONE=');
/// }
/// ```
pub fn ended_line_holds(text: &str) -> bool {
    return trim_javascript(text).starts_with(ENDED_MARK);
}

/// Whether one detached guest script said how it ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DoneStatus = { found: true; status: string } | { found: false };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DoneStatus {
    /// The log names a status:
    /// the digits after the first valid `DONE=` line.
    Ended(
        /// The status digits after the first valid `DONE=` line.
        String,
    ),
    /// The log holds no `DONE=` line naming whole decimal digits.
    WithoutStatus,
}

/// Whether one word is decimal digits and nothing else.
fn holds_only_digits(word: &str) -> bool {
    if word.is_empty() {
        return false;
    }
    for character in word.chars() {
        if !character.is_ascii_digit() {
            return false;
        }
    }
    return true;
}

/// The status a detached script ended with,
/// read from its `DONE=` line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doneStatusOf({ text }): DoneStatus {
///   for (const line of text.split('\n')) {
///     if (!line.startsWith('DONE=')) continue;
///     const status = line.slice('DONE='.length);
///     if (status.length > 0 && /^[0-9]+$/.test(status)) return { found: true, status };
///   }
///   return { found: false };
/// }
/// ```
pub fn done_status_of(text: &str) -> DoneStatus {
    for line in text.split('\n') {
        if let Some(status) = line.strip_prefix(ENDED_MARK)
            && holds_only_digits(status)
        {
            return DoneStatus::Ended(status.to_owned());
        }
    }
    return DoneStatus::WithoutStatus;
}

/// Sidecar tests for the guest script text helpers.
#[cfg(test)]
#[path = "guest_script_script_text_tests.rs"]
mod tests;

/// Sidecar tests for detached script status-line parsing.
#[cfg(test)]
#[path = "guest_script_status_tests.rs"]
mod status_tests;

/// Sidecar tests for detached guest script file text.
#[cfg(test)]
#[path = "guest_script_detached_text_tests.rs"]
mod detached_text_tests;
