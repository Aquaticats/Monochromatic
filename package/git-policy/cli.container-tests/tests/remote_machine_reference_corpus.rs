//! Replays the committed TypeScript reference corpus for rented machine controls.

use monochromatic_empty_home as _;

#[path = "remote_machine_reference_cases/remote_machine_reference_support.rs"]
mod support;

#[path = "remote_machine_reference_cases/remote_machine_reference_text.rs"]
mod text_cases;

#[path = "remote_machine_reference_cases/remote_machine_reference_commands.rs"]
mod command_cases;

#[path = "remote_machine_reference_cases/remote_machine_reference_orchestration.rs"]
mod orchestration_cases;

#[path = "remote_machine_reference_cases/remote_machine_reference_pins.rs"]
mod pins_cases;

#[path = "remote_machine_reference_cases/remote_machine_wait_and_detached_tests.rs"]
mod wait_and_detached_tests;

use serde_json::Value;
use support::{
    fixture_document,
    value_strings,
};

#[test]
fn machine_controls_corpus_has_expected_shape() {
    let document: Value = fixture_document();
    assert_eq!(document["schemaVersion"].as_u64(), Some(1));
    assert_eq!(
        document["captureCommit"].as_str(),
        Some("9f34c2218c4869e9604c78d8e259c06ed90975a5")
    );
    assert_eq!(
        document["normalizedFields"]
            .as_array()
            .expect("normalized fields")
            .len(),
        0
    );
    let source_files: Vec<String> = value_strings(&document["sourceFiles"]);
    assert!(source_files.contains(&String::from(
        "package/git-policy/cli/bin/native-rented-machine.ts"
    )));
    let source_tests: Vec<String> = value_strings(&document["sourceTestFiles"]);
    assert!(source_tests.contains(&String::from(
        "package/git-policy/cli/bin/native-rented-machine-log-follow.unit.test.ts"
    )));
}

#[test]
fn replays_every_committed_machine_controls_case() {
    let document: Value = fixture_document();
    let cases: &Vec<Value> = document["cases"].as_array().expect("cases list");
    let mut replayed: usize = 0;
    for case in cases {
        let id: &str = case["id"].as_str().expect("case id");
        let operation: &str = case["operation"].as_str().expect("operation");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let handled_text: bool = text_cases::replay(operation, input, expected, id);
        let handled_commands: bool = command_cases::replay(operation, input, expected, id);
        let handled_orchestration: bool =
            orchestration_cases::replay(operation, input, expected, id);
        let handled_pins: bool = pins_cases::replay(operation, input, expected, id);
        let handled_count: usize = [
            handled_text,
            handled_commands,
            handled_orchestration,
            handled_pins,
        ]
        .into_iter()
        .filter(|handled| return *handled)
        .count();
        assert_eq!(
            handled_count, 1,
            "case {id}: exactly one replay module must handle {operation}"
        );
        replayed += 1;
    }
    assert_eq!(replayed, cases.len());
    assert!(replayed > 0);
}
