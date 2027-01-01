//! What:
//!  Replays the captured both-roles recording scenario against the Rust port.
//! Why:
//!  Both containers must be sampled beside their named processes,
//!  and the role whose scope goes must be marked with an end line.

/// Import the shared fixture helpers.
use super::gate_measurements_case_support::{
    clippy_id,
    container_id,
    json_object,
    normalize_case_dir,
    scope_path_of,
    write_fixture_run,
    write_running_scope,
};
/// Import the shared recording helpers and constants.
use super::gate_measurements_record_support::{
    FIXTURE_INTERVAL_MILLISECONDS,
    INJECTED_PID,
    INJECTED_RSS,
    parsed_lines,
    role_list,
};
/// Import the recording function and its outcome type.
use git_policy_cli_container_tests::gate_measurements_peaks_recording::record_gate_container_peaks_with;
/// Import the peak types.
use git_policy_cli_container_tests::gate_measurements_peaks_types::{
    GatePeakOutcome,
    GatePeakRecording,
};
/// Import the process record type.
use git_policy_cli_container_tests::gate_measurements_processes::ContainerProcess;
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

/// Run the both-roles scenario with a scripted clock and pause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordGateContainerPeaks({ logPath, outPath, root, userId, intervalMilliseconds, ... })
/// ```
pub fn replay_both_roles(case_dir: &Path) -> Value {
    let tree: PathBuf = case_dir.join("tree");
    fs::create_dir_all(&tree).expect("fixture tree is made");
    let log_path: PathBuf = write_fixture_run(tree.as_path());
    let root: PathBuf = tree.join("cgroup");
    let suite_scope: PathBuf = scope_path_of(root.as_path(), container_id().as_str());
    let clippy_scope: PathBuf = scope_path_of(root.as_path(), clippy_id().as_str());
    write_running_scope(suite_scope.as_path(), 1_589_641_216);
    write_running_scope(clippy_scope.as_path(), 5_535_055_872);
    let out_path: PathBuf = tree.join("peaks.jsonl");
    let recording: GatePeakRecording = GatePeakRecording {
        log_path,
        out_path: out_path.clone(),
        root: Some(root),
        user_id: Some(1_000),
        interval_milliseconds: Some(FIXTURE_INTERVAL_MILLISECONDS),
        process_interval_milliseconds: Some(FIXTURE_INTERVAL_MILLISECONDS),
        deadline_milliseconds: FIXTURE_INTERVAL_MILLISECONDS * 200,
        roles: None,
    };
    let mut clock_value: u64 = 1_000_000;
    let mut now_ms = || -> u64 {
        let current: u64 = clock_value;
        clock_value += 1_000;
        return current;
    };
    let mut read_processes = |_path: &Path, _count: usize| -> io::Result<Vec<ContainerProcess>> {
        return Ok(vec![ContainerProcess {
            pid: INJECTED_PID,
            rss_bytes: INJECTED_RSS,
            label: String::from("node -e"),
        }]);
    };
    let mut poll_index: u64 = 0;
    let gone_scope: PathBuf = tree.join("clippy-scope-gone");
    let mut pause = |_milliseconds: u64| {
        if poll_index == 0 {
            fs::rename(clippy_scope.as_path(), gone_scope.as_path()).expect("clippy scope goes");
        }
        poll_index += 1;
    };
    let outcome: GatePeakOutcome =
        record_gate_container_peaks_with(&recording, &mut now_ms, &mut read_processes, &mut pause)
            .expect("both roles record");
    let lines: Vec<Value> = parsed_lines(out_path.as_path());
    let suite_lines: Vec<&Value> = lines
        .iter()
        .filter(|line| return line["role"].as_str() == Some("suite"))
        .collect();
    let clippy_lines: Vec<&Value> = lines
        .iter()
        .filter(|line| return line["role"].as_str() == Some("clippy"))
        .collect();
    let first_suite: &Value = suite_lines[0];
    let mut normalized_processes: Vec<Value> = Vec::new();
    if let Some(processes) = first_suite["processes"].as_array() {
        for process in processes {
            let rss: u64 = process["rssBytes"]
                .as_u64()
                .expect("process rss is a number");
            assert!(rss > 0, "injected resident set is positive");
            let pid_value: Value = match process["pid"].as_u64() {
                Some(pid) if pid == INJECTED_PID => Value::String(String::from("{{HELD_PID}}")),
                _ => process["pid"].clone(),
            };
            normalized_processes.push(json_object(vec![
                ("pid", pid_value),
                ("rssBytes", Value::String(String::from("<POSITIVE_RSS>"))),
                ("label", process["label"].clone()),
            ]));
        }
    }
    let any_with_processes: bool = suite_lines.iter().any(|line| {
        return line["processes"]
            .as_array()
            .map(|processes| return !processes.is_empty())
            .unwrap_or(false);
    });
    let end_line_count: usize = lines
        .iter()
        .filter(|line| return line["end"].as_bool() == Some(true))
        .count();
    let samples_word: &str = if outcome.samples > 1 {
        "greater-than-one"
    } else {
        "not-greater-than-one"
    };
    let clippy_last_end: Value = match clippy_lines.last() {
        Some(line) => line["end"].clone(),
        None => Value::Null,
    };
    return json_object(vec![
        (
            "outcome",
            json_object(vec![
                ("samples", Value::String(String::from(samples_word))),
                ("rolesRead", role_list(outcome.roles_read.as_slice())),
                (
                    "rolesStillRunning",
                    role_list(outcome.roles_still_running.as_slice()),
                ),
            ]),
        ),
        (
            "firstSuite",
            json_object(vec![
                ("role", first_suite["role"].clone()),
                ("end", first_suite["end"].clone()),
                ("peakBytes", first_suite["peakBytes"].clone()),
                ("statShmem", first_suite["stat"]["shmem"].clone()),
                ("events", first_suite["events"].clone()),
                (
                    "cgroupPath",
                    Value::String(normalize_case_dir(
                        first_suite["cgroupPath"]
                            .as_str()
                            .expect("cgroup path is a string"),
                        case_dir,
                    )),
                ),
                ("readAt", Value::String(String::from("<read-at>"))),
                ("processes", Value::Array(normalized_processes)),
            ]),
        ),
        ("anySuiteWithProcesses", Value::Bool(any_with_processes)),
        ("clippyLastEnd", clippy_last_end),
        ("endLineCount", Value::from(end_line_count as u64)),
    ]);
}
