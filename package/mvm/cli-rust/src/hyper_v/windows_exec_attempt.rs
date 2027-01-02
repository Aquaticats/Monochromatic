//! What:
//!     Runs one attempt of a Windows Hyper-V machine's exec script and reads its progress lines.
//! Why:
//!     The command's streams pass to the caller while its start bound watches for the first marker.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/hyper-v/windows-machine-exec-attempt.ts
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

/// Import the host binary upload.
use super::host_upload::write_host_binary;
/// Import the path helper.
use super::powershell_scripts::host_path_child;
/// Import the maker identity script helper.
use super::windows_guest_scripts::maker_identity_first_act_script;
/// Import the start bound reader.
use crate::hyper_v::windows_exec_attempt_bounds::{
    parse_js_whole_number,
    start_timeout_ms,
};
/// Import the host file removal.
use crate::starting_programs_and_ssh::notes_on_a_host::{
    HostOs,
    remove_host_file,
};
/// Import the shared host call and script helpers.
use crate::starting_programs_and_ssh::ssh_to_a_host::{
    HostError,
    HostSsh,
    base64_decode_lenient,
    run_on_host_lines,
    unique_token,
};
/// Import JavaScript's own whitespace trim.
use monochromatic_javascript_text::trim_javascript;
/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's standard output and standard error destinations.
///     Its sibling is this process's own value for other providers not moved yet.
/// Why:
///     The command's progress lines write to the streams of who asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;
/// Import the shared atomic flag and mutex for the attempt state.
use std::sync::{
    Arc,
    Mutex,
    atomic::{
        AtomicBool,
        Ordering,
    },
};
/// Import the clock span types for the start bound.
use std::time::{
    Duration,
    Instant,
};

/// What one attempt of the Windows exec script saw so far.
struct AttemptProgress {
    /// Whether the guest script printed its start marker.
    pub(super) started: bool,
    /// Guest process number the start marker named.
    pub(super) pid: Option<i64>,
    /// Exit code the guest script printed.
    pub(super) exit_code: Option<i32>,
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
    pub(super) start_timed_out: AtomicBool,
}

/// Apply one progress line to the attempt state and forward its chunk.
fn apply_progress_line(
    line: &str,
    shared: &AttemptShared,
    who: &WhoAsked,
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
        let _ = who.write_output(bytes.as_slice());
        return;
    }
    if let Some(rest) = line.strip_prefix("E ") {
        let encoded: &str = trim_javascript(rest);
        let bytes: Vec<u8> = base64_decode_lenient(encoded);
        let _ = who.write_error(bytes.as_slice());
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
pub(super) struct WindowsExecAttempt {
    /// Whether the guest script printed its start marker.
    pub(super) started: bool,
    /// Guest process number when one was printed.
    pub(super) pid: Option<i64>,
    /// Exit code when one was printed.
    pub(super) exit_code: Option<i32>,
    /// Whether the caller's abort stopped the wait.
    pub(super) aborted: bool,
    /// Whether the start bound stopped the wait.
    pub(super) start_timed_out: bool,
    /// What the failure sentence names.
    pub(super) detail: String,
}

/// Run one attempt of the Windows guest command and answer what it saw.
pub(super) fn run_windows_exec_attempt(
    host: &mut HostSsh,
    alias: &str,
    folder: &str,
    input: Option<&str>,
    script: &str,
    scp_command: &(String, Vec<String>),
) -> Result<WindowsExecAttempt, String> {
    let timeout_ms: u64 = start_timeout_ms(&host.who);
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
    let output_who: WhoAsked = host.who.clone();
    let mut on_line = |line: &str| {
        apply_progress_line(line, line_shared.as_ref(), &output_who);
    };
    let mut should_abort = || {
        if WhoAsked::of_this_process().asked_to_end() {
            return true;
        }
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
    let streamed: Result<
        crate::starting_programs_and_ssh::ssh_to_a_host::HostLinesAnswer,
        HostError,
    > = run_on_host_lines(
        host,
        alias,
        words.as_slice(),
        input,
        &mut on_line,
        &mut should_abort,
    );
    let _ = remove_host_file(host, alias, HostOs::Windows, script_path.as_str());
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
