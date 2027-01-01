//! What:
//!  A native stand-in program for the guest execution fixture cases.
//!  It records each invocation and replays one scripted answer from its case directory:
//!  status,
//!  both streams,
//!  a copied file,
//!  a sleep,
//!  a self-signal and a written process number.
//! Why:
//!  The captured TypeScript fixtures used inert Node stand-ins;
//!  native stand-ins keep the same recorded answers without Node or shell programs in Rust tests.
//!  The program starts no guest,
//!  service manager or network action.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! fs.appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
//! const answer = answers[Math.min(index, answers.length - 1)] ?? { status: 0 };
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the whole-file write the stand-in uses for a process number and copied file.
use std::fs::write;
/// What:
///  `Write` is the trait whose `write_all` puts bytes on a stream;
///  its sibling `println!` always writes the process's own standard output and adds a newline.
/// Why:
///  the stand-in writes the answer's prepared stdout and stderr bytes verbatim,
///  and appends the call record line to its log file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(answer.stdout);
/// ```
use std::io::Write;
/// Import the owned case folder path type.
use std::path::PathBuf;
/// What:
///  `exit` ends the process at once with the given status and runs no destructors;
///  its sibling `ExitCode` returned from `main` lets the streams flush first.
/// Why:
///  `case_directory` leaves with status 2 when `GUEST_EXECUTION_STANDIN_DIR` is missing,
///  before any fixture is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(2);
/// ```
use std::process::exit;
/// What:
///  `Duration` is a length of time in seconds and nanoseconds,
///  not a moment on the clock;
///  its sibling `Instant` marks a moment.
/// Why:
///  the stand-in sleeps for the answer's `sleep_ms`,
///  and its descendant case sleeps ten seconds so the test can read the process number first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await new Promise((resolve) => setTimeout(resolve, sleepMs));
/// ```
use std::time::Duration;

/// Import the shared stand-in call recorder,
/// answer reader and stream writer.
use git_policy_cli_container_tests::stand_in_program_calls_and_answers::{
    case_directory,
    invoked_program_name,
    next_answer_of,
    record_program_call,
    text_field,
    write_stream,
};
/// What:
///  `Value` is one JSON value of any shape;
///  its sibling typed structs would need one layout per scripted answer text.
/// Why:
///  the stand-in reads each answer as an arbitrary object and reads its optional fields by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer: unknown = JSON.parse(text);
/// ```
use serde_json::Value;

/// What:
///  `Signal` names one Unix signal,
///  `getpid` answers this process's number,
///  and `kill_process` sends one signal to one process;
///  their sibling `rustix::process::kill_current_process_group` would signal a whole group.
/// Why:
///  a recorded SIGTERM,
///  SIGINT or SIGHUP answer makes the stand-in end by that signal,
///  and other answers write down its own process number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(process.pid, 'SIGTERM');
/// ```
use rustix::process::{
    Signal,
    getpid,
    kill_process,
};

// The C `signal` call, used only to ignore SIGTERM for one timeout control.
// Why: The dependency list has no `libc` crate and the symbol is linked anyway.
//
// In TS you'd write (pseudocode):
// ```ts
// process.on('SIGTERM', () => {});
// ```
unsafe extern "C" {
    /// Set one signal action and answer the previous action.
    #[link_name = "signal"]
    fn c_signal(
        signum: i32,
        handler: usize,
    ) -> usize;
}

/// End this process by one named signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(process.pid, signal);
/// ```
fn end_by_named_signal(name: &str) {
    // Map the captured signal name to rustix's signal and send it to this process.
    // Why: The signal-ended case observes a child that ended by SIGTERM.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.kill(process.pid, name);
    // ```
    let signal: Signal = match name {
        "SIGTERM" => Signal::TERM,
        "SIGINT" => Signal::INT,
        "SIGHUP" => Signal::HUP,
        _ => return,
    };
    let _sent = kill_process(getpid(), signal);
    exit(128 + signal.as_raw());
}

/// Replay one scripted answer and exit with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (answer.stdout) process.stdout.write(answer.stdout);
/// process.exit(answer.status ?? 0);
/// ```
fn main() {
    // A descendant started by another stand-in only writes its number and sleeps.
    // Why: The timeout control proves the whole group, descendants included, is gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env.DESCENDANT_PID) { writeFileSync(pidFile, String(process.pid)); setTimeout(...); return; }
    // ```
    if let Ok(descendant_pid_path) = std::env::var("GUEST_EXECUTION_STANDIN_DESCENDANT_PID") {
        let _written = write(
            descendant_pid_path.as_str(),
            getpid().as_raw_nonzero().to_string(),
        );
        std::thread::sleep(Duration::from_secs(10));
        exit(0);
    }
    // Read the invocation context, record the call and replay its answer.
    // Why: That is the whole stand-in: record, act, exit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = process.argv.slice(2); recordCall(...); const answer = nextAnswer(...); ...
    // ```
    let program_name: String = invoked_program_name();
    let argument_words: Vec<String> = std::env::args().skip(1).collect();
    let case_dir: PathBuf =
        case_directory("GUEST_EXECUTION_STANDIN_DIR", "guest execution stand-in");
    record_program_call(
        case_dir.as_path(),
        "standin-calls.jsonl",
        program_name.as_str(),
        argument_words.as_slice(),
        None,
    );
    let answer: Value = next_answer_of(case_dir.as_path(), program_name.as_str());
    // What: Holds the handle of a descendant whose standard streams are pipes,
    // so both pipe ends stay open while this stand-in sleeps.
    // Why: A step timeout must stop a descendant that holds an output pipe
    // instead of waiting on that pipe or leaving the descendant behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let heldDescendant = spawn(descendant, [], { stdio: ['ignore', 'pipe', 'pipe'] });
    // ```
    let mut _held_descendant: Option<std::process::Child> = None;
    if let Some(pid_path) = text_field(&answer, "write_pid_to") {
        let _written = write(pid_path, getpid().as_raw_nonzero().to_string());
    }
    write_stream(&mut std::io::stdout(), text_field(&answer, "stdout"));
    if let Some(byte_text) = text_field(&answer, "stdout_byte")
        && let Some(count) = answer.get("stdout_count").and_then(Value::as_u64)
    {
        let byte: u8 = byte_text.as_bytes().first().copied().unwrap_or(0);
        let mut stdout = std::io::stdout();
        let mut remaining: u64 = count;
        while remaining > 0 {
            let chunk: usize = usize::try_from(remaining.min(65_536)).unwrap_or(1);
            let block: Vec<u8> = vec![byte; chunk];
            let _written = stdout.write_all(block.as_slice());
            remaining = remaining.saturating_sub(chunk as u64);
        }
        let _flushed = stdout.flush();
    }
    write_stream(&mut std::io::stderr(), text_field(&answer, "stderr"));
    if let Some(copy_text) = text_field(&answer, "copy_to_last")
        && let Some(last_path) = argument_words.last()
    {
        let _written = write(last_path, copy_text);
    }
    if answer.get("ignore_sigterm").and_then(Value::as_bool) == Some(true) {
        // SAFETY: `c_signal` takes one signal number and one action value; 1 is SIG_IGN.
        let _previous: usize = unsafe { c_signal(Signal::TERM.as_raw(), 1) };
    }
    if let Some(descendant_pid_path) = text_field(&answer, "spawn_descendant_pid_to") {
        let _spawned = std::process::Command::new(
            std::env::current_exe().expect("the stand-in has a program path"),
        )
        .env_clear()
        .env(
            "GUEST_EXECUTION_STANDIN_DESCENDANT_PID",
            descendant_pid_path,
        )
        .stdin(std::process::Stdio::null())
        .spawn();
    }
    if let Some(descendant_pid_path) = text_field(&answer, "spawn_descendant_holding_pipe_pid_to") {
        // What: Starts the same native stand-in as a descendant with piped standard output and error,
        // keeping its child handle in `_held_descendant`.
        // Why: Its inherited pipes remain open while the descendant lives,
        // which is the output-pipe holder the cleanup controls exercise.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // heldDescendant = spawn(process.execPath, [...], { stdio: ['ignore', 'pipe', 'pipe'] });
        // ```
        let spawned = std::process::Command::new(
            std::env::current_exe().expect("the stand-in has a program path"),
        )
        .env_clear()
        .env(
            "GUEST_EXECUTION_STANDIN_DESCENDANT_PID",
            descendant_pid_path,
        )
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn();
        if let Ok(child) = spawned {
            _held_descendant = Some(child);
        }
    }
    if let Some(sleep_milliseconds) = answer.get("sleep_ms").and_then(Value::as_u64) {
        std::thread::sleep(Duration::from_millis(sleep_milliseconds));
    }
    if let Some(signal_name) = text_field(&answer, "signal") {
        end_by_named_signal(signal_name);
    }
    let status: i32 = answer
        .get("status")
        .and_then(Value::as_i64)
        .and_then(|code| return i32::try_from(code).ok())
        .unwrap_or(0);
    exit(status);
}
