//! What:
//!  A disposable Cargo stand-in for the sidecar command fixture tests.
//!  It replays one recorded exit status,
//!  signal and output per working directory,
//!  and records the working directory and exact argument array it was given.
//! Why:
//!  The sidecar check fixture cases must prove exact arguments,
//!  working directories and output without running real Cargo,
//!  reading a registry or downloading anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a stand-in cargo program that records { cwd, args } and prints a recorded outcome
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the process identity and signal call to end this disposable stand-in.
/// What:
///     `getpid` returns this process number and `kill_process` sends a signal to it;
///     `Signal` names the signal to send.
/// Why:
///     A recorded signal outcome must make the parent observe a signal-ended child.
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
/// Import the JSON serialization traits for the plan and invocation records.
/// What:
///     `Serialize` writes an invocation record and `Deserialize` reads the recorded plan.
/// Why:
///     The fixture tests write the plan as JSON and compare the recorded invocation JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(planPath, 'utf8'));
/// JSON.stringify({ cwd, args });
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// Import the plan map keyed by working-directory base name.
/// What:
///     `HashMap` is a hash table mapping a directory name to its planned outcome;
///     its sibling `BTreeMap` keeps keys ordered.
/// Why:
///     The plan is looked up by the base name of the directory Cargo ran in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plan: Record<string, Outcome> = JSON.parse(...);
/// ```
use std::collections::HashMap;
/// Import the filesystem and write types for the plan and record files.
/// What:
///     `File`,
/// `OpenOptions`,
/// `Write` and `create_dir_all` read the plan and write one record;
///     `std::fs::read_to_string` is the sibling read helper.
/// Why:
///     The stand-in reads its plan and creates one record per invocation without a Node or shell program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs::{
    OpenOptions,
    create_dir_all,
};
/// Import the stream writing trait.
///
/// What:
///     `Write` is the trait whose `write_all` puts bytes on a stream and whose `flush` empties its buffer;
///     its sibling `std::fmt::Write` writes only into text buffers.
/// Why:
///     the stand-in appends the record line to the record file,
///     writes the plan's stdout and stderr bytes,
///     and flushes both process streams before it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(outcome.stdout);
/// ```
use std::io::Write;
/// Import path types for the program path claim and the run directory.
/// What:
///     `PathBuf` is an owned filesystem path;
/// its siblings are `&Path` and `String`.
/// Why:
///     The plan and record locations and the recorded working directory are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basename, dirname, join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the process exit code type.
/// What:
///     `ExitCode` is Rust's process exit status;
///     its sibling `std::process::exit` skips flushing.
/// Why:
///     Returning it flushes the recorded output before the stand-in ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(outcome.status ?? 0);
/// ```
use std::process::ExitCode;

/// What:
///  One recorded Cargo outcome for a directory.
/// Why:
///  Each plan entry supplies the status,
///  signal and output the stand-in replays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Outcome = { status: number | null; signal?: string; stdout: string; stderr: string };
/// ```
#[derive(Debug, Deserialize)]
struct PlannedOutcome {
    /// What:
    ///  The exit status to report,
    ///  absent when a signal ends the stand-in.
    /// Why:
    ///  Captured cases cover nonzero exits and signal endings.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// status: number | null;
    /// ```
    #[serde(default)]
    status: Option<i32>,
    /// What:
    ///  The Node-style signal name to end this stand-in with.
    /// Why:
    ///  The parent observes a signal-ended child for a recorded signal refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// signal?: 'SIGTERM';
    /// ```
    #[serde(default)]
    signal: Option<String>,
    /// What:
    ///  Text to write on standard output.
    /// Why:
    ///  Captured Cargo output must reach the parent's capture unchanged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stdout: string;
    /// ```
    #[serde(default)]
    stdout: String,
    /// What:
    ///  Text to write on standard error.
    /// Why:
    ///  The compile refusal line is selected from this recorded text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stderr: string;
    /// ```
    #[serde(default)]
    stderr: String,
}

/// What:
///  One recorded invocation:
///  the directory and exact argument array Cargo was given.
/// Why:
///  The fixture tests compare these records with the captured arguments and working directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Invocation = { cwd: string; args: string[] };
/// ```
#[derive(Debug, Serialize)]
struct Invocation {
    /// What:
    ///  The working directory of the Cargo call.
    /// Why:
    ///  Each Sidecar Cargo query runs from its own crate directory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cwd: process.cwd();
    /// ```
    cwd: PathBuf,
    /// What:
    ///  The argument array after the program name.
    /// Why:
    ///  The captured fixture fixes every Cargo argument and its order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// args: process.argv.slice(2);
    /// ```
    args: Vec<String>,
}

/// What:
///  Locate the plan file and record directory from environment or from the invoked path.
/// Why:
///  The check command starts `cargo` through `PATH` and passes the locations in environment;
///  a direct test seam starts the stand-in by absolute path beside its plan file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const planPath = process.env.SIDECAR_COMMAND_STANDIN_PLAN ?? join(dirname(process.argv[1]), 'plan.json');
/// ```
fn standin_locations(program_path: &Path) -> Result<(PathBuf, PathBuf), String> {
    let plan_from_environment: Option<String> = std::env::var("SIDECAR_COMMAND_STANDIN_PLAN").ok();
    let record_from_environment: Option<String> =
        std::env::var("SIDECAR_COMMAND_STANDIN_RECORD").ok();
    if let (Some(plan_text), Some(record_text)) = (plan_from_environment, record_from_environment) {
        return Ok((PathBuf::from(plan_text), PathBuf::from(record_text)));
    }
    let Some(parent) = program_path.parent() else {
        return Err("the stand-in program path has no parent directory".to_string());
    };
    if parent.as_os_str().is_empty() {
        return Err("the stand-in program path is a bare name with no plan directory".to_string());
    }
    return Ok((parent.join("plan.json"), parent.join("record")));
}

/// What:
///  Map a recorded Node-style signal name to the platform signal.
/// Why:
///  A recorded signal case must end the stand-in with the same signal the TypeScript test observes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (name) { case 'SIGTERM': return signals.SIGTERM; ... }
/// ```
fn signal_from_name(name: &str) -> Option<Signal> {
    match name {
        "SIGTERM" => {
            return Some(Signal::TERM);
        }
        "SIGKILL" => {
            return Some(Signal::KILL);
        }
        "SIGINT" => {
            return Some(Signal::INT);
        }
        _ => {
            return None;
        }
    }
}

/// What:
///  Replay one planned outcome and return the process exit code.
/// Why:
///  The stand-in writes its recorded output before ending with the recorded status or signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(outcome.stdout);
/// process.stderr.write(outcome.stderr);
/// if (outcome.signal) process.kill(process.pid, outcome.signal);
/// else process.exit(outcome.status ?? 0);
/// ```
fn main() -> ExitCode {
    let mut words = std::env::args_os();
    let program_path: PathBuf = match words.next() {
        Some(path) => PathBuf::from(path),
        None => {
            eprintln!("sidecar stand-in cargo: no program path");
            return ExitCode::from(2);
        }
    };
    let arguments: Vec<String> = words
        .map(|word| -> String {
            return word.to_string_lossy().into_owned();
        })
        .collect();
    let (plan_path, record_directory) = match standin_locations(program_path.as_path()) {
        Ok((plan, record)) => (plan, record),
        Err(message) => {
            eprintln!("sidecar stand-in cargo: {message}");
            return ExitCode::from(2);
        }
    };
    let cwd: PathBuf = match std::env::current_dir() {
        Ok(directory) => directory,
        Err(error) => {
            eprintln!("sidecar stand-in cargo: could not read working directory: {error}");
            return ExitCode::from(2);
        }
    };
    let directory_name: String = match cwd.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => {
            eprintln!("sidecar stand-in cargo: working directory has no base name");
            return ExitCode::from(2);
        }
    };
    let plan_text: String = match std::fs::read_to_string(plan_path.as_path()) {
        Ok(text) => text,
        Err(error) => {
            eprintln!("sidecar stand-in cargo: could not read plan: {error}");
            return ExitCode::from(2);
        }
    };
    let plan: HashMap<String, PlannedOutcome> = match serde_json::from_str(plan_text.as_str()) {
        Ok(parsed) => parsed,
        Err(error) => {
            eprintln!("sidecar stand-in cargo: could not parse plan: {error}");
            return ExitCode::from(2);
        }
    };
    if let Err(error) = create_dir_all(record_directory.as_path()) {
        eprintln!("sidecar stand-in cargo: could not create record directory: {error}");
        return ExitCode::from(2);
    }
    let record_path: PathBuf = record_directory.join(format!("{directory_name}.json"));
    let invocation: Invocation = Invocation {
        cwd,
        args: arguments,
    };
    let record_bytes: Vec<u8> = match serde_json::to_vec(&invocation) {
        Ok(bytes) => bytes,
        Err(error) => {
            eprintln!("sidecar stand-in cargo: could not encode invocation: {error}");
            return ExitCode::from(2);
        }
    };
    let record_file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(record_path.as_path());
    let mut opened_record_file = match record_file {
        Ok(file) => file,
        Err(error) => {
            eprintln!("sidecar stand-in cargo: could not create invocation record: {error}");
            return ExitCode::from(2);
        }
    };
    if let Err(error) = opened_record_file.write_all(record_bytes.as_slice()) {
        eprintln!("sidecar stand-in cargo: could not write invocation record: {error}");
        return ExitCode::from(2);
    }
    let Some(outcome) = plan.get(directory_name.as_str()) else {
        eprintln!("sidecar stand-in cargo: no outcome for {directory_name}");
        return ExitCode::from(2);
    };
    if let Err(error) = std::io::stdout().write_all(outcome.stdout.as_bytes()) {
        eprintln!("sidecar stand-in cargo: could not write stdout: {error}");
        return ExitCode::from(2);
    }
    if let Err(error) = std::io::stdout().flush() {
        eprintln!("sidecar stand-in cargo: could not flush stdout: {error}");
        return ExitCode::from(2);
    }
    if let Err(error) = std::io::stderr().write_all(outcome.stderr.as_bytes()) {
        eprintln!("sidecar stand-in cargo: could not write stderr: {error}");
        return ExitCode::from(2);
    }
    if let Err(error) = std::io::stderr().flush() {
        eprintln!("sidecar stand-in cargo: could not flush stderr: {error}");
        return ExitCode::from(2);
    }
    if let Some(signal_name) = outcome.signal.as_deref() {
        let Some(signal) = signal_from_name(signal_name) else {
            eprintln!("sidecar stand-in cargo: unsupported signal {signal_name}");
            return ExitCode::from(2);
        };
        if let Err(error) = kill_process(getpid(), signal) {
            eprintln!("sidecar stand-in cargo: could not send signal: {error}");
            return ExitCode::from(2);
        }
        return ExitCode::FAILURE;
    }
    let exit_status: i32 = outcome.status.unwrap_or(0);
    return match u8::try_from(exit_status) {
        Ok(code) => ExitCode::from(code),
        Err(_) => ExitCode::from(1),
    };
}
