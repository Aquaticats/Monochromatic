//! What:
//!  An inert cargo stand-in for the tool lock check fixture tests.
//!  It reads recorded outcomes from a directory named by environment,
//!  records each call's directory and arguments,
//!  and writes the recorded streams,
//!  status,
//!  signal or delay.
//! Why:
//!  The fixture tests must prove the exact cargo arguments,
//!  working directories and report lines without running real cargo,
//!  and a native helper avoids Node or shell fixture programs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const outcome = JSON.parse(readFileSync(join(dir, 'outcomes.json'), 'utf8'))[call];
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import process identity and signal delivery for a signal-ended cargo case.
use rustix::process::{
    Signal,
    getpid,
    kill_process,
};
/// Import deserialization for recorded outcomes and serialization for invocation records.
use serde::{
    Deserialize,
    Serialize,
};
/// Import the ordered map of copied-input presence flags.
///
/// What:
///  `BTreeMap` keeps input names in sorted order;
///  its sibling `HashMap` has no iteration order.
/// Why:
///  The invocation record names the same five checked inputs on every run.
use std::collections::BTreeMap;
/// Import filesystem and file-writing helpers for the case records.
use std::fs::OpenOptions;
/// Import `Write` to send recorded standard output and error before ending.
use std::io::Write;
/// Import path types for the case directory and current working directory.
use std::path::{
    Path,
    PathBuf,
};
/// Import the typed process exit code.
use std::process::ExitCode;
/// Import the duration type for the recorded delay.
use std::time::Duration;

/// Environment variable naming the case directory with outcomes and records.
const STAND_IN_DIRECTORY_VARIABLE: &str = "TOOL_LOCK_CHECK_STAND_IN_DIR";

/// What:
///  One recorded cargo outcome,
///  with streams,
///  status,
///  signal and optional delay.
/// Why:
///  The fixture stores each call's answer as one JSON object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Outcome = { stdout?: string; stderr?: string; status?: number; signal?: string; sleepMilliseconds?: number };
/// ```
#[derive(Deserialize)]
struct Outcome {
    /// Recorded standard output text.
    stdout: Option<String>,
    /// Recorded standard error text.
    stderr: Option<String>,
    /// Recorded exit status,
    /// zero when absent.
    status: Option<i32>,
    /// Recorded Node-style signal name that ends this process.
    signal: Option<String>,
    /// Recorded delay in milliseconds before the output and exit.
    #[serde(rename = "sleepMilliseconds")]
    sleep_milliseconds: Option<u64>,
}

/// What:
///  One recorded cargo invocation.
/// Why:
///  Tests compare the call number,
///  directory,
///  exact arguments and checked input presence with the captured run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Invocation = { call: number; cwd: string; args: string[]; cargoTargetDir: string | null; inputsPresent: Record<string, boolean> };
/// ```
#[derive(Serialize)]
struct Invocation {
    /// Zero-based call index for this case.
    call: usize,
    /// Directory cargo ran in.
    cwd: PathBuf,
    /// Arguments after the program name.
    args: Vec<String>,
    /// Environment cargo target folder,
    /// or null when absent.
    #[serde(rename = "cargoTargetDir")]
    cargo_target_dir: Option<String>,
    /// Whether each five setup inputs exists in the working directory.
    #[serde(rename = "inputsPresent")]
    inputs_present: BTreeMap<String, bool>,
}

/// What:
///  Reads one optional environment variable as text.
/// Why:
///  Absent `CARGO_TARGET_DIR` must be recorded as null rather than guessed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.CARGO_TARGET_DIR ?? null
/// ```
fn optional_environment(name: &str) -> Option<String> {
    return std::env::var(name).ok();
}

/// What:
///  Reads the case directory named by the stand-in environment variable.
/// Why:
///  A stand-in without its case directory cannot place outcomes or records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directory = process.env.TOOL_LOCK_CAPTURE_PROGRAM_DIR;
/// if (directory === undefined) throw new Error('missing case directory');
/// ```
fn case_directory() -> PathBuf {
    if let Ok(text) = std::env::var(STAND_IN_DIRECTORY_VARIABLE) {
        return PathBuf::from(text);
    }
    let program_path: Option<String> = std::env::args().next();
    if let Some(text) = program_path {
        let path: PathBuf = PathBuf::from(text);
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            return parent.to_path_buf();
        }
    }
    eprintln!("tool lock check stand-in: {STAND_IN_DIRECTORY_VARIABLE} is missing");
    std::process::exit(2);
}

/// What:
///  Reads the most recent call index and advances its counter file.
/// Why:
///  A refresh calls cargo twice in one directory and each outcome belongs to one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let call = 0; try { call = parseInt(readFileSync(counterPath, 'utf8'), 10) || 0; } catch {}
/// writeFileSync(counterPath, String(call + 1));
/// ```
fn next_call_index(directory: &Path) -> usize {
    let counter_path: PathBuf = directory.join("counter.txt");
    let call: usize = match std::fs::read_to_string(counter_path.as_path()) {
        Ok(text) => text.trim().parse::<usize>().unwrap_or(0),
        Err(_missing) => 0,
    };
    let next: usize = call.saturating_add(1);
    std::fs::write(counter_path.as_path(), next.to_string()).expect("the call counter writes");
    return call;
}

/// What:
///  Builds the five checked input presence flags for one working directory.
/// Why:
///  The recorded invocation matches the captured TypeScript stand-in exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inputsPresent = {};
/// for (const name of ['Cargo.toml', 'Cargo.lock', 'src', 'fuzz_targets', 'seed']) inputsPresent[name] = existsSync(join(cwd, name));
/// ```
fn inputs_present_in(cwd: &Path) -> BTreeMap<String, bool> {
    let mut flags: BTreeMap<String, bool> = BTreeMap::new();
    for name in ["Cargo.toml", "Cargo.lock", "src", "fuzz_targets", "seed"] {
        flags.insert(String::from(name), cwd.join(name).exists());
    }
    return flags;
}

/// What:
///  Appends one call record line to the case's invocation log.
/// Why:
///  Tests compare the exact argument arrays and working directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendFileSync(join(dir, 'invocations.jsonl'), JSON.stringify(invocation) + '\n');
/// ```
fn record_invocation(
    directory: &Path,
    invocation: &Invocation,
) {
    let record_path: PathBuf = directory.join("invocations.jsonl");
    let line: String = serde_json::to_string(invocation).expect("the invocation record serializes");
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(record_path.as_path())
        .expect("the invocation log opens for appending");
    file.write_all(line.as_bytes())
        .expect("the invocation line writes");
    file.write_all(b"\n")
        .expect("the invocation newline writes");
}

/// What:
///  Ends this stand-in by one recorded Node-style signal name.
/// Why:
///  The signal-ended cargo case observes a signaled child with status minus one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(process.pid, signal); await new Promise(() => {});
/// ```
fn end_by_signal(name: &str) -> ExitCode {
    let signal: Signal = match name {
        "SIGTERM" => Signal::TERM,
        "SIGKILL" => Signal::KILL,
        "SIGINT" => Signal::INT,
        _ => {
            return ExitCode::from(2);
        }
    };
    let _sent = kill_process(getpid(), signal);
    std::thread::sleep(Duration::from_secs(5));
    return ExitCode::FAILURE;
}

/// What:
///  Replays one recorded outcome for the current call and returns its status.
/// Why:
///  The tested command observes cargo's streams and exit state without real cargo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = outcomes[Math.min(call, outcomes.length - 1)] ?? {};
/// if (outcome.sleepMilliseconds) Atomics.wait(...);
/// write(1, outcome.stdout ?? ''); write(2, outcome.stderr ?? ''); process.exit(outcome.status ?? 0);
/// ```
fn main() -> ExitCode {
    let directory: PathBuf = case_directory();
    let outcomes_text: String = std::fs::read_to_string(directory.join("outcomes.json"))
        .expect("the outcomes file is readable");
    let outcomes: Vec<Outcome> =
        serde_json::from_str(outcomes_text.as_str()).expect("the outcomes file is JSON");
    let call: usize = next_call_index(directory.as_path());
    let cwd: PathBuf = std::env::current_dir().expect("the working directory is readable");
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let invocation: Invocation = Invocation {
        call,
        cwd: cwd.clone(),
        args: arguments,
        cargo_target_dir: optional_environment("CARGO_TARGET_DIR"),
        inputs_present: inputs_present_in(cwd.as_path()),
    };
    record_invocation(directory.as_path(), &invocation);
    let index: usize = if outcomes.is_empty() {
        0
    } else {
        call.min(outcomes.len() - 1)
    };
    let outcome: Outcome = match outcomes.into_iter().nth(index) {
        Some(found) => found,
        None => Outcome {
            stdout: None,
            stderr: None,
            status: None,
            signal: None,
            sleep_milliseconds: None,
        },
    };
    if let Some(milliseconds) = outcome.sleep_milliseconds {
        std::thread::sleep(Duration::from_millis(milliseconds));
    }
    if let Some(text) = outcome.stdout.as_deref() {
        let mut stdout = std::io::stdout();
        stdout
            .write_all(text.as_bytes())
            .expect("recorded stdout writes");
        stdout.flush().expect("recorded stdout flushes");
    }
    if let Some(text) = outcome.stderr.as_deref() {
        let mut stderr = std::io::stderr();
        stderr
            .write_all(text.as_bytes())
            .expect("recorded stderr writes");
        stderr.flush().expect("recorded stderr flushes");
    }
    if let Some(name) = outcome.signal.as_deref() {
        return end_by_signal(name);
    }
    let status: i32 = outcome.status.unwrap_or(0);
    let code: u8 = u8::try_from(status).unwrap_or(1);
    return ExitCode::from(code);
}
