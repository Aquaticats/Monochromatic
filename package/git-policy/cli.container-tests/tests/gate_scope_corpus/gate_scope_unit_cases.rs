//! Captured unit and naming cases for the gate scope port.

use crate::gate_scope_fixture_support::{
    case_name,
    fixture_cases,
    read_fixture,
    string_list,
};
use crate::gate_scope_json_support::{
    caps_from_value,
    object,
    text,
    text_list,
};

use git_policy_cli_container_tests::gate_scope_unit::{
    GATE_EXIT_STATUS_MARKER,
    GATE_TASK,
    gate_unit_arguments,
    gate_unit_shell_command,
};
use git_policy_cli_container_tests::gate_scope_unit_name::{
    GATE_UNIT_NAME_PREFIX,
    format_local_stamp,
    gate_label_on_main_tip,
    gate_label_problems,
    gate_label_stem,
    gate_unit_name,
    local_moment_now,
    local_stamp,
};
use serde_json::Value;

#[test]
fn unit_fixture_cases_match() {
    let fixture: Value = read_fixture("unit.json");
    for case in fixture_cases(&fixture) {
        let name: &str = case_name(case);
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        match case["operation"].as_str().expect("operation is text") {
            "unit-constants" => {
                let actual = object(vec![
                    ("gateTask", text(GATE_TASK)),
                    ("gateExitStatusMarker", text(GATE_EXIT_STATUS_MARKER)),
                    ("gateUnitNamePrefix", text(GATE_UNIT_NAME_PREFIX)),
                ]);
                assert_eq!(expected, &actual, "{name}");
            }
            "gate-unit-shell-command" => {
                let caps = caps_from_value(&input["caps"]);
                assert_eq!(
                    expected["shellCommand"],
                    text(gate_unit_shell_command(&caps).as_str()),
                    "{name}"
                );
            }
            "gate-unit-arguments" => {
                let caps = caps_from_value(&input["caps"]);
                let arguments: Vec<String> = gate_unit_arguments(
                    input["name"].as_str().expect("name"),
                    input["worktree"].as_str().expect("worktree"),
                    input["log"].as_str().expect("log"),
                    &caps,
                );
                assert_eq!(
                    expected["arguments"],
                    text_list(arguments.as_slice()),
                    "{name}"
                );
            }
            "gate-label-problems" => {
                let problems: Vec<String> =
                    gate_label_problems(input["label"].as_str().expect("label"));
                assert_eq!(
                    expected["problems"],
                    text_list(problems.as_slice()),
                    "{name}"
                );
            }
            "local-stamp" => {
                let unix_milliseconds: i64 = input["unixMilliseconds"]
                    .as_i64()
                    .expect("unixMilliseconds number");
                let offset: i32 = i32::try_from(
                    input["offsetMinutes"]
                        .as_i64()
                        .expect("offsetMinutes number"),
                )
                .expect("offset fits i32");
                let stamp: String =
                    format_local_stamp(unix_milliseconds, offset).expect("moment is formattable");
                assert_eq!(expected["stamp"], text(stamp.as_str()), "{name}");
            }
            "gate-unit-name" => {
                let unit: String = gate_unit_name(
                    input["label"].as_str().expect("label"),
                    input["stamp"].as_str().expect("stamp"),
                );
                assert_eq!(expected["unit"], text(unit.as_str()), "{name}");
            }
            "gate-label-stem" => {
                let stem: String = gate_label_stem(input["worktree"].as_str().expect("worktree"));
                assert_eq!(expected["stem"], text(stem.as_str()), "{name}");
            }
            "gate-label-on-main-tip" => {
                let label: String = gate_label_on_main_tip(
                    input["worktree"].as_str().expect("worktree"),
                    input["sha"].as_str().expect("sha"),
                );
                assert_eq!(expected["label"], text(label.as_str()), "{name}");
                let problems: Vec<String> = gate_label_problems(label.as_str());
                assert_eq!(
                    expected["problems"],
                    text_list(problems.as_slice()),
                    "{name}"
                );
            }
            other => panic!("unit fixture operation {other} is unknown"),
        }
    }
}

#[test]
fn current_local_stamp_has_the_shape_a_unit_name_needs() {
    let moment = local_moment_now();
    let stamp: String = local_stamp(moment).expect("current moment is formattable");
    assert_eq!(stamp.len(), 20);
    let bytes: &[u8] = stamp.as_bytes();
    assert_eq!(bytes[8], b'T');
    assert!(bytes[15] == b'+' || bytes[15] == b'-');
    for (place, byte) in bytes.iter().enumerate() {
        if place == 8 || place == 15 {
            continue;
        }
        assert!(byte.is_ascii_digit(), "stamp digit at {place}");
    }
}

#[test]
fn unit_fixture_argument_list_is_readable_as_strings() {
    let fixture: Value = read_fixture("unit.json");
    let case: &Value = fixture_cases(&fixture)
        .iter()
        .find(|entry| return entry["name"] == "accepted-unit-arguments-recorded-gate")
        .expect("recorded gate case exists");
    let arguments: Vec<String> = string_list(&case["expected"]["arguments"]);
    assert_eq!(arguments.first().map(String::as_str), Some("--user"));
}
