//! What:
//!  A native disposable stand-in for one `podman info` security query used by Rust tests.
//! Why:
//!  The container profile tests need podman's printed output,
//!  exit status and invocation words without starting a real podman or touching host configuration.
//!  A native binary serves where a shell or Node stand-in would add a language dependency.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const answer = loadRecordedAnswer(); recordInvocation(); write(answer.stdout); exit(answer.status);
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the signal helpers for the signaled-query control.
///
/// What:
///     `getpid` names this disposable stand-in and `kill_process` sends one signal to it.
///     Its sibling a shell `kill` would add a shell process.
/// Why:
///     One control checks the signal-ended podman failure sentence without signaling any other process.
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
/// Import the deserialize derive for the recorded answer.
///
/// What:
///     `Deserialize` lets the stand-in read its answer JSON file into fixed fields.
///     Its sibling `serde_json::Value` would need each field read with a runtime type check.
/// Why:
///     Each test writes one small answer record with stdout,
///     stderr,
///     status and optional sleep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(answerPath, 'utf8'))
/// ```
use serde::Deserialize;
/// Import the serialize derive for the recorded invocation record.
///
/// What:
///     `Serialize` writes the invocation struct in field order.
///     Its sibling building JSON text by hand could escape arguments wrongly.
/// Why:
///     Tests assert the exact podman argument array and marker environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ args: process.argv.slice(2), marker: process.env.GATE_PROFILE_CAPTURE_MARKER ?? null })
/// ```
use serde::Serialize;
/// Import standard error writing.
///
/// What:
///     `Write` provides `write_all` for standard output and standard error.
///     Its sibling `print!` adds no exit-status control.
/// Why:
///     The stand-in writes exact fixture bytes to both streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(answer.stdout); process.stderr.write(answer.stderr);
/// ```
use std::io::Write;
/// Import the sleep type for the shortened deadline control.
///
/// What:
///     `Duration` holds the requested sleep span.
///     Its sibling a busy loop would consume host CPU.
/// Why:
///     One control makes the query outlast a shortened ceiling without load.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await new Promise((resolve) => setTimeout(resolve, sleepMilliseconds));
/// ```
use std::time::Duration;

/// One recorded podman answer the stand-in prints and exits with.
///
/// What:
///     `RecordedAnswer` holds the two streams,
///     the exit status and an optional sleep;
///     its sibling reading fields ad hoc would hide defaults.
/// Why:
///     Tests write this JSON beside the invocation record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedAnswer = { stdout: string; stderr: string; status: number; sleepMilliseconds?: number };
/// ```
#[derive(Deserialize)]
struct RecordedAnswer {
    /// The exact standard output bytes as UTF-8 text.
    stdout: String,
    /// The exact standard error bytes as UTF-8 text.
    stderr: String,
    /// The exit status the stand-in returns.
    status: i32,
    /// How long the stand-in sleeps before it prints,
    /// zero when absent.
    #[serde(rename = "sleepMilliseconds", default)]
    sleep_milliseconds: u64,
    /// The signal the stand-in sends itself instead of exiting,
    /// when a control asks.
    #[serde(default)]
    signal: Option<String>,
}

/// One recorded invocation of the stand-in podman.
///
/// What:
///     `RecordedInvocation` holds the argument words and the marker environment value.
///     Its sibling a raw string would not compare argument boundaries.
/// Why:
///     Tests compare the exact `info --format ...` argument array and environment marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedInvocation = { args: string[]; marker: string | null };
/// ```
#[derive(Serialize)]
struct RecordedInvocation {
    /// The argument words after the program name.
    args: Vec<String>,
    /// The capture marker environment value,
    /// or null when absent.
    marker: Option<String>,
}

/// Print the recorded answer,
/// record the invocation,
/// sleep if asked and exit with the status.
///
/// What:
///     reads the paths and marker from environment variables the test sets,
///     records the argument words and marker when a path is given,
///     sleeps for a shortened deadline control,
///     writes both streams and exits with the recorded status.
/// Why:
///     The production podman query runner is exercised without a real podman.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main() {
///   const answer = JSON.parse(readFileSync(process.env.GATE_PROFILE_PODMAN_ANSWER_PATH, 'utf8'));
///   if (process.env.GATE_PROFILE_PODMAN_INVOCATION_PATH) writeFileSync(..., JSON.stringify({ args: process.argv.slice(2), marker: process.env.GATE_PROFILE_CAPTURE_MARKER ?? null }));
///   if (answer.sleepMilliseconds) Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, answer.sleepMilliseconds);
///   process.stdout.write(answer.stdout);
///   process.stderr.write(answer.stderr);
///   process.exit(answer.status);
/// }
/// ```
fn main() {
    let answer_path: String = std::env::var("GATE_PROFILE_PODMAN_ANSWER_PATH")
        .expect("the test sets the answer file path");
    let answer_text: String =
        std::fs::read_to_string(answer_path.as_str()).expect("the answer file is readable");
    let answer: RecordedAnswer =
        serde_json::from_str(answer_text.as_str()).expect("the answer file is JSON");
    if let Ok(invocation_path) = std::env::var("GATE_PROFILE_PODMAN_INVOCATION_PATH") {
        let mut args: Vec<String> = Vec::new();
        for argument in std::env::args().skip(1) {
            // What: `push` adds one argument word after the program name.
            // Why:  the invocation records the complete argument array.
            args.push(argument);
        }
        let marker: Option<String> = std::env::var("GATE_PROFILE_CAPTURE_MARKER").ok();
        // What: construct the invocation record with the arguments and marker value.
        // Why:  tests compare both facts.
        let invocation: RecordedInvocation = RecordedInvocation {
            args,
            marker,
        };
        let invocation_text: String =
            serde_json::to_string_pretty(&invocation).expect("the invocation record serializes");
        // What: `format!` appends the trailing newline the fixture files use.
        // Why:  the invocation JSON file is a readable record.
        let invocation_document: String = format!("{}\n", invocation_text);
        std::fs::write(invocation_path.as_str(), invocation_document.as_bytes())
            .expect("the invocation record is written");
    }
    if let Some(signal_text) = answer.signal.as_deref() {
        let signal: Signal = match signal_text {
            "SIGTERM" => Signal::TERM,
            _ => panic!("unsupported recorded test signal {signal_text}"),
        };
        // What: `kill_process(getpid(), SIGTERM)` ends this stand-in with that signal.
        // Why:  the control names only the process number its own start created.
        kill_process(getpid(), signal).expect("the disposable stand-in signals itself");
        return;
    }
    if answer.sleep_milliseconds > 0 {
        // What: `sleep` waits without consuming CPU for the shortened deadline control.
        // Why:  the runner's ceiling kills the stand-in while it waits.
        std::thread::sleep(Duration::from_millis(answer.sleep_milliseconds));
    }
    let mut stdout = std::io::stdout().lock();
    stdout
        .write_all(answer.stdout.as_bytes())
        .expect("standard output writes");
    stdout.flush().expect("standard output flushes");
    let mut stderr = std::io::stderr().lock();
    stderr
        .write_all(answer.stderr.as_bytes())
        .expect("standard error writes");
    stderr.flush().expect("standard error flushes");
    // What: `exit` ends the process with the recorded status.
    // Why:  the runner reads the status from the child's exit state.
    std::process::exit(answer.status);
}
