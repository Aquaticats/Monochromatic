//! What:
//!  An inert cargo stand-in for the fuzz controls executable fixture tests.
//!  It finds its outcome files beside its own executable path,
//!  records each invocation and environment,
//!  and prints recorded streams and exit state.
//! Why:
//!  The runnable executable starts `cargo` by name from PATH,
//!  so the stand-in must find its case folder from its own path rather than argv[0].
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const outcome = JSON.parse(readFileSync(join(__dirname, 'outcomes.json'), 'utf8'))[call];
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
///  The fixture writes captured stdout,
///  stderr,
///  status or signal as JSON data.
use serde::Deserialize;
/// What:
///  `Serialize` writes the invocation record line as compact JSON.
/// Why:
///  The replay test compares the recorded cwd,
///  arguments,
///  environment and input presence.
use serde::Serialize;
/// What:
///  `BTreeMap` gives a deterministic ordered map of the five cli.fuzz input names.
///  Its sibling `HashMap` has no stable key order.
/// Why:
///  The invocation record lists which copied inputs were present beside cargo's cwd.
use std::collections::BTreeMap;
/// What:
///  `File` and `OpenOptions` read outcomes and append invocation lines.
///  Their sibling `fs::write` alone cannot append a log line per call.
/// Why:
///  Every call advances the outcome counter and appends one invocation record.
use std::fs::{
    File,
    OpenOptions,
};
/// What:
///  `Write` flushes standard streams before a signaled child ends.
/// Why:
///  The parent reads both captured streams even when this child kills itself.
use std::io::Write;
/// What:
///  `PathBuf` owns the case directory derived from the executable path.
/// Why:
///  Outcomes,
///  counter and invocation lines live beside the copied stand-in.
use std::path::PathBuf;
/// What:
///  `ExitCode` returns the recorded normal exit status.
/// Why:
///  A nonzero status stays a normal exit rather than a panic.
use std::process::ExitCode;
/// What:
///  `Duration` gives the optional recorded stand-in delay.
/// Why:
///  The outcome schema keeps this field for capture parity even when no case sleeps.
use std::time::Duration;

/// What:
///  `Outcome` is one recorded stream pair and exit state.
/// Why:
///  Captured cases hold stdout,
///  stderr,
///  an exit status or a signal name.
#[derive(Deserialize)]
struct Outcome {
    /// Standard output text to print before exiting.
    stdout: Option<String>,
    /// Standard error text to print before exiting.
    stderr: Option<String>,
    /// Normal exit status when no signal ends the child.
    status: Option<i32>,
    /// Signal name when the child ends by signal.
    signal: Option<String>,
    /// Optional pause before writing streams.
    #[serde(rename = "sleepMilliseconds")]
    sleep_milliseconds: Option<u64>,
}

/// What:
///  `Invocation` is the recorded call index,
///  working folder,
///  arguments and cargo environment.
/// Why:
///  The fixture compares these fields with the TypeScript capture.
#[derive(Serialize)]
struct Invocation {
    /// Zero-based call number in the case's outcomes sequence.
    call: usize,
    /// Working folder cargo started in.
    cwd: PathBuf,
    /// Arguments after the program word.
    args: Vec<String>,
    /// Value of `CARGO_TARGET_DIR` when set.
    #[serde(rename = "cargoTargetDir")]
    cargo_target_dir: Option<String>,
    /// Which copied cli.fuzz inputs exist beside the working folder.
    #[serde(rename = "inputsPresent")]
    inputs_present: BTreeMap<String, bool>,
}

/// What:
///  `main` records one invocation and emits the recorded outcome.
/// Why:
///  The runnable executable observes the same streams,
///  status and signal as the TypeScript capture.
fn main() -> ExitCode {
    // What: Read the running executable path from the kernel.
    // Why:  The case directory is the parent of the copied stand-in path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const programPath = process.execPath;
    // ```
    let program_path: PathBuf = match std::env::current_exe() {
        Ok(found) => found,
        Err(error) => panic!("read stand-in executable path: {error}"),
    };
    // What: `case_directory` is the folder holding outcomes.json and the call counter.
    // Why:  The fixture writes those files beside the copied cargo path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const caseDirectory = dirname(programPath);
    // ```
    let case_directory: PathBuf = match program_path.parent() {
        Some(directory) => directory.to_path_buf(),
        None => PathBuf::from("."),
    };
    // What: Read this case's outcome array from outcomes.json.
    // Why:  The test prepares every call's result before starting the executable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcomes = JSON.parse(readFileSync(join(caseDirectory, 'outcomes.json'), 'utf8'));
    // ```
    let outcomes_path: PathBuf = case_directory.join("outcomes.json");
    let outcomes_file: File = match File::open(outcomes_path.as_path()) {
        Ok(file) => file,
        Err(error) => panic!("open outcomes {}: {error}", outcomes_path.display()),
    };
    let outcomes: Vec<Outcome> = match serde_json::from_reader(outcomes_file) {
        Ok(parsed) => parsed,
        Err(error) => panic!("parse outcomes {}: {error}", outcomes_path.display()),
    };
    // What: Read the case's call counter and advance it.
    // Why:  Multi-call scenarios step through baseline and plant outcomes in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const call = Number(existsSync(counterPath) ? readFileSync(counterPath, 'utf8') : '0');
    // writeFileSync(counterPath, String(call + 1));
    // ```
    let counter_path: PathBuf = case_directory.join("counter.txt");
    let call: usize = match std::fs::read_to_string(counter_path.as_path()) {
        Ok(text) => match text.trim().parse::<usize>() {
            Ok(value) => value,
            Err(error) => panic!("parse call counter: {error}"),
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => 0,
        Err(error) => panic!("read call counter: {error}"),
    };
    let next_call: usize = call + 1;
    if let Err(error) = std::fs::write(counter_path.as_path(), next_call.to_string()) {
        panic!("write call counter: {error}");
    }
    // What: Choose the recorded outcome for this call or clamp to the last one.
    // Why:  The existing fixture stand-in clamps extra calls to the final outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const index = call < outcomes.length ? call : outcomes.length - 1;
    // ```
    if outcomes.is_empty() {
        panic!("recorded outcomes are not empty");
    }
    let index: usize = if call < outcomes.len() {
        call
    } else {
        outcomes.len() - 1
    };
    // What: `outcome` is the recorded result for this call.
    // Why:  Its streams, status or signal drive what the parent observes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = outcomes[index];
    // ```
    let outcome: &Outcome = &outcomes[index];
    // What: Read the working folder cargo was started in.
    // Why:  The invocation record and input presence checks both use it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cwd = process.cwd();
    // ```
    let cwd: PathBuf = match std::env::current_dir() {
        Ok(found) => found,
        Err(error) => panic!("read stand-in working directory: {error}"),
    };
    // What: Record which five cli.fuzz inputs exist beside the working folder.
    // Why:  The captured invocation checks the copy brought all of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inputsPresent = Object.fromEntries(['Cargo.toml', ...].map((name) => [name, existsSync(join(cwd, name))]));
    // ```
    let mut inputs_present: BTreeMap<String, bool> = BTreeMap::<String, bool>::new();
    for name in ["Cargo.toml", "Cargo.lock", "src", "fuzz_targets", "seed"] {
        inputs_present.insert(String::from(name), cwd.join(name).exists());
    }
    // What: Build the invocation record from the arguments after the program word.
    // Why:  The fixture compares every argument word and environment setting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = process.argv.slice(2);
    // ```
    let args: Vec<String> = std::env::args().skip(1).collect();
    let invocation: Invocation = Invocation {
        call,
        cwd,
        args,
        cargo_target_dir: std::env::var("CARGO_TARGET_DIR").ok(),
        inputs_present,
    };
    // What: Append this call's invocation record to the case log.
    // Why:  Several calls in one case share one program folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // appendFileSync(join(caseDirectory, 'invocations.jsonl'), JSON.stringify(invocation) + '\n');
    // ```
    let invocation_path: PathBuf = case_directory.join("invocations.jsonl");
    let mut invocation_file: File = match OpenOptions::new()
        .create(true)
        .append(true)
        .open(invocation_path.as_path())
    {
        Ok(file) => file,
        Err(error) => panic!("open invocation log {}: {error}", invocation_path.display()),
    };
    let invocation_line: String = match serde_json::to_string(&invocation) {
        Ok(line) => line,
        Err(error) => panic!("serialize invocation: {error}"),
    };
    if let Err(error) = invocation_file.write_all(invocation_line.as_bytes()) {
        panic!("write invocation line: {error}");
    }
    if let Err(error) = invocation_file.write_all(b"\n") {
        panic!("write invocation line ending: {error}");
    }
    // What: Pause when a recorded outcome asks for a delay.
    // Why:  Keeps outcome schema parity with the shared fixture stand-in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outcome.sleepMilliseconds) await wait(outcome.sleepMilliseconds);
    // ```
    if let Some(milliseconds) = outcome.sleep_milliseconds {
        std::thread::sleep(Duration::from_millis(milliseconds));
    }
    // What: Print the recorded standard output.
    // Why:  The parent parses these exact captured bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outcome.stdout) process.stdout.write(outcome.stdout);
    // ```
    if let Some(text) = outcome.stdout.as_deref()
        && let Err(error) = std::io::stdout().write_all(text.as_bytes())
    {
        panic!("write stand-in stdout: {error}");
    }
    // What: Print the recorded standard error.
    // Why:  Both streams join into the parsed controls outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outcome.stderr) process.stderr.write(outcome.stderr);
    // ```
    if let Some(text) = outcome.stderr.as_deref()
        && let Err(error) = std::io::stderr().write_all(text.as_bytes())
    {
        panic!("write stand-in stderr: {error}");
    }
    // What: Flush both streams before any signal or exit.
    // Why:
    //  A signal-ended child must leave its output readable by the parent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await flushStreams();
    // ```
    if let Err(error) = std::io::stdout().flush() {
        panic!("flush stand-in stdout: {error}");
    }
    if let Err(error) = std::io::stderr().flush() {
        panic!("flush stand-in stderr: {error}");
    }
    // What: End by signal when the recorded outcome names one.
    // Why:  A signaled command has no exit status in the parent outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outcome.signal) process.kill(process.pid, outcome.signal);
    // ```
    if let Some(name) = outcome.signal.as_deref() {
        let signal: Signal = match name {
            "SIGTERM" => Signal::TERM,
            "SIGKILL" => Signal::KILL,
            other => panic!("unsupported recorded signal {other}"),
        };
        if let Err(error) = kill_process(getpid(), signal) {
            panic!("stand-in signals itself: {error}");
        }
        return ExitCode::FAILURE;
    }
    // What: Exit with the recorded status or zero when none was recorded.
    // Why:  A normal nextest run ends with its status code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exit(outcome.status ?? 0);
    // ```
    let status: i32 = outcome.status.unwrap_or(0);
    let code: u8 = match u8::try_from(status) {
        Ok(found) => found,
        Err(_) => panic!("recorded status is a byte: {status}"),
    };
    return ExitCode::from(code);
}
