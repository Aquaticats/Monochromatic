//! Sidecar controls for the captured scope caps cases.

use serde_json::Value;

use crate::gate_checks_caps::{
    ScopeCaps,
    checked_scope_caps,
    default_checks_unit_caps,
    scope_caps_problems,
    text_cap_problem,
    whole_cap_problem,
};
use crate::gate_checks_fixture_support::{
    read_fixture_json,
    string_list,
};

/// Read one caps object from fixture JSON.
fn caps_from_json(value: &Value) -> ScopeCaps {
    return ScopeCaps {
        unit_cpu_quota: value["unitCpuQuota"]
            .as_str()
            .expect("unitCpuQuota is a string")
            .to_string(),
        unit_memory_max: value["unitMemoryMax"]
            .as_str()
            .expect("unitMemoryMax is a string")
            .to_string(),
        unit_tasks_max: value["unitTasksMax"]
            .as_f64()
            .expect("unitTasksMax is a number"),
        unit_io_weight: value["unitIoWeight"]
            .as_f64()
            .expect("unitIoWeight is a number"),
    };
}

/// Compare one checked caps value with its fixture record.
fn assert_caps_match(
    actual: &ScopeCaps,
    expected: &Value,
    case_name: &str,
) {
    assert_eq!(
        actual.unit_cpu_quota,
        expected["unitCpuQuota"]
            .as_str()
            .expect("unitCpuQuota is a string"),
        "{case_name}: cpu quota"
    );
    assert_eq!(
        actual.unit_memory_max,
        expected["unitMemoryMax"]
            .as_str()
            .expect("unitMemoryMax is a string"),
        "{case_name}: memory max"
    );
    assert_eq!(
        actual.unit_tasks_max,
        expected["unitTasksMax"]
            .as_f64()
            .expect("unitTasksMax is a number"),
        "{case_name}: tasks max"
    );
    assert_eq!(
        actual.unit_io_weight,
        expected["unitIoWeight"]
            .as_f64()
            .expect("unitIoWeight is a number"),
        "{case_name}: io weight"
    );
}

#[test]
fn default_caps_match_the_recorded_constants() {
    let fixture: Value = read_fixture_json("checks-start.json");
    let expected: ScopeCaps = caps_from_json(&fixture["constants"]["defaultChecksUnitCaps"]);
    assert_eq!(default_checks_unit_caps(), expected);
}

#[test]
fn scope_caps_cases_match_the_fixture() {
    let fixture: Value = read_fixture_json("checks-start.json");
    let cases: &Vec<Value> = fixture["capsCases"]
        .as_array()
        .expect("caps cases are a list");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name is a string");
        let caps: ScopeCaps = caps_from_json(&case["input"]["caps"]);
        let expected_problems: Vec<String> = string_list(&case["problems"]);
        assert_eq!(
            scope_caps_problems(&caps),
            expected_problems,
            "{name}: problems"
        );
        let checked: &Value = &case["checked"];
        match checked["ok"].as_bool().expect("checked ok is a boolean") {
            true => {
                let actual: ScopeCaps = match checked_scope_caps(caps.clone()) {
                    Ok(value) => value,
                    Err(error) => panic!("{name}: expected success, got {error}"),
                };
                assert_caps_match(&actual, &checked["value"], name);
            }
            false => {
                let error = match checked_scope_caps(caps.clone()) {
                    Ok(_) => panic!("{name}: expected refusal"),
                    Err(caught) => caught,
                };
                assert_eq!(error.name(), "NativeGateError", "{name}: error name");
                assert_eq!(
                    error.message(),
                    checked["error"]["message"]
                        .as_str()
                        .expect("error message is a string"),
                    "{name}: error message"
                );
            }
        }
    }
}

#[test]
fn text_and_whole_cap_helpers_match_the_captured_sentences() {
    assert!(text_cap_problem("20G", "--unit-memory-max").is_empty());
    assert_eq!(
        text_cap_problem("", "--unit-memory-max"),
        vec!["--unit-memory-max is empty, and systemd reads a cap from a value such as 20G or 1000%.".to_string()]
    );
    assert_eq!(
        text_cap_problem("800% ", "--unit-cpu-quota"),
        vec!["--unit-cpu-quota \"800% \" holds a character systemd does not read in a cap value; use letters, digits, \".\" and \"%\" as in 20G or 1000%.".to_string()]
    );
    assert!(whole_cap_problem(1.0, "--unit-tasks-max").is_empty());
    assert_eq!(
        whole_cap_problem(1.5, "--unit-tasks-max"),
        vec!["--unit-tasks-max 1.5 is not a whole number from one.".to_string()]
    );
}
