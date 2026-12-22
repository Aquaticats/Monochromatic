//! Replays every committed gate-arguments TypeScript case against the Rust port.

#[path = "gate_arguments_fixture_cases/gate_arguments_fixture_support.rs"]
mod gate_arguments_fixture_support;
#[path = "gate_arguments_fixture_cases/gate_arguments_replay_unit_name.rs"]
mod gate_arguments_replay_unit_name;
#[path = "gate_arguments_fixture_cases/gate_arguments_replay_caps.rs"]
mod gate_arguments_replay_caps;
#[path = "gate_arguments_fixture_cases/gate_arguments_replay_arguments.rs"]
mod gate_arguments_replay_arguments;
#[path = "gate_arguments_fixture_cases/gate_arguments_replay_test_filter.rs"]
mod gate_arguments_replay_test_filter;
#[path = "gate_arguments_fixture_cases/gate_arguments_replay_clippy_support.rs"]
mod gate_arguments_replay_clippy_support;
#[path = "gate_arguments_fixture_cases/gate_arguments_replay_clippy.rs"]
mod gate_arguments_replay_clippy;

use gate_arguments_fixture_support::{
    cases_of,
    load_corpus,
    text_at,
};
use serde_json::Value;

/// Replay every case of one fixture group and answer how many ran.
fn replay_group(group: &str) -> usize {
    let corpus: Value = load_corpus();
    assert_eq!(corpus["schemaVersion"].as_u64(), Some(1));
    let cases: &Vec<Value> = cases_of(&corpus);
    let mut replayed: usize = 0;
    for case in cases {
        if text_at(case, "group") != group {
            continue;
        }
        let operation: &str = text_at(case, "operation");
        let id: &str = text_at(case, "id");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let actual: Option<Value> = match group {
            "error" | "unit-name" => {
                gate_arguments_replay_unit_name::actual_of(operation, input, id)
            }
            "caps" => gate_arguments_replay_caps::actual_of(operation, input, id),
            "arguments" => gate_arguments_replay_arguments::actual_of(operation, input, id),
            "test-filter" => {
                gate_arguments_replay_test_filter::actual_of(operation, input, id)
            }
            "clippy-toolchain" => {
                gate_arguments_replay_clippy::actual_of(operation, input, id)
            }
            _ => None,
        };
        let actual_value: Value = match actual {
            Some(found) => found,
            None => panic!("case {id}: operation {operation} is not replayed"),
        };
        assert_eq!(actual_value, *expected, "case {id}");
        replayed += 1;
    }
    assert!(replayed > 0, "group {group} holds replayed cases");
    return replayed;
}

/// Replay the error and gate unit-name cases.
#[test]
fn gate_arguments_replays_error_and_unit_name_cases() {
    assert!(replay_group("error") > 0);
    assert!(replay_group("unit-name") > 0);
}

/// Replay the gate caps and checked caps cases.
#[test]
fn gate_arguments_replays_caps_cases() {
    assert!(replay_group("caps") > 0);
}

/// Replay the command-line and caps-from-options cases.
#[test]
fn gate_arguments_replays_gate_argument_cases() {
    assert!(replay_group("arguments") > 0);
}

/// Replay the test filter and suite command cases.
#[test]
fn gate_arguments_replays_test_filter_cases() {
    assert!(replay_group("test-filter") > 0);
}

/// Replay the Clippy toolchain cases.
#[test]
fn gate_arguments_replays_clippy_toolchain_cases() {
    assert!(replay_group("clippy-toolchain") > 0);
}

/// Every captured case belongs to one of the replayed groups.
#[test]
fn gate_arguments_every_captured_case_belongs_to_a_replayed_group() {
    let corpus: Value = load_corpus();
    let cases: &Vec<Value> = cases_of(&corpus);
    let mut counted: usize = 0;
    for case in cases {
        let group: &str = text_at(case, "group");
        let known: bool = matches!(
            group,
            "error" | "unit-name" | "caps" | "arguments" | "test-filter" | "clippy-toolchain"
        );
        assert!(known, "case group {group} is replayed");
        assert!(!text_at(case, "id").is_empty());
        assert!(!text_at(case, "operation").is_empty());
        counted += 1;
    }
    assert!(counted > 0);
}
