//! What:
//!  An inert cargo stand-in for the fuzz controls fixture tests.
//!  It reads recorded outcomes beside its temporary program link,
//!  records the invocation and environment it received,
//!  and prints the recorded streams and exit state.
//! Why:
//!  The tests exercise the real shared supervisor and argument construction without starting cargo,
//!  nextest,
//!  or any campaign.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const outcome = JSON.parse(await readFile(join(programDir, 'outcomes.json'), 'utf8'))[call];
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///  `getpid`,
///  `kill_process` and `Signal` reproduce a signal-ended child.
/// Why:
///  nextest's status field is absent when a signal ended the command.
use rustix::process::{
    Signal,
    getpid,
    kill_process,
};
/// What:
///  `Deserialize` reads one recorded child outcome from `outcomes.json`.
/// Why:
///  The test writes captured stdout,
///  stderr,
///  status or signal as JSON data.
use serde::Deserialize;
/// What:
///  `Serialize` writes the invocation record line as compact JSON.
/// Why:
///  The replay test compares the recorded cwd,
///  arguments,
///  environment and inputs.
use serde::Serialize;
/// What:
///  `BTreeMap` gives a deterministic ordered map of the five cli.fuzz input names.
/// Why:
///  The invocation record lists which copied inputs were present beside cargo's cwd.
use std::collections::BTreeMap;
/// What:
///  File and OpenOptions read the recorded outcomes and counters and append invocations.
/// Why:
///  Every call appends one invocation line and advances the outcome counter.
use std::fs::{
    File,
    OpenOptions,
};
/// What:
///  Write flushes standard output and standard error before a signaled child ends.
/// Why:
///  The parent reads both captured streams even when this child kills itself.
use std::io::Write;
/// What:
///  PathBuf owns the program directory derived from the program link path.
/// Why:
///  The outcome,
///  counter and invocation files live beside that link.
use std::path::PathBuf;
/// What:
///  ExitCode returns the recorded normal exit status from main.
/// Why:
///  A nonzero status stays a normal exit rather than a panic.
use std::process::ExitCode;
/// What:
///  `Duration` gives the optional stand-in delay used by the deadline test.
/// Why:
///  A deadline branch needs a child that stays alive longer than its bound.
use std::time::Duration;

/// What:
///  `Outcome` is one recorded stream pair and exit state.
/// Why:
///  The capture files hold stdout,
///  stderr,
///  an exit status or a signal name.
#[derive(Deserialize)]
struct Outcome {
    /// The bytes written to standard output before the call ends,
    /// or nothing when the captured call wrote none.
    stdout: Option<String>,
    /// The bytes written to standard error before the call ends,
    /// or nothing when the captured call wrote none.
    stderr: Option<String>,
    /// The normal exit status,
    /// absent when a signal ended the call instead.
    status: Option<i32>,
    /// The signal name (`SIGTERM` or `SIGKILL`) the call ends itself with,
    /// or nothing for a normal exit.
    signal: Option<String>,
    /// How long the call sleeps before answering,
    /// so a supervisor deadline test has a child that outlives its bound.
    #[serde(rename = "sleepMilliseconds")]
    sleep_milliseconds: Option<u64>,
}

/// What:
///  `Invocation` is the recorded call index,
///  working folder,
///  arguments and cargo environment.
/// Why:
///  The fixture compares these fields with the captured TypeScript invocation record.
#[derive(Serialize)]
struct Invocation {
    /// Which recorded outcome this call took,
    /// counting from zero within one case folder.
    call: usize,
    /// The working folder the caller started the stand-in in.
    cwd: PathBuf,
    /// The arguments after the program name,
    /// in the order given.
    args: Vec<String>,
    /// The value of `CARGO_TARGET_DIR` the caller handed in,
    /// or nothing when it set none.
    #[serde(rename = "cargoTargetDir")]
    cargo_target_dir: Option<String>,
    /// For each of the five `cli.fuzz` input names,
    /// whether it exists beside `cwd`,
    /// which shows the copy brought every one.
    #[serde(rename = "inputsPresent")]
    inputs_present: BTreeMap<String, bool>,
}

/// What:
///  `main` reads the call's recorded outcome and prints it while recording the invocation.
/// Why:
///  The Rust runner sees the same streams,
///  status and signal as the fake cargo in the capture.
fn main() -> ExitCode {
    // What: The first argument is the program path passed to exec.
    // Why:  The case directory keeps the outcome files beside that link.
    let program_path: PathBuf = match std::env::args().next() {
        Some(text) => PathBuf::from(text),
        None => PathBuf::from("fuzz_controls_cargo_stand_in"),
    };
    let case_directory: PathBuf = match program_path.parent() {
        Some(directory) => directory.to_path_buf(),
        None => PathBuf::from("."),
    };
    // What: Read this case's outcome array from the case directory.
    // Why:  The test prepares every call's result before starting the runner.
    let outcomes_path: PathBuf = case_directory.join("outcomes.json");
    let outcomes_file: File = File::open(outcomes_path.as_path()).expect("outcomes file exists");
    let outcomes: Vec<Outcome> =
        serde_json::from_reader(outcomes_file).expect("recorded outcomes are JSON");
    // What: Read this case's call counter and choose the recorded call.
    // Why:  A multi-call scenario advances through baseline and plant outcomes in order.
    let counter_path: PathBuf = case_directory.join("counter.txt");
    let call: usize = match std::fs::read_to_string(counter_path.as_path()) {
        Ok(text) => text.trim().parse::<usize>().expect("counter is a number"),
        Err(_) => 0,
    };
    let next_call: usize = call + 1;
    std::fs::write(counter_path.as_path(), next_call.to_string()).expect("counter is written");
    let index: usize = match outcomes.len() {
        0 => panic!("recorded outcomes are not empty"),
        length => {
            if call < length {
                call
            } else {
                length - 1
            }
        }
    };
    // What: `outcome` is the recorded result for this call.
    // Why:  Its streams, status or signal drive what the parent observes.
    let outcome: &Outcome = &outcomes[index];
    // What: Record which five cli.fuzz inputs exist beside the runner's working folder.
    // Why:  The captured invocation checks the copy brought all of them.
    let cwd: PathBuf = std::env::current_dir().expect("current directory is readable");
    let mut inputs_present: BTreeMap<String, bool> = BTreeMap::<String, bool>::new();
    for name in ["Cargo.toml", "Cargo.lock", "src", "fuzz_targets", "seed"] {
        inputs_present.insert(String::from(name), cwd.join(name).exists());
    }
    // What: Build the invocation record from the arguments after the program path.
    // Why:  The fixture compares every argument word and environment setting.
    let args: Vec<String> = std::env::args().skip(1).collect();
    let invocation: Invocation = Invocation {
        call,
        cwd,
        args,
        cargo_target_dir: std::env::var("CARGO_TARGET_DIR").ok(),
        inputs_present,
    };
    // What: Append the invocation line to the case's invocation log.
    // Why:  Several runs in one scenario share one case directory.
    let invocation_path: PathBuf = case_directory.join("invocations.jsonl");
    let mut invocation_file: File = OpenOptions::new()
        .create(true)
        .append(true)
        .open(invocation_path.as_path())
        .expect("invocation log opens");
    let invocation_line: String =
        serde_json::to_string(&invocation).expect("invocation serializes");
    invocation_file
        .write_all(invocation_line.as_bytes())
        .expect("invocation line is written");
    invocation_file
        .write_all(b"\n")
        .expect("invocation line ends");
    // What: Pause when the deadline test asks for a long-running child.
    // Why:  The shared supervisor must stop this child at its bound.
    if let Some(milliseconds) = outcome.sleep_milliseconds {
        std::thread::sleep(Duration::from_millis(milliseconds));
    }
    // What: Print the recorded standard output and standard error.
    // Why:  The parent parses these exact captured bytes.
    if let Some(text) = outcome.stdout.as_deref() {
        std::io::stdout()
            .write_all(text.as_bytes())
            .expect("stdout is written");
    }
    if let Some(text) = outcome.stderr.as_deref() {
        std::io::stderr()
            .write_all(text.as_bytes())
            .expect("stderr is written");
    }
    if let Err(error) = std::io::stdout().flush() {
        panic!("stdout flushes: {error}");
    }
    if let Err(error) = std::io::stderr().flush() {
        panic!("stderr flushes: {error}");
    }
    // What: End by the recorded signal when one is present.
    // Why:  A signaled command has no exit status in the parent outcome.
    if let Some(name) = outcome.signal.as_deref() {
        let signal: Signal = match name {
            "SIGTERM" => Signal::TERM,
            "SIGKILL" => Signal::KILL,
            other => panic!("unsupported recorded signal {other}"),
        };
        kill_process(getpid(), signal).expect("the disposable stand-in signals itself");
        return ExitCode::FAILURE;
    }
    // What: Exit with the recorded status or zero when none was recorded.
    // Why:  A normal nextest run ends with its status code.
    let status: i32 = outcome.status.unwrap_or(0);
    let code: u8 = match u8::try_from(status) {
        Ok(found) => found,
        Err(_) => panic!("recorded status is a byte: {status}"),
    };
    return ExitCode::from(code);
}
