//! What:
//!  Shared parsing and assertion helpers for the worker state fixture.
//! Why:
//!  The state replay test reads captured plans,
//!  setup steps,
//!  files and rejections through these helpers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fixture readers for worker_state_cases.json
//! ```

use crate::concurrent_report_ledger_model::AttemptRecord;
use crate::concurrent_worker_recording_process::{
    FakeStart,
    RecordingProcess,
};
use crate::concurrent_worker_test_support::ExpectedInvocation;
use crate::scenario_worker_plans_workers::{
    ScenarioWorkerPlansError,
    WorkerPlan,
};
use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;

/// Read the committed state fixture as JSON.
pub(crate) fn fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/scenario-worker-plans/worker_state_cases.json"
    ))
    .expect("the worker state fixture is JSON");
}

/// Parse plans from one captured case.
pub(crate) fn plans_from_case(case: &Value) -> Vec<WorkerPlan> {
    let rows = case["plans"].as_array().expect("state case plans are a list");
    let mut plans: Vec<WorkerPlan> = Vec::with_capacity(rows.len());
    for row in rows {
        let label: String = row["label"].as_str().expect("a plan names its label").to_owned();
        let paths: Vec<String> = serde_json::from_value(row["paths"].clone())
            .expect("plan paths are strings");
        plans.push(WorkerPlan { label, paths });
    }
    return plans;
}

/// Parse a case seed as an unsigned 32-bit seed.
pub(crate) fn seed_from_case(case: &Value) -> u32 {
    let seed: u64 = case["seed"].as_u64().expect("a state case has an unsigned seed");
    return u32::try_from(seed).expect("the state case seed fits u32");
}

/// Parse jitter milliseconds from one captured case.
pub(crate) fn jitter_from_case(case: &Value) -> f64 {
    return case["maxJitterMs"].as_f64().expect("a state case names maxJitterMs");
}

/// Materialize captured setup writes and directories under the worktree.
pub(crate) fn apply_setup(
    root: &Path,
    setup: &Value,
) {
    let worktree: PathBuf = root.join("repo");
    fs::create_dir_all(&worktree).expect("the fixture worktree is made");
    let steps = setup.as_array().expect("state case setup is a list");
    for step in steps {
        let relative: &str = step["path"].as_str().expect("a setup step names its path");
        let absolute = worktree.join(relative);
        let kind: &str = step["kind"].as_str().expect("a setup step names its kind");
        if kind == "mkdir" {
            fs::create_dir_all(&absolute).expect("the setup directory is made");
        } else if kind == "write" {
            if let Some(parent) = absolute.parent() {
                fs::create_dir_all(parent).expect("the setup parent directory is made");
            }
            let bytes: Vec<u8> = serde_json::from_value(step["bytes"].clone())
                .expect("setup bytes are a byte array");
            fs::write(&absolute, bytes).expect("the setup file is written");
        } else {
            panic!("unknown setup step kind {kind}");
        }
    }
}

/// Check every inspected worktree file against the captured state.
pub(crate) fn check_files(
    root: &Path,
    files: &Value,
    name: &str,
) {
    let worktree: PathBuf = root.join("repo");
    let rows = files.as_array().expect("state case files are a list");
    for row in rows {
        let relative: &str = row["path"].as_str().expect("an inspected file names its path");
        let state: &str = row["state"].as_str().expect("an inspected file names its state");
        let absolute = worktree.join(relative);
        if state == "present" {
            let bytes: Vec<u8> = fs::read(&absolute)
                .unwrap_or_else(|error| panic!("{name} reads {relative}: {error}"));
            let expected: Vec<u8> = serde_json::from_value(row["bytes"].clone())
                .expect("expected file bytes are a byte array");
            assert_eq!(bytes, expected, "{name} file bytes for {relative}");
        } else if state == "directory" {
            assert!(absolute.is_dir(), "{name} path {relative} is a directory");
        } else if state == "absent" {
            assert!(!absolute.exists(), "{name} path {relative} is absent");
        } else {
            panic!("unknown inspected file state {state} for {relative}");
        }
    }
}

/// Parse an optional captured attempt list.
pub(crate) fn optional_attempts(
    case: &Value,
    field: &str,
) -> Option<Vec<AttemptRecord>> {
    let row: &Value = case.get(field)?;
    if row.is_null() {
        return None;
    }
    let mut records: Vec<AttemptRecord> = Vec::new();
    for item in row.as_array().expect("captured attempts are a list") {
        records.push(
            serde_json::from_value(item.clone()).expect("the captured attempt record parses"),
        );
    }
    return Some(records);
}

/// Parse an optional captured token list.
pub(crate) fn optional_tokens(case: &Value) -> Option<Vec<String>> {
    let row: &Value = case.get("tokens")?;
    if row.is_null() {
        return None;
    }
    return Some(serde_json::from_value(row.clone()).expect("captured tokens are strings"));
}

/// Parse captured invocations from the fixture.
pub(crate) fn expected_invocations(case: &Value) -> Vec<ExpectedInvocation> {
    return serde_json::from_value(case["invocations"].clone())
        .expect("captured invocations parse");
}

/// Build the recording process stand-in for one captured case.
pub(crate) fn process_for_case(case: &Value) -> RecordingProcess {
    let head_output: String = match optional_attempts(case, "attempts") {
        Some(records) if !records.is_empty() => format!("{}\n", records[0].head_before),
        _ => String::from("unused-head-output\n"),
    };
    let rejection_name: Option<&str> = case["rejection"]["name"].as_str();
    let start_behavior: FakeStart = if rejection_name == Some("FixtureCommandError") {
        FakeStart::Error {
            message: String::from("could not start git"),
        }
    } else {
        FakeStart::Exit {
            exit_code: 0,
            stdout: String::new(),
            stderr: String::new(),
        }
    };
    return RecordingProcess {
        head_output,
        real_git_responses: Vec::new(),
        start_behavior,
        invocations: Mutex::new(Vec::new()),
        kill_calls: Arc::new(AtomicUsize::new(0)),
    };
}

/// Assert one captured rejection against the Rust error value.
pub(crate) fn assert_rejection(
    actual: &Option<ScenarioWorkerPlansError>,
    expected: &Value,
    name: &str,
) {
    if expected.is_null() {
        assert!(actual.is_none(), "{name} expects no rejection but got {actual:?}");
        return;
    }
    let error: &ScenarioWorkerPlansError = actual
        .as_ref()
        .unwrap_or_else(|| panic!("{name} expected a rejection"));
    let expected_name: &str = expected["name"].as_str().expect("rejection names its class");
    let expected_message: &str = expected["message"].as_str().expect("rejection names its message");
    match error {
        ScenarioWorkerPlansError::SeededRandom(seeded_error) => {
            assert_eq!(expected_name, "SeededRandomError", "{name} rejection class");
            assert_eq!(seeded_error.message(), expected_message, "{name} rejection message");
        }
        ScenarioWorkerPlansError::Rejected(message) => {
            if expected_name == "FixtureCommandError" {
                assert_eq!(message.as_str(), expected_message, "{name} start refusal message");
            } else {
                let errno: i64 = expected["errno"]
                    .as_i64()
                    .expect("a filesystem rejection carries errno")
                    .abs();
                let wanted: String = format!("os error {errno}");
                assert!(
                    message.contains(wanted.as_str()),
                    "{name} error {message:?} carries {wanted}"
                );
            }
        }
    }
}

/// Normalize actual invocations and sort concurrent cases like the capture.
pub(crate) fn normalized_invocations(
    process: &RecordingProcess,
    root: &Path,
    kind: &str,
) -> Vec<ExpectedInvocation> {
    let recorded: Vec<ExpectedInvocation> = process.normalized_invocations(root);
    let mut invocations: Vec<ExpectedInvocation> = Vec::new();
    for invocation in recorded {
        if invocation.command.as_str() == "git" {
            invocations.push(invocation);
        }
    }
    if kind != "runSequentialWorkers" {
        invocations.sort_by(|left, right| {
            return left.args.join("\u{0}").cmp(&right.args.join("\u{0}"));
        });
    }
    return invocations;
}
