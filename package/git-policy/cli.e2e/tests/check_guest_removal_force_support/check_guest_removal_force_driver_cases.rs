//! What:
//!  Replays every captured removal-force driver case through the Rust CLI
//!  dispatch with the inert fake runner and reporter.
//! Why:
//!  The fixture pins validation order,
//!  argument arrays,
//!  log files and modes,
//!  snapshot existence,
//!  push and pull outcomes,
//!  console lines and final errors;
//!  replaying it without Node proves the Rust port preserves them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of fixture.cases) expect(replay(testCase)).toEqual(testCase.expected);
//! ```

/// The machine records a driver called as a library reads.
#[path = "../machine_records_of_a_case/a_library_call_reads_this_cases_machine_records.rs"]
mod machine_records;

/// Import the driver CLI entry under test.
/// What:
///     `RemovalForceCliEnvironment` and `run_removal_force_cli` are the
///     reusable caller boundary.
/// Why:
///     Each captured case enters through the same CLI as the binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await main(process.argv.slice(2));
/// ```
use git_policy_cli_e2e::check_guest_removal_force::{
    DEFAULT_GUEST_NAME,
    RemovalForceCliEnvironment,
    run_removal_force_cli,
};

/// Import the shared recipe-driver path helper.
/// What:
///     `guest_recipe_path` returns the resolved recipe runner path the shared
///     recipe helper passes to `node` (sibling `guest_recipe_argument_words`
///     puts it first).
/// Why:
///     The fixture stores that hard-wired path as `<recipe-driver>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECIPE_DRIVER = resolve(import.meta.dirname, '..', '..', '..', 'zfs', 'request-to-openzfs-kernel-device', 'e2e', 'run-fixture.ts');
/// ```
use git_policy_cli_container_tests::guest_options_recipe_step::guest_recipe_path;

/// Import the fake runner,
/// reporter,
/// transcript and scripted answer type.
/// What:
///     `FakeRunner` records and answers commands,
///     `CapturedReporter` records whole-run lines and `Transcript` holds both
///     streams (sibling production runners are not started).
/// Why:
///     The replay starts no program and still compares every call and output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standIn = createStandIns(case.input.answers);
/// ```
use crate::check_guest_removal_force_support::check_guest_removal_force_fake_runner::{
    CapturedReporter,
    FakeRunner,
    RecordedCall,
    StandInAnswer,
    Transcript,
};

/// Import fixture readers and disposable setup helpers.
/// What:
///     `ensure_directory`,
/// `fresh_case`,
/// `materialize_text`,
/// `normalize_value`,
///     `object_of`,
/// `seed_snapshot_package` and `set_mode` build each
///     disposable replay.
/// Why:
///     Every case writes only under its own temporary folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/guest-removal-force/driver_cases.json', 'utf8'));
/// ```
use crate::check_guest_removal_force_support::check_guest_removal_force_case_folder::fresh_case;
use crate::check_guest_removal_force_support::check_guest_removal_force_fixture_support::{
    ensure_directory,
    materialize_text,
    normalize_value,
    object_of,
    seed_snapshot_package,
    set_mode,
};

/// Import serde's deserializer trait.
/// What:
///     `Deserialize` builds the typed driver cases from the captured document.
/// Why:
///     Inputs are typed records while expected results stay compared as JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text) as DriverDocument;
/// ```
use serde::Deserialize;

/// Import JSON value and ordered map types.
/// What:
///     `Value` is the compared JSON tree and `BTreeMap` owns the per-program
///     answers and environment maps in sorted order.
/// Why:
///     Fixture documents mix typed inputs with raw expected JSON records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expected: unknown = testCase.expected;
/// ```
use serde_json::Value;
use std::collections::BTreeMap;

/// Import shared ownership and mutable access for the transcript.
/// What:
///     `Rc<RefCell<Transcript>>` lets the runner and reporter append to one
///     ordered stream (siblings `Arc` would require thread-safe values).
/// Why:
///     Console lines and recipe output must compare in event order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const transcript = { stdout: '', stderr: '' };
/// ```
use std::cell::RefCell;
use std::rc::Rc;

/// Import filesystem and path types for case files and log records.
/// What:
///     `fs` reads case files and logs,
///     `Path` and `PathBuf` name them (siblings `String` lose path handling).
/// Why:
///     Replay creates files and records every log file under the log folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, readdirSync, statSync } from 'node:fs';
/// ```
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// The captured driver fixture embedded at compile time.
const DRIVER_FIXTURE: &str = include_str!("../../fixtures/guest-removal-force/driver_cases.json");

/// One captured driver input with typed fields.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DriverInput {
    /// The argument words after the driver path.
    argv: Vec<String>,
    /// Environment variables this case sets.
    env: BTreeMap<String, String>,
    /// Seed files keyed by logical path.
    files: BTreeMap<String, String>,
    /// Scripted answers keyed by stand-in program name.
    answers: BTreeMap<String, Vec<StandInAnswer>>,
    /// The logical host log folder to inspect.
    log_dir: String,
    /// Whether a stale file is seeded under the snapshot folder.
    stale_snapshot: bool,
}

/// One captured driver case.
#[derive(Debug, Deserialize)]
struct DriverCase {
    /// The case name used in failure messages.
    name: String,
    /// The typed case input.
    input: DriverInput,
    /// The expected normalized JSON result.
    expected: Value,
}

/// The captured driver document.
#[derive(Debug, Deserialize)]
struct DriverDocument {
    /// Every captured driver case.
    cases: Vec<DriverCase>,
}

/// Seed every case file from the logical path map.
fn seed_case_files(
    input: &DriverInput,
    case_dir: &Path,
    repo_dir: &Path,
) {
    for (relative, text) in &input.files {
        let actual_relative: String = materialize_text(relative, case_dir, repo_dir);
        let target: PathBuf = if Path::new(&actual_relative).is_absolute() {
            PathBuf::from(actual_relative)
        } else {
            case_dir.join(actual_relative)
        };
        if let Some(parent) = target.parent() {
            ensure_directory(parent);
        }
        fs::write(target.as_path(), text).expect("seed file is written");
    }
}

/// Seed a stale snapshot file and its `0755` folders when the case asks.
fn seed_stale_snapshot(
    input: &DriverInput,
    case_dir: &Path,
) {
    if !input.stale_snapshot {
        return;
    }
    let logs_dir: PathBuf = case_dir.join("logs");
    let snapshot_dir: PathBuf = logs_dir.join("snapshot");
    ensure_directory(snapshot_dir.as_path());
    set_mode(logs_dir.as_path(), 0o755);
    set_mode(snapshot_dir.as_path(), 0o755);
    fs::write(snapshot_dir.join("stale.txt"), "stale\n").expect("stale snapshot file is written");
}

/// Build the captured environment record from materialized values.
fn environment_of(
    input: &DriverInput,
    case_dir: &Path,
    repo_dir: &Path,
) -> RemovalForceCliEnvironment {
    let mut materialized_env: BTreeMap<String, String> = BTreeMap::new();
    for (key, value) in &input.env {
        materialized_env.insert(key.clone(), materialize_text(value, case_dir, repo_dir));
    }
    machine_records::a_library_call_reads_this_cases_machine_records(
        case_dir.join("home").as_path(),
        materialized_env
            .get("MVM_PROVIDER_RECORDS_DIR")
            .map(String::as_str),
    );
    return RemovalForceCliEnvironment {
        mvm_backend: materialized_env.get("MVM_BACKEND").cloned(),
        home: case_dir.join("home").to_string_lossy().into_owned(),
        provider_records_override: materialized_env.get("MVM_PROVIDER_RECORDS_DIR").cloned(),
    };
}

/// Convert recorded calls into the captured JSON array.
fn calls_value(calls: &[RecordedCall]) -> Value {
    let mut values: Vec<Value> = Vec::new();
    for call in calls {
        let mut args: Vec<Value> = Vec::new();
        for argument in &call.args {
            args.push(Value::String(argument.clone()));
        }
        values.push(object_of(vec![
            ("program", Value::String(call.program.clone())),
            ("args", Value::Array(args)),
        ]));
    }
    return Value::Array(values);
}

/// Build the sorted log-entry records below one log folder,
/// excluding the copied snapshot subtree.
fn log_entries_value(log_dir: &Path) -> Value {
    let mut pending: Vec<(PathBuf, String)> = vec![(log_dir.to_path_buf(), String::new())];
    let mut files: Vec<(String, u32, String)> = Vec::new();
    while let Some((directory, relative)) = pending.pop() {
        let mut names: Vec<std::ffi::OsString> = Vec::new();
        let read_entries = match fs::read_dir(directory.as_path()) {
            Ok(entries) => entries,
            Err(_missing) => continue,
        };
        for item in read_entries {
            let entry = item.expect("log directory entry is readable");
            names.push(entry.file_name());
        }
        names.sort();
        for name in names.into_iter().rev() {
            let name_text: String = name.to_string_lossy().into_owned();
            let child_relative: String = if relative.is_empty() {
                name_text.clone()
            } else {
                format!("{relative}/{name_text}")
            };
            if child_relative == "snapshot" || child_relative.starts_with("snapshot/") {
                continue;
            }
            let child_path: PathBuf = directory.join(&name);
            let metadata =
                fs::symlink_metadata(child_path.as_path()).expect("log entry metadata is readable");
            if metadata.is_dir() {
                pending.push((child_path, child_relative));
                continue;
            }
            let text: String = fs::read_to_string(child_path.as_path()).expect("log file is UTF-8");
            let mode: u32 = metadata.permissions().mode() & 0o777;
            files.push((child_relative, mode, text));
        }
    }
    files.sort_by(|left, right| return left.0.cmp(&right.0));
    let mut records: Vec<Value> = Vec::new();
    for (path, mode, text) in files {
        records.push(object_of(vec![
            ("path", Value::String(path)),
            ("mode", Value::from(mode)),
            ("text", Value::String(text)),
        ]));
    }
    return Value::Array(records);
}

/// Replay one captured driver case and return its normalized result.
fn replay_case(case: &DriverCase) -> Value {
    let scratch: tempfile::TempDir = fresh_case();
    let case_dir: &Path = scratch.path();
    let repo_dir: PathBuf = case_dir.join("repo");
    let package_root: PathBuf = repo_dir.join("package");
    ensure_directory(package_root.as_path());
    seed_snapshot_package(package_root.as_path());
    seed_case_files(&case.input, case_dir, repo_dir.as_path());
    seed_stale_snapshot(&case.input, case_dir);
    let environment: RemovalForceCliEnvironment =
        environment_of(&case.input, case_dir, repo_dir.as_path());
    let mut argv: Vec<String> = Vec::new();
    for argument in &case.input.argv {
        argv.push(materialize_text(argument, case_dir, repo_dir.as_path()));
    }
    let default_log_dir: String = repo_dir
        .join("package/git-policy/cli/target/removal-force-guest-logs")
        .to_string_lossy()
        .into_owned();
    let transcript: Rc<RefCell<Transcript>> = Rc::new(RefCell::new(Transcript::default()));
    let mut runner: FakeRunner =
        FakeRunner::new(case.input.answers.clone(), Rc::clone(&transcript));
    let mut reporter: CapturedReporter = CapturedReporter {
        transcript: Rc::clone(&transcript),
    };
    let outcome = run_removal_force_cli(
        argv.as_slice(),
        &environment,
        DEFAULT_GUEST_NAME,
        default_log_dir.as_str(),
        package_root.as_path(),
        &mut runner,
        &mut reporter,
    );
    let exit_code: i64 = match outcome {
        Ok(()) => 0,
        Err(refusal) => {
            transcript.borrow_mut().append_stderr(&format!(
                "{}: {}\n",
                refusal.name(),
                refusal.message()
            ));
            1
        }
    };
    let log_dir_text: String = materialize_text(&case.input.log_dir, case_dir, repo_dir.as_path());
    let log_path: &Path = Path::new(log_dir_text.as_str());
    let log_metadata = fs::symlink_metadata(log_path).ok();
    let log_dir_exists: bool = log_metadata.is_some();
    let log_dir_mode: Value = match log_metadata {
        Some(metadata) if metadata.is_dir() => Value::from(metadata.permissions().mode() & 0o777),
        _ => Value::Null,
    };
    let snapshot_exists: bool = log_path.join("snapshot").exists();
    let snapshot_stale_exists: bool = log_path.join("snapshot/stale.txt").exists();
    let result: Value = object_of(vec![
        ("exitCode", Value::from(exit_code)),
        ("stdout", Value::String(transcript.borrow().stdout.clone())),
        ("stderr", Value::String(transcript.borrow().stderr.clone())),
        ("calls", calls_value(runner.calls.as_slice())),
        ("logDir", Value::String(log_dir_text.clone())),
        ("logDirExists", Value::Bool(log_dir_exists)),
        ("logDirMode", log_dir_mode),
        ("snapshotExists", Value::Bool(snapshot_exists)),
        ("snapshotStaleExists", Value::Bool(snapshot_stale_exists)),
        ("logEntries", log_entries_value(log_path)),
    ]);
    let recipe_path = guest_recipe_path();
    return normalize_value(&result, case_dir, repo_dir.as_path(), recipe_path.as_path());
}

/// Replay every captured driver case.
pub fn run_driver_cases() {
    let document: DriverDocument =
        serde_json::from_str(DRIVER_FIXTURE).expect("driver fixture parses");
    assert!(!document.cases.is_empty(), "driver fixture has cases");
    for case in &document.cases {
        let actual: Value = replay_case(case);
        assert_eq!(actual, case.expected, "driver case {}", case.name);
    }
}
