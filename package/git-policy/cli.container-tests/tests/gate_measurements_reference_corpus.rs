//! What:
//!  Replays every committed TypeScript case of `fixtures/gate-resource-readings`
//!  against the Rust gate measurement port.
//! Why:
//!  The corpus is the durable oracle captured before the Rust port existed.

use monochromatic_empty_home as _;

/// Import the shared fixture helpers.
#[path = "gate_measurements_reference_cases/gate_measurements_case_support.rs"]
mod gate_measurements_case_support;

/// Import the cgroup memory and watch replay.
#[path = "gate_measurements_reference_cases/gate_measurements_cgroup_replay.rs"]
mod gate_measurements_cgroup_replay;

/// Import the process replay.
#[path = "gate_measurements_reference_cases/gate_measurements_process_replay.rs"]
mod gate_measurements_process_replay;

/// Import the evidence replay.
#[path = "gate_measurements_reference_cases/gate_measurements_evidence_replay.rs"]
mod gate_measurements_evidence_replay;

/// Import the peak poll replay.
#[path = "gate_measurements_reference_cases/gate_measurements_peaks_replay.rs"]
mod gate_measurements_peaks_replay;

/// Import the shared recording replay helpers.
#[path = "gate_measurements_reference_cases/gate_measurements_record_support.rs"]
mod gate_measurements_record_support;

/// Import the both-roles recording replay.
#[path = "gate_measurements_reference_cases/gate_measurements_record_both_roles_replay.rs"]
mod gate_measurements_record_both_roles_replay;

/// Import the recording scenario replay.
#[path = "gate_measurements_reference_cases/gate_measurements_record_replay.rs"]
mod gate_measurements_record_replay;

/// Import the peak CLI replay.
#[path = "gate_measurements_reference_cases/gate_measurements_cli_replay.rs"]
mod gate_measurements_cli_replay;

use gate_measurements_case_support::corpus_cases;
use gate_measurements_cgroup_replay::replay as replay_cgroup;
use gate_measurements_cli_replay::replay as replay_cli;
use gate_measurements_evidence_replay::replay as replay_evidence;
use gate_measurements_peaks_replay::replay as replay_peaks;
use gate_measurements_process_replay::replay as replay_process;
use gate_measurements_record_replay::replay as replay_record;
use serde_json::Value;

/// Replay every captured case whose group one selector names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of cases.filter((c) => select(c.group))) assert.deepEqual(run(testCase), testCase.expected);
/// ```
fn replay_groups(mut select: impl FnMut(&str) -> bool) -> usize {
    let mut replayed: usize = 0;
    for test_case in corpus_cases() {
        let group: &str = test_case["group"].as_str().expect("case group is a string");
        if !select(group) {
            continue;
        }
        let id: &str = test_case["id"].as_str().expect("case id is a string");
        let operation: &str = test_case["operation"]
            .as_str()
            .expect("case operation is a string");
        let input: &Value = &test_case["input"];
        let expected: &Value = &test_case["expected"];
        let handled: [bool; 6] = [
            replay_cgroup(operation, input, expected, id),
            replay_process(operation, input, expected, id),
            replay_evidence(operation, input, expected, id),
            replay_peaks(operation, input, expected, id),
            replay_record(operation, input, expected, id),
            replay_cli(operation, input, expected, id),
        ];
        let handled_count: usize = handled.into_iter().filter(|flag| return *flag).count();
        assert_eq!(
            handled_count, 1,
            "case {id}: exactly one replay module must handle {operation}"
        );
        replayed += 1;
    }
    return replayed;
}

/// Replay the cgroup memory and watch cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// native-gate-container-memory.unit.test.ts terms
/// ```
#[test]
fn replays_cgroup_memory_and_watch_cases() {
    let replayed: usize =
        replay_groups(|group| return group == "cgroup-memory" || group == "watch");
    assert!(replayed > 0, "cgroup memory and watch cases exist");
}

/// Replay the process naming and process listing cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// native-gate-container-processes.unit.test.ts terms
/// ```
#[test]
fn replays_process_cases() {
    let replayed: usize = replay_groups(|group| return group == "processes");
    assert!(replayed > 0, "process cases exist");
}

/// Replay the evidence discovery and ID file cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// native-gate-evidence-directory.ts terms
/// ```
#[test]
fn replays_evidence_cases() {
    let replayed: usize = replay_groups(|group| return group == "evidence");
    assert!(replayed > 0, "evidence cases exist");
}

/// Replay the peak poll and recording cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// native-gate-container-peaks.unit.test.ts terms
/// ```
#[test]
fn replays_peak_poll_and_record_cases() {
    let replayed: usize = replay_groups(|group| return group == "peaks");
    assert!(replayed > 0, "peak poll and recording cases exist");
}

/// Replay the peak CLI output and rejection cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// native-gate-container-peaks.ts command line terms
/// ```
#[test]
fn replays_peak_cli_cases() {
    let replayed: usize = replay_groups(|group| return group == "peaks-cli");
    assert!(replayed > 0, "peak CLI cases exist");
}
