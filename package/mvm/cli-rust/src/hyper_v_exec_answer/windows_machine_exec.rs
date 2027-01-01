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

/// Import the base64 engine helpers and the host SSH calls.
/// What:
///     `base64_encode` encodes forwarded standard input,
///     `base64_decode_lenient` decodes each progress chunk,
///     `run_on_host_lines` streams the host script's lines,
///     `run_on_host` runs the stop script,
///     `HostSsh` holds the host connection and `HostError` words its failures.
///     Their sibling is today's `windowsMachineExec` helper set.
/// Why:
///     Every Windows command uploads a script,
/// streams its lines and cleans the script up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runWindowsMachineHostScriptLines } from './windows-machine-host-script.ts';
/// ```
use crate::ssh_to_a_host::{
    HostError,
    HostSsh,
    base64_decode_lenient,
    base64_encode,
    run_on_host,
    run_on_host_lines,
};

/// Import the shared note marker reader and file removal.
/// What:
///     `read_host_text` reads `windows-machine.json` on the host,
///     and `remove_host_file` removes each uploaded script.
///     Their sibling is today's `readHostText` and `removeHostFile`.
/// Why:
///     The marker carries the guest's credentials path and every script file goes after its call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readHostText } from '../hosts/host-files.ts';
/// ```
use crate::notes_on_a_host::{
    read_host_text,
    remove_host_file,
};

/// Import the exec script builders.
/// What:
///     `windows_machine_exec_script`,
/// `windows_guest_host_script`,
/// `windows_machine_stop_script`,
///     `maker_identity_first_act_script`,
/// `windows_machine_child_path` and `host_path_child` build the scripts.
///     Their sibling is today's `windowsMachineExecScript` and its siblings.
/// Why:
///     The host stand-in and a real Windows computer read the same script text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { windowsMachineExecScript } from './windows-machine-guest-scripts.ts';
/// ```
use super::powershell_scripts::{
    host_path_child,
    maker_identity_first_act_script,
    windows_guest_host_script,
    windows_machine_child_path,
    windows_machine_exec_script,
    windows_machine_stop_script,
};

/// Import the host binary upload.
/// What:
///     `write_host_binary` copies one script file into the machine's folder through scp.
///     Its sibling is today's `writeHostBinary`.
/// Why:
///     The Windows host script and stop script are files,
/// not command-line words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeHostBinary } from './create-local-files.ts';
/// ```
use super::host_upload::write_host_binary;

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes.
///     Its sibling `str::trim` follows Unicode White_Space.
/// Why:
///     Marker text and progress detail are trimmed the way today's program trims them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trimmed = text.trim();
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the environment reader for the start bound and retry pause.
use std::env;
/// Import the standard input and output stream traits.
use std::io::{
    Read as _,
    Write as _,
};
/// Import the clock span and instant for the start bound and retry pause.
use std::time::{
    Duration,
    Instant,
};

/// Import the shared atomic flag and mutex for the streaming attempt state.
/// What:
///     `Arc` shares state with the abort check,
///     `Mutex` guards the progress record,
///     and `AtomicBool` records whether the start bound fired.
///     Their sibling is a channel between threads.
/// Why:
///     The abort check reads progress between line arrivals while line handling updates it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const progress = { ... }; const stop = new AbortController();
/// ```
use std::sync::{
    Arc,
    Mutex,
    atomic::{
        AtomicBool,
        Ordering,
    },
};

/// Import the unique name helper for script file names.
/// What:
///     `unique_token` names one uploaded script file so two calls never share a name.
///     Its sibling is today's `randomUUID`.
/// Why:
///     The script file in the machine's folder carries a fresh name on every call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { randomUUID } from 'node:crypto';
/// ```
use crate::ssh_to_a_host::unique_token;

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

/// Longest the stop script's host call may take,
/// copied from `STOP_SCRIPT_DEADLINE_MS` in `package/mvm/cli/src/backend/hyper-v/windows-machine-guest-stop.ts:20`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STOP_SCRIPT_DEADLINE_MS = 30_000;
/// ```
const STOP_SCRIPT_DEADLINE_MS: u64 = 30_000;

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
    if !number.is_finite()
        || number.fract() != 0.0
        || number <= 0.0
        || number > (u64::MAX as f64)
    {
        return fallback;
    }
    return number as u64;
}

/// Longest this computer waits for the session to open and the command to start.
fn start_timeout_ms() -> u64 {
    return positive_number(
        WINDOWS_MACHINE_EXEC_START_TIMEOUT_ENV,
        DEFAULT_START_TIMEOUT_MS,
    );
}

/// Milliseconds between the first session-open failure and the one more try.
fn retry_delay_ms() -> u64 {
    return positive_number(
        WINDOWS_MACHINE_EXEC_RETRY_DELAY_ENV,
        DEFAULT_RETRY_DELAY_MS,
    );
}

/// Read one whole number the way JavaScript's `Number` does after trimming.
fn parse_js_whole_number(text: &str) -> Option<i64> {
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

/// The marker file of one Windows machine's attempt folder.
struct WindowsMarker {
    /// Base credentials file path on the Windows computer.
    credentials_path: String,
}

/// Read and check one Windows machine's marker file.
fn windows_machine_marker_of(
    host: &mut HostSsh,
    alias: &str,
    folder: &str,
) -> Result<WindowsMarker, String> {
    let marker_path: String =
        windows_machine_child_path(folder, "windows-machine.json");
    let text: String = read_host_text(host, alias, marker_path.as_str())?;
    let trimmed: &str = trim_javascript(text.as_str());
    if trimmed.is_empty() {
        return Err(format!(
            "Windows machine folder {folder} on host {alias} holds no {marker_path} marker"
        ));
    }
    let parsed: Result<serde_json::Value, _> = serde_json::from_str(text.as_str());
    let Ok(value) = parsed else {
        return Err(format!(
            "the marker of Windows machine folder {folder} on host {alias} is damaged: {trimmed}"
        ));
    };
    let Some(object) = value.as_object() else {
        return Err(format!(
            "the marker of Windows machine folder {folder} on host {alias} is damaged: {trimmed}"
        ));
    };
    let computer_name: Option<&str> = object
        .get("computerName")
        .and_then(serde_json::Value::as_str);
    let credentials_path: Option<&str> = object
        .get("credentialsPath")
        .and_then(serde_json::Value::as_str);
    let Some(computer_text) = computer_name else {
        return Err(format!(
            "the marker of Windows machine folder {folder} on host {alias} is damaged: {trimmed}"
        ));
    };
    let Some(credentials_text) = credentials_path else {
        return Err(format!(
            "the marker of Windows machine folder {folder} on host {alias} is damaged: {trimmed}"
        ));
    };
    if computer_text.is_empty() || credentials_text.is_empty() {
        return Err(format!(
            "the marker of Windows machine folder {folder} on host {alias} is damaged: {trimmed}"
        ));
    }
    return Ok(WindowsMarker {
        credentials_path: credentials_text.to_owned(),
    });
}

/// What one attempt of the Windows exec script saw so far.
struct AttemptProgress {
    /// Whether the guest script printed its start marker.
    started: bool,
    /// Guest process number the start marker named.
    pid: Option<i64>,
    /// Exit code the guest script printed.
    exit_code: Option<i32>,
    /// Lines that were neither progress markers nor streams.
    other_lines: Vec<String>,
}

/// State shared between the line handler and the start-bound check.
struct AttemptShared {
    /// Progress lines read so far.
    progress: Mutex<AttemptProgress>,
    /// When this attempt began.
    started_at: Instant,
    /// Longest wait for the start marker.
    start_timeout_ms: u64,
    /// Whether the start bound ended the wait.
    start_timed_out: AtomicBool,
}

/// Apply one progress line to the attempt state and forward its chunk.
fn apply_progress_line(
    line: &str,
    shared: &AttemptShared,
) {
    if let Some(rest) = line.strip_prefix("S ") {
        if let Some(parsed) = parse_js_whole_number(rest)
            && let Ok(mut progress) = shared.progress.lock()
        {
            progress.started = true;
            progress.pid = Some(parsed);
        }
        return;
    }
    if let Some(rest) = line.strip_prefix("O ") {
        let encoded: &str = trim_javascript(rest);
        let bytes: Vec<u8> = base64_decode_lenient(encoded);
        let mut output = std::io::stdout().lock();
        let _ = output.write_all(bytes.as_slice());
        let _ = output.flush();
        return;
    }
    if let Some(rest) = line.strip_prefix("E ") {
        let encoded: &str = trim_javascript(rest);
        let bytes: Vec<u8> = base64_decode_lenient(encoded);
        let mut error_output = std::io::stderr().lock();
        let _ = error_output.write_all(bytes.as_slice());
        let _ = error_output.flush();
        return;
    }
    if let Some(rest) = line.strip_prefix("X ") {
        if let Some(parsed) = parse_js_whole_number(rest)
            && let Ok(mut progress) = shared.progress.lock()
        {
            progress.exit_code = Some(parsed as i32);
        }
        return;
    }
    if !trim_javascript(line).is_empty()
        && let Ok(mut progress) = shared.progress.lock()
    {
        progress.other_lines.push(line.to_owned());
    }
}

/// What one attempt to run a Windows command saw.
struct WindowsExecAttempt {
    /// Whether the guest script printed its start marker.
    started: bool,
    /// Guest process number when one was printed.
    pid: Option<i64>,
    /// Exit code when one was printed.
    exit_code: Option<i32>,
    /// Whether the caller's abort stopped the wait.
    aborted: bool,
    /// Whether the start bound stopped the wait.
    start_timed_out: bool,
    /// What the failure sentence names.
    detail: String,
}

/// Run one attempt of the Windows guest command and answer what it saw.
fn run_windows_exec_attempt(
    host: &mut HostSsh,
    alias: &str,
    folder: &str,
    input: Option<&str>,
    script: &str,
    scp_command: &(String, Vec<String>),
) -> Result<WindowsExecAttempt, String> {
    let timeout_ms: u64 = start_timeout_ms();
    let shared: Arc<AttemptShared> = Arc::new(AttemptShared {
        progress: Mutex::new(AttemptProgress {
            started: false,
            pid: Option::None,
            exit_code: Option::None,
            other_lines: Vec::new(),
        }),
        started_at: Instant::now(),
        start_timeout_ms: timeout_ms,
        start_timed_out: AtomicBool::new(false),
    });
    let script_path: String = host_path_child(
        folder,
        format!("mvm-machine-exec-{}.ps1", unique_token()).as_str(),
    );
    let content: String = format!(
        "$ProgressPreference = 'SilentlyContinue'\n{}\n{}",
        maker_identity_first_act_script(folder),
        script
    );
    write_host_binary(
        host,
        alias,
        script_path.as_str(),
        content.as_bytes(),
        scp_command,
    )?;
    let words: Vec<String> = vec![
        String::from("powershell"),
        String::from("-NoProfile"),
        String::from("-NonInteractive"),
        String::from("-ExecutionPolicy"),
        String::from("Bypass"),
        String::from("-File"),
        script_path.clone(),
    ];
    let line_shared: Arc<AttemptShared> = Arc::clone(&shared);
    let abort_shared: Arc<AttemptShared> = Arc::clone(&shared);
    let mut on_line = |line: &str| {
        apply_progress_line(line, line_shared.as_ref());
    };
    let mut should_abort = || {
        let timed_out_already: bool = abort_shared.start_timed_out.load(Ordering::Relaxed);
        if timed_out_already {
            return true;
        }
        let elapsed: Duration = abort_shared.started_at.elapsed();
        if elapsed < Duration::from_millis(abort_shared.start_timeout_ms) {
            return false;
        }
        let unstarted: bool = match abort_shared.progress.lock() {
            Ok(progress) => !progress.started && progress.exit_code.is_none(),
            Err(_poisoned) => false,
        };
        if unstarted {
            abort_shared.start_timed_out.store(true, Ordering::Relaxed);
            return true;
        }
        return false;
    };
    let streamed: Result<crate::ssh_to_a_host::HostLinesAnswer, HostError> =
        run_on_host_lines(host, alias, words.as_slice(), input, &mut on_line, &mut should_abort);
    let _ = remove_host_file(host, alias, script_path.as_str());
    let answer = match streamed {
        Ok(found) => found,
        Err(error) => return Err(error.message),
    };
    let stderr_trimmed: String = trim_javascript(answer.stderr.as_str()).to_owned();
    let messages_trimmed: String = trim_javascript(answer.messages.as_str()).to_owned();
    let progress_snapshot: (bool, Option<i64>, Option<i32>, String) = match shared.progress.lock() {
        Ok(progress) => (
            progress.started,
            progress.pid,
            progress.exit_code,
            trim_javascript(progress.other_lines.join("\n").as_str()).to_owned(),
        ),
        Err(_poisoned) => (false, Option::None, Option::None, String::new()),
    };
    let (started, pid, exit_code, other_text) = progress_snapshot;
    let mut pieces: Vec<String> = Vec::new();
    if !stderr_trimmed.is_empty() {
        pieces.push(stderr_trimmed);
    }
    if !messages_trimmed.is_empty() {
        pieces.push(messages_trimmed);
    }
    if !other_text.is_empty() {
        pieces.push(other_text);
    }
    let joined: String = pieces.join(" ");
    let status: Option<i32> = answer.status;
    let detail: String = if joined.is_empty() {
        let status_text: String = match status {
            Some(code) => code.to_string(),
            None => String::from("none"),
        };
        format!("it ended with status {status_text}")
    } else {
        joined
    };
    let start_timed_out: bool = shared.start_timed_out.load(Ordering::Relaxed);
    return Ok(WindowsExecAttempt {
        started,
        pid,
        exit_code,
        aborted: answer.aborted && !start_timed_out,
        start_timed_out,
        detail,
    });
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

/// End one guest process after an interrupt and ignore a stop failure.
fn stop_windows_guest_process(
    host: &mut HostSsh,
    alias: &str,
    credentials_path: &str,
    folder: &str,
    machine_id: &str,
    pid: i64,
    scp_command: &(String, Vec<String>),
) {
    let script: String = windows_guest_host_script(
        credentials_path,
        windows_machine_stop_script(machine_id, pid).as_str(),
    );
    let script_path: String = host_path_child(
        folder,
        format!("mvm-machine-stop-{}.ps1", unique_token()).as_str(),
    );
    let content: String = format!(
        "$ProgressPreference = 'SilentlyContinue'\n{}\n{}",
        maker_identity_first_act_script(folder),
        script
    );
    let written = write_host_binary(
        host,
        alias,
        script_path.as_str(),
        content.as_bytes(),
        scp_command,
    );
    if written.is_ok() {
        let words: Vec<String> = vec![
            String::from("powershell"),
            String::from("-NoProfile"),
            String::from("-NonInteractive"),
            String::from("-ExecutionPolicy"),
            String::from("Bypass"),
            String::from("-File"),
            script_path.clone(),
        ];
        let _ = run_on_host(
            host,
            alias,
            words.as_slice(),
            Option::None,
            STOP_SCRIPT_DEADLINE_MS,
        );
    }
    let _ = remove_host_file(host, alias, script_path.as_str());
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
    let marker: WindowsMarker = windows_machine_marker_of(host, alias, folder)?;
    let inner: String = windows_machine_exec_script(machine_id, words);
    let script: String = windows_guest_host_script(marker.credentials_path.as_str(), inner.as_str());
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
        let attempt: WindowsExecAttempt = run_windows_exec_attempt(
            host,
            alias,
            folder,
            input,
            script.as_str(),
            scp_command,
        )?;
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
        if !attempt.started
            && !retried
            && attempt.detail.contains(TRANSIENT_SESSION_FAILURE_TEXT)
        {
            std::thread::sleep(Duration::from_millis(retry_delay_ms()));
            retried = true;
            continue;
        }
        return Err(lost_command_message(alias, name, attempt.detail.as_str()));
    }
}
