//! What:
//!  A native stand-in for one `podman images` listing in disposable fixture tests.
//! Why:
//!  The Rust tests exercise the real child start and captured output through the shared supervisor
//!  without starting Podman or touching any image,
//!  container or machine state.
//!  The stand-in records its exact argument array and answers from a fixture outcome file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // writeStandInNodePrograms({ folder, programs: { podman: '...' } });
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the JSON reader for the fixture outcome file.
///
/// What:
///     `Deserialize` derives reading the captured status,
///     stdout,
///     stderr and optional delay fields.
/// Why:
///     the fixture supplies one recorded activity without changing the host environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(path.join(directory, 'outcome.json'), 'utf8'))
/// ```
use serde::Deserialize;
/// Import file creation and append options for recording the invocation.
///
/// What:
///     `OpenOptions` appends one JSON line per invocation to `invocations.jsonl`.
/// Why:
///     the test can compare the exact argument array the ported function passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(path.join(directory, 'invocations.jsonl'), JSON.stringify(args) + '\n');
/// ```
use std::fs::OpenOptions;
/// Import the write traits for standard output,
/// standard error and the invocation file.
///
/// What:
///     `Write` exposes `write_all` and `flush` on files and standard streams.
/// Why:
///     the stand-in writes exact bytes and flushes before exiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(outcome.stdout);
/// ```
use std::io::Write;
/// Import the owned path type and path joining for the fixture files.
///
/// What:
///     `PathBuf` owns the invocation and outcome file paths below the fixture directory.
/// Why:
///     the environment names only the directory and the stand-in reads its files from there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.join(directory, 'outcome.json')
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the process exit code type.
///
/// What:
///     `ExitCode` is the status this helper process exits with.
/// Why:
///     a nonzero recorded status must be observable to the waiting parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(outcome.status);
/// ```
use std::process::ExitCode;
/// Import the delay span type for an optional sleeping outcome.
///
/// What:
///     `Duration` is the span the optional `delayMilliseconds` names.
/// Why:
///     a deadline control makes the stand-in outlive the short bound without a shell sleep program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await wait(delayMilliseconds);
/// ```
use std::time::Duration;

/// Environment variable naming the disposable fixture directory.
///
/// What:
///     holds the path that contains `outcome.json` and receives `invocations.jsonl`.
/// Why:
///     the test sets it on the child only and never changes this process's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standInDirectoryVariable = 'IMAGE_RETENTION_PODMAN_STAND_IN_DIR';
/// ```
const STAND_IN_DIRECTORY_VARIABLE: &str = "IMAGE_RETENTION_PODMAN_STAND_IN_DIR";

/// What one fixture asks the stand-in to answer.
///
/// What:
///     `StandInOutcome` holds the exit status,
///     both output strings and an optional delay in milliseconds.
/// Why:
///     every captured listing case is one recorded outcome record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Outcome = { status: number; stdout: string; stderr: string; delayMilliseconds?: number };
/// ```
#[derive(Deserialize)]
struct StandInOutcome {
    /// The process exit code the stand-in answers with.
    status: i32,
    /// The exact bytes the stand-in writes to standard output.
    stdout: String,
    /// The exact bytes the stand-in writes to standard error.
    stderr: String,
    /// Optional milliseconds to wait before writing output.
    #[serde(rename = "delayMilliseconds")]
    delay_milliseconds: Option<u64>,
}

/// Read the fixture directory path from the child-only environment variable.
///
/// What:
///     takes the variable's value or stops with a fixed sentence when it is absent.
/// Why:
///     a stand-in start outside a fixture must fail loudly instead of guessing a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directory = process.env.IMAGE_RETENTION_PODMAN_STAND_IN_DIR;
/// ```
fn fixture_directory() -> PathBuf {
    let value: Option<String> = std::env::var(STAND_IN_DIRECTORY_VARIABLE).ok();
    // What: `Some(text)` carries the fixture directory path.
    // Why:  every invocation record and outcome file lives below it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (directory === undefined) throw new Error(...);
    // return directory;
    // ```
    match value {
        Some(text) => {
            return PathBuf::from(text);
        }
        None => {
            panic!("{STAND_IN_DIRECTORY_VARIABLE} is set for the stand-in Podman");
        }
    }
}

/// Record one invocation as a JSON array line.
///
/// What:
///     serializes the arguments after the program path and appends them with a newline.
/// Why:
///     tests compare exact argument arrays and order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(path.join(directory, 'invocations.jsonl'), JSON.stringify(args) + '\n');
/// ```
fn record_invocation(
    directory: &Path,
    args: &[String],
) {
    let record_path: PathBuf = directory.join("invocations.jsonl");
    let serialized: String = serde_json::to_string(&args).expect("the argument array serializes");
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(record_path.as_path())
        .expect("the invocation record opens for appending");
    file.write_all(serialized.as_bytes())
        .expect("the serialized invocation is written");
    file.write_all(b"\n")
        .expect("the invocation line ends in a newline");
}

/// Read one fixture outcome record.
///
/// What:
///     opens `outcome.json` below the fixture directory and parses the typed record.
/// Why:
///     missing or malformed fixture data is a fixture defect and stops the helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = JSON.parse(fs.readFileSync(path.join(directory, 'outcome.json'), 'utf8'));
/// ```
fn read_outcome(directory: &Path) -> StandInOutcome {
    let outcome_path: PathBuf = directory.join("outcome.json");
    let bytes: Vec<u8> =
        std::fs::read(outcome_path.as_path()).expect("the fixture outcome file is readable");
    return serde_json::from_slice(bytes.as_slice())
        .expect("the fixture outcome file holds the expected JSON");
}

/// Answer as the stand-in Podman listing.
///
/// What:
///     records the arguments,
///     optionally sleeps,
///     writes the recorded streams and exits with the recorded status.
/// Why:
///     the ported function sees real process behavior while no real Podman is started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // write args, optional delay, stdout, stderr, then process.exit(status)
/// ```
fn main() -> ExitCode {
    // What: `directory` is the disposable fixture directory for this invocation.
    // Why:  both the invocation record and outcome file are resolved below it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = fixtureDirectory();
    // ```
    let directory: PathBuf = fixture_directory();
    // What: `args` collects the arguments after the program path.
    // Why:  the listing passes only the fixed Podman argument array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = process.argv.slice(2);
    // ```
    let args: Vec<String> = std::env::args().skip(1).collect();
    record_invocation(&directory, args.as_slice());
    // What: `outcome` is the recorded status, streams and optional delay.
    // Why:  the fixture decides the stand-in answer for this case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = JSON.parse(...);
    // ```
    let outcome: StandInOutcome = read_outcome(&directory);
    // What: `delay` is the optional sleep duration before output.
    // Why:  a deadline case needs the child to outlive a short bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const delay = outcome.delayMilliseconds ?? 0;
    // ```
    let delay: u64 = outcome.delay_milliseconds.unwrap_or(0);
    if delay > 0 {
        std::thread::sleep(Duration::from_millis(delay));
    }
    let mut stdout = std::io::stdout();
    stdout
        .write_all(outcome.stdout.as_bytes())
        .expect("recorded stdout is written");
    stdout.flush().expect("recorded stdout flushes");
    let mut stderr = std::io::stderr();
    stderr
        .write_all(outcome.stderr.as_bytes())
        .expect("recorded stderr is written");
    stderr.flush().expect("recorded stderr flushes");
    // What: `status` maps the recorded signed status to a process exit code.
    // Why:  Node's nonzero status must reach the parent on Unix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exit(outcome.status);
    // ```
    let status: u8 = u8::try_from(outcome.status).unwrap_or(1);
    return ExitCode::from(status);
}
