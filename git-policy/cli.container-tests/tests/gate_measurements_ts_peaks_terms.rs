//! What:
//!  Rust tests named from the terms of `native-gate-container-peaks.unit.test.ts`.
//! Why:
//!  The recording loop must keep the TypeScript terms for both roles,
//!  lost events,
//!  a surviving scope and a deadline.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::gate_measurements_peaks_recording::record_gate_container_peaks_with;
use git_policy_cli_container_tests::gate_measurements_peaks_types::{
    GatePeakOutcome,
    GatePeakRecording,
};
use git_policy_cli_container_tests::gate_measurements_processes::ContainerProcess;
use git_policy_cli_container_tests::gate_measurements_types::GateContainerRole;
use serde_json::Value;
use std::fs;
use std::io;
use std::path::{
    Path,
    PathBuf,
};

/// The fixture poll interval in milliseconds.
const FIXTURE_INTERVAL_MILLISECONDS: u64 = 20;

/// Make one disposable directory under the package target folder.
fn scratch(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gate-measurements-tests");
    fs::create_dir_all(&base).expect("gate measurement scratch base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(&base)
        .expect("gate measurement scratch directory is made");
}

/// Write one fixture scope file,
/// creating its parent directories.
fn write_scope_file(
    scope: &Path,
    name: &str,
    text: &str,
) {
    let path: PathBuf = scope.join(name);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("scope file parent exists");
    }
    fs::write(&path, text).expect("scope file is written");
}

/// Write a running fixture scope with the figures the tests use.
fn write_running_scope(
    scope: &Path,
    peak_bytes: u64,
) {
    write_scope_file(scope, "memory.current", "629145600\n");
    write_scope_file(scope, "memory.peak", format!("{peak_bytes}\n").as_str());
    write_scope_file(scope, "memory.max", "2147483648\n");
    write_scope_file(
        scope,
        "memory.stat",
        "anon 71093452\nfile 481349632\nshmem 860160\n",
    );
    write_scope_file(scope, "memory.events", "max 0\noom 0\noom_kill 0\n");
    write_scope_file(scope, "pids.current", "23\n");
    write_scope_file(scope, "pids.peak", "133\n");
}

/// Write a gate log and both container ID files under one fixture tree.
fn write_fixture_run(tree: &Path) -> PathBuf {
    let suite_id: String = "3f2a9c1e".repeat(8);
    let clippy_id: String = "7b1d4e2f".repeat(8);
    let evidence: PathBuf = tree.join("evidence/native-HZPg8O");
    fs::create_dir_all(&evidence).expect("evidence directory is made");
    fs::write(evidence.join("suite.cid"), format!("{suite_id}\n")).expect("suite cid writes");
    fs::write(evidence.join("clippy.cid"), format!("{clippy_id}\n")).expect("clippy cid writes");
    let log_path: PathBuf = tree.join("gate.log");
    fs::write(
        &log_path,
        format!(
            "Native wrapper verification evidence: {}\n",
            evidence.to_string_lossy()
        ),
    )
    .expect("gate log writes");
    return log_path;
}

/// The fixture scope path for one container ID.
fn scope_path_of(
    root: &Path,
    id: &str,
) -> PathBuf {
    return root
        .join("user.slice")
        .join("user-1000.slice")
        .join("user@1000.service")
        .join("user.slice")
        .join(format!("libpod-{id}.scope"));
}

/// Parse every JSON line one recording wrote.
fn parsed_lines(out_path: &Path) -> Vec<Value> {
    let bytes: Vec<u8> = fs::read(out_path).expect("recording output reads");
    let text: String = String::from_utf8_lossy(&bytes).into_owned();
    let mut lines: Vec<Value> = Vec::new();
    for raw_line in text.trim().split('\n') {
        lines.push(serde_json::from_str(raw_line).expect("recording line is JSON"));
    }
    return lines;
}

/// Build a scripted clock that advances by one second per call.
fn scripted_clock() -> impl FnMut() -> u64 {
    let mut value: u64 = 1_000_000;
    return move || -> u64 {
        let current: u64 = value;
        value += 1_000;
        return current;
    };
}

/// Build an injected process reader returning one named test process.
fn injected_processes() -> impl FnMut(&Path, usize) -> io::Result<Vec<ContainerProcess>> {
    return |_path: &Path, _count: usize| -> io::Result<Vec<ContainerProcess>> {
        return Ok(Vec::new());
    };
}

#[test]
fn samples_both_containers_of_a_run_beside_the_tests_holding_their_memory_and_marks_the_role_whose_cgroup_went()
 {
    let tree = scratch("peaks-both-");
    let log_path: PathBuf = write_fixture_run(tree.path());
    let root: PathBuf = tree.path().join("cgroup");
    let suite_id: String = "3f2a9c1e".repeat(8);
    let clippy_id: String = "7b1d4e2f".repeat(8);
    let suite_scope: PathBuf = scope_path_of(root.as_path(), suite_id.as_str());
    let clippy_scope: PathBuf = scope_path_of(root.as_path(), clippy_id.as_str());
    write_running_scope(suite_scope.as_path(), 1_589_641_216);
    write_running_scope(clippy_scope.as_path(), 5_535_055_872);
    let out_path: PathBuf = tree.path().join("peaks.jsonl");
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
    let mut now_ms = scripted_clock();
    let mut read_processes = |_path: &Path, _count: usize| -> io::Result<Vec<ContainerProcess>> {
        return Ok(vec![ContainerProcess {
            pid: 4_242,
            rss_bytes: 4_096,
            label: String::from("node -e"),
        }]);
    };
    let gone_scope: PathBuf = tree.path().join("clippy-scope-gone");
    let mut poll_index: u64 = 0;
    let mut pause = |_milliseconds: u64| {
        if poll_index == 0 {
            fs::rename(clippy_scope.as_path(), gone_scope.as_path()).expect("clippy scope goes");
        }
        poll_index += 1;
    };
    let outcome: GatePeakOutcome =
        record_gate_container_peaks_with(&recording, &mut now_ms, &mut read_processes, &mut pause)
            .expect("both roles record");
    assert_eq!(
        outcome.roles_read,
        vec![GateContainerRole::Suite, GateContainerRole::Clippy]
    );
    assert_eq!(outcome.roles_still_running, vec![GateContainerRole::Suite]);
    assert!(outcome.samples > 1);
    let lines: Vec<Value> = parsed_lines(out_path.as_path());
    let suite_lines: Vec<&Value> = lines
        .iter()
        .filter(|line| return line["role"].as_str() == Some("suite"))
        .collect();
    let clippy_lines: Vec<&Value> = lines
        .iter()
        .filter(|line| return line["role"].as_str() == Some("clippy"))
        .collect();
    assert_eq!(suite_lines[0]["peakBytes"].as_u64(), Some(1_589_641_216));
    assert_eq!(suite_lines[0]["end"].as_bool(), Some(false));
    assert_eq!(suite_lines[0]["stat"]["shmem"].as_u64(), Some(860_160));
    assert!(suite_lines.iter().any(|line| {
        return line["processes"]
            .as_array()
            .map(|processes| return !processes.is_empty())
            .unwrap_or(false);
    }));
    assert_eq!(
        clippy_lines.last().map(|line| return line["end"].as_bool()),
        Some(Some(true))
    );
}

#[test]
fn ends_a_role_on_the_last_whole_reading_it_kept_when_a_reading_loses_the_events_a_kill_is_counted_in()
 {
    let tree = scratch("peaks-lost-");
    let log_path: PathBuf = write_fixture_run(tree.path());
    let root: PathBuf = tree.path().join("cgroup");
    let suite_id: String = "3f2a9c1e".repeat(8);
    let suite_scope: PathBuf = scope_path_of(root.as_path(), suite_id.as_str());
    write_running_scope(suite_scope.as_path(), 1_589_641_216);
    write_scope_file(
        suite_scope.as_path(),
        "memory.events",
        "max 1\noom 1\noom_kill 1\n",
    );
    let out_path: PathBuf = tree.path().join("peaks.jsonl");
    let recording: GatePeakRecording = GatePeakRecording {
        log_path,
        out_path: out_path.clone(),
        root: Some(root),
        user_id: Some(1_000),
        interval_milliseconds: Some(FIXTURE_INTERVAL_MILLISECONDS),
        process_interval_milliseconds: Some(9_007_199_254_740_991),
        deadline_milliseconds: FIXTURE_INTERVAL_MILLISECONDS * 200,
        roles: Some(vec![GateContainerRole::Suite]),
    };
    let mut now_ms = scripted_clock();
    let mut read_processes = injected_processes();
    let gone_scope: PathBuf = tree.path().join("suite-scope-gone");
    let mut poll_index: u64 = 0;
    let mut pause = |_milliseconds: u64| {
        if poll_index == 0 {
            fs::remove_file(suite_scope.join("memory.events")).expect("events file is removed");
        } else if poll_index == 1 {
            fs::rename(suite_scope.as_path(), gone_scope.as_path()).expect("suite scope goes");
        }
        poll_index += 1;
    };
    let outcome: GatePeakOutcome =
        record_gate_container_peaks_with(&recording, &mut now_ms, &mut read_processes, &mut pause)
            .expect("lost events record");
    let lines: Vec<Value> = parsed_lines(out_path.as_path());
    assert_eq!(outcome.roles_read, vec![GateContainerRole::Suite]);
    assert_eq!(outcome.roles_still_running, Vec::<GateContainerRole>::new());
    assert!(
        lines
            .iter()
            .all(|line| return line["events"]["oom_kill"].as_u64() == Some(1))
    );
    assert_eq!(
        lines.last().map(|line| return line["end"].as_bool()),
        Some(Some(true))
    );
}

#[test]
fn keeps_watching_a_role_whose_reading_lost_a_part_while_its_cgroup_is_still_there_and_ends_it_only_when_the_directory_goes()
 {
    let tree = scratch("peaks-still-");
    let log_path: PathBuf = write_fixture_run(tree.path());
    let root: PathBuf = tree.path().join("cgroup");
    let suite_id: String = "3f2a9c1e".repeat(8);
    let suite_scope: PathBuf = scope_path_of(root.as_path(), suite_id.as_str());
    write_running_scope(suite_scope.as_path(), 1_589_641_216);
    write_scope_file(
        suite_scope.as_path(),
        "memory.events",
        "max 1\noom 1\noom_kill 1\n",
    );
    let out_path: PathBuf = tree.path().join("peaks.jsonl");
    let recording: GatePeakRecording = GatePeakRecording {
        log_path,
        out_path: out_path.clone(),
        root: Some(root),
        user_id: Some(1_000),
        interval_milliseconds: Some(FIXTURE_INTERVAL_MILLISECONDS),
        process_interval_milliseconds: Some(9_007_199_254_740_991),
        deadline_milliseconds: FIXTURE_INTERVAL_MILLISECONDS * 100,
        roles: Some(vec![GateContainerRole::Suite]),
    };
    let mut now_ms = scripted_clock();
    let mut read_processes = injected_processes();
    let mut poll_index: u64 = 0;
    let mut pause = |_milliseconds: u64| {
        if poll_index == 0 {
            fs::remove_file(suite_scope.join("memory.events")).expect("events file is removed");
        }
        poll_index += 1;
    };
    let outcome: GatePeakOutcome =
        record_gate_container_peaks_with(&recording, &mut now_ms, &mut read_processes, &mut pause)
            .expect("lost events record");
    let lines: Vec<Value> = parsed_lines(out_path.as_path());
    assert_eq!(outcome.roles_read, vec![GateContainerRole::Suite]);
    assert_eq!(outcome.roles_still_running, vec![GateContainerRole::Suite]);
    assert!(!lines.is_empty());
    assert!(
        lines
            .iter()
            .all(|line| return line["end"].as_bool() == Some(false))
    );
    assert!(
        lines
            .iter()
            .all(|line| return line["events"]["oom_kill"].as_u64() == Some(1))
    );
}

#[test]
fn reaches_its_deadline_and_says_which_containers_it_was_still_watching_so_a_wait_never_runs_on() {
    let tree = scratch("peaks-deadline-");
    let log_path: PathBuf = write_fixture_run(tree.path());
    let recording: GatePeakRecording = GatePeakRecording {
        log_path,
        out_path: tree.path().join("peaks.jsonl"),
        root: Some(tree.path().join("cgroup")),
        user_id: Some(1_000),
        interval_milliseconds: Some(FIXTURE_INTERVAL_MILLISECONDS),
        process_interval_milliseconds: Some(FIXTURE_INTERVAL_MILLISECONDS),
        deadline_milliseconds: FIXTURE_INTERVAL_MILLISECONDS * 5,
        roles: None,
    };
    let mut now_ms = scripted_clock();
    let mut read_processes = injected_processes();
    let mut pause = |_milliseconds: u64| {
        return;
    };
    let outcome: GatePeakOutcome =
        record_gate_container_peaks_with(&recording, &mut now_ms, &mut read_processes, &mut pause)
            .expect("deadline record");
    assert_eq!(outcome.roles_read, Vec::<GateContainerRole>::new());
    assert_eq!(
        outcome.roles_still_running,
        vec![GateContainerRole::Suite, GateContainerRole::Clippy]
    );
    assert_eq!(outcome.samples, 0);
}
