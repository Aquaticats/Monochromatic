//! What:
//!  Replays the captured lost-events and deadline peak recording scenarios against the Rust port.
//! Why:
//!  A recording loop must keep the last whole sample and report the still-running roles at a deadline.

/// Import the shared fixture helpers.
use super::gate_measurements_case_support::{
    container_id,
    json_object,
    scope_path_of,
    target_scratch,
    write_fixture_run,
    write_running_scope,
    write_scope_file,
};
/// Import the shared recording helpers and constants.
use super::gate_measurements_record_support::{
    FIXTURE_INTERVAL_MILLISECONDS,
    outcome_json,
    parsed_lines,
};
/// Import the both-roles replay.
use super::gate_measurements_record_both_roles_replay::replay_both_roles;
/// Import the recording function and its outcome type.
use git_policy_cli_container_tests::gate_measurements_peaks_recording::record_gate_container_peaks_with;
/// Import the peak types.
use git_policy_cli_container_tests::gate_measurements_peaks_types::{
    GatePeakOutcome,
    GatePeakRecording,
};
/// Import the process record type.
use git_policy_cli_container_tests::gate_measurements_processes::ContainerProcess;
/// Import the container role type.
use git_policy_cli_container_tests::gate_measurements_types::GateContainerRole;
/// Import serde's JSON value type.
use serde_json::Value;
/// Import filesystem calls for the fixture tree.
use std::fs;
/// Import input/output error type for the injected reader.
use std::io;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};

/// Run one lost-events scenario with a scripted clock and pause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordGateContainerPeaks({ logPath, outPath, root, roles: ['suite'], ... })
/// ```
fn replay_lost_events(
    case_dir: &Path,
    remove_scope: bool,
) -> Value {
    let tree: PathBuf = case_dir.join("tree");
    fs::create_dir_all(&tree).expect("fixture tree is made");
    let log_path: PathBuf = write_fixture_run(tree.as_path());
    let root: PathBuf = tree.join("cgroup");
    let suite_scope: PathBuf =
        scope_path_of(root.as_path(), container_id().as_str());
    write_running_scope(suite_scope.as_path(), 1_589_641_216);
    write_scope_file(
        suite_scope.as_path(),
        "memory.events",
        "max 1\noom 1\noom_kill 1\n",
    );
    let out_path: PathBuf = tree.join("peaks.jsonl");
    let deadline_polls: u64 = if remove_scope { 200 } else { 100 };
    let recording: GatePeakRecording = GatePeakRecording {
        log_path,
        out_path: out_path.clone(),
        root: Some(root),
        user_id: Some(1_000),
        interval_milliseconds: Some(FIXTURE_INTERVAL_MILLISECONDS),
        process_interval_milliseconds: Some(9_007_199_254_740_991),
        deadline_milliseconds: FIXTURE_INTERVAL_MILLISECONDS * deadline_polls,
        roles: Some(vec![GateContainerRole::Suite]),
    };
    let mut clock_value: u64 = 1_000_000;
    let mut now_ms = || -> u64 {
        let current: u64 = clock_value;
        clock_value += 1_000;
        return current;
    };
    let mut read_processes = |_path: &Path, _count: usize| -> io::Result<Vec<ContainerProcess>> {
        return Ok(Vec::new());
    };
    let mut poll_index: u64 = 0;
    let gone_scope: PathBuf = tree.join("suite-scope-gone");
    let mut pause = |_milliseconds: u64| {
        if poll_index == 0 {
            fs::remove_file(suite_scope.join("memory.events")).expect("events file is removed");
        } else if poll_index == 1 && remove_scope {
            fs::rename(suite_scope.as_path(), gone_scope.as_path()).expect("suite scope goes");
        }
        poll_index += 1;
    };
    let outcome: GatePeakOutcome = record_gate_container_peaks_with(
        &recording,
        &mut now_ms,
        &mut read_processes,
        &mut pause,
    )
    .expect("lost events record");
    let lines: Vec<Value> = parsed_lines(out_path.as_path());
    let every_killed_once: bool = lines.iter().all(|line| {
        return line["events"]["oom_kill"].as_u64() == Some(1);
    });
    let mut end_roles: Vec<Value> = Vec::new();
    for line in &lines {
        if line["end"].as_bool() == Some(true) {
            end_roles.push(line["role"].clone());
        }
    }
    let last_end: Value = match lines.last() {
        Some(line) => line["end"].clone(),
        None => Value::Null,
    };
    return json_object(vec![
        ("outcome", outcome_json(&outcome)),
        ("samplesPositive", Value::Bool(!lines.is_empty())),
        ("everyLineKilledOnce", Value::Bool(every_killed_once)),
        ("endLines", Value::Array(end_roles)),
        ("lastEnd", last_end),
    ]);
}

/// Run the deadline scenario with no container scopes appearing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordGateContainerPeaks({ ..., deadlineMilliseconds: fixtureInterval * 5 })
/// ```
fn replay_deadline(case_dir: &Path) -> Value {
    let tree: PathBuf = case_dir.join("tree");
    fs::create_dir_all(&tree).expect("fixture tree is made");
    let log_path: PathBuf = write_fixture_run(tree.as_path());
    let recording: GatePeakRecording = GatePeakRecording {
        log_path,
        out_path: tree.join("peaks.jsonl"),
        root: Some(tree.join("cgroup")),
        user_id: Some(1_000),
        interval_milliseconds: Some(FIXTURE_INTERVAL_MILLISECONDS),
        process_interval_milliseconds: Some(FIXTURE_INTERVAL_MILLISECONDS),
        deadline_milliseconds: FIXTURE_INTERVAL_MILLISECONDS * 5,
        roles: None,
    };
    let mut clock_value: u64 = 1_000_000;
    let mut now_ms = || -> u64 {
        let current: u64 = clock_value;
        clock_value += 1_000;
        return current;
    };
    let mut read_processes = |_path: &Path, _count: usize| -> io::Result<Vec<ContainerProcess>> {
        return Ok(Vec::new());
    };
    let mut pause = |_milliseconds: u64| {
        return;
    };
    let outcome: GatePeakOutcome = record_gate_container_peaks_with(
        &recording,
        &mut now_ms,
        &mut read_processes,
        &mut pause,
    )
    .expect("deadline record");
    return outcome_json(&outcome);
}

/// Replay one recording scenario case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (scenario) { ... }
/// ```
fn replay_record_scenario(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let tree = target_scratch("record-");
    let scenario: &str = input["scenario"].as_str().expect("scenario is a string");
    let actual: Value = match scenario {
        "both-roles-clippy-scope-goes" => replay_both_roles(tree.path()),
        "lost-events-and-scope-gone" => replay_lost_events(tree.path(), true),
        "lost-events-scope-still-there" => replay_lost_events(tree.path(), false),
        _ => replay_deadline(tree.path()),
    };
    assert_eq!(actual, *expected, "{id}");
}

/// Replay one recording operation,
/// answering whether this module handled it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// operation === 'recordPeaksScenario'
/// ```
pub fn replay(
    operation: &str,
    input: &Value,
    expected: &Value,
    id: &str,
) -> bool {
    match operation {
        "recordPeaksScenario" => replay_record_scenario(input, expected, id),
        _ => return false,
    }
    return true;
}
