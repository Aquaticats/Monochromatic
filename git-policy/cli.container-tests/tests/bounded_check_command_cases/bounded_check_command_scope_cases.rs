//! Replays the captured scope name,
//! argument and cap-validation cases.

use crate::bounded_check_command_fixture_support::{
    fixture_directory,
    read_fixture,
    string_list,
};
use git_policy_cli_container_tests::bounded_check_command_scope_caps::{
    ScopeCaps,
    checked_scope_caps,
    default_check_scope_caps,
    scope_caps_problems,
};
use git_policy_cli_container_tests::bounded_check_command_scope_names::{
    CHECK_FAILED_EXIT_CODE,
    CHECK_SCOPE_NAME_PREFIX,
    SYSTEMCTL_PROGRAM,
    ScopeArgumentsInput,
    check_scope_name,
    scope_arguments,
};
use serde_json::Value;

fn caps_from(value: &Value) -> ScopeCaps {
    return ScopeCaps {
        unit_cpu_quota: value["unitCpuQuota"]
            .as_str()
            .expect("cpu quota text")
            .to_string(),
        unit_memory_max: value["unitMemoryMax"]
            .as_str()
            .expect("memory max text")
            .to_string(),
        unit_tasks_max: value["unitTasksMax"].as_f64().expect("tasks number"),
        unit_io_weight: value["unitIoWeight"].as_f64().expect("io weight number"),
    };
}

fn number_value(number: f64) -> Value {
    if number.fract() == 0.0 && number >= i64::MIN as f64 && number <= i64::MAX as f64 {
        return Value::from(number as i64);
    }
    return Value::from(number);
}

fn caps_value(caps: &ScopeCaps) -> Value {
    let mut map = serde_json::Map::new();
    map.insert(
        String::from("unitCpuQuota"),
        Value::String(caps.unit_cpu_quota.clone()),
    );
    map.insert(
        String::from("unitMemoryMax"),
        Value::String(caps.unit_memory_max.clone()),
    );
    map.insert(
        String::from("unitTasksMax"),
        number_value(caps.unit_tasks_max),
    );
    map.insert(
        String::from("unitIoWeight"),
        number_value(caps.unit_io_weight),
    );
    return Value::Object(map);
}

#[test]
fn scope_constants_and_defaults_match_the_capture() {
    let fixture: Value = read_fixture("scope-cases.json");
    let constants: &Value = &fixture["constants"];
    assert_eq!(
        CHECK_SCOPE_NAME_PREFIX,
        constants["checkScopeNamePrefix"].as_str().expect("prefix")
    );
    assert_eq!(
        SYSTEMCTL_PROGRAM,
        constants["systemctlProgram"].as_str().expect("systemctl")
    );
    assert_eq!(
        i64::from(CHECK_FAILED_EXIT_CODE),
        constants["checkFailedExitCode"].as_i64().expect("exit")
    );
    assert_eq!(
        caps_value(&default_check_scope_caps()),
        constants["defaultCheckScopeCaps"]
    );
}

#[test]
fn captured_scope_names_match() {
    let fixture: Value = read_fixture("scope-cases.json");
    let cases: &Vec<Value> = fixture["checkScopeNameCases"]
        .as_array()
        .expect("scope name cases");
    for case in cases {
        let input: &Value = &case["input"];
        let name: String = check_scope_name(
            input["label"].as_str().expect("label"),
            input["stamp"].as_str().expect("stamp"),
            input["runToken"].as_str().expect("token"),
        );
        assert_eq!(name, case["output"].as_str().expect("expected name"));
    }
}

#[test]
fn captured_scope_arguments_match() {
    let fixture: Value = read_fixture("scope-cases.json");
    let cases: &Vec<Value> = fixture["scopeArgumentsCases"]
        .as_array()
        .expect("scope argument cases");
    for case in cases {
        let input: &Value = &case["input"];
        let caps: ScopeCaps = caps_from(&input["caps"]);
        let args: Vec<String> = string_list(&input["args"]);
        let actual: Vec<String> = scope_arguments(ScopeArgumentsInput {
            name: input["name"].as_str().expect("scope name"),
            caps: &caps,
            program: input["program"].as_str().expect("program"),
            args: args.as_slice(),
        });
        let expected: Vec<String> = string_list(&case["output"]);
        assert_eq!(
            actual,
            expected,
            "{}",
            input["name"].as_str().expect("name")
        );
    }
}

#[test]
fn captured_scope_cap_refusals_match() {
    let fixture: Value = read_fixture("scope-cases.json");
    let cases: &Vec<Value> = fixture["scopeCapsCases"]
        .as_array()
        .expect("scope cap cases");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let caps: ScopeCaps = caps_from(&case["caps"]);
        let actual_problems: Vec<String> = scope_caps_problems(&caps);
        let expected_problems: Vec<String> = string_list(&case["problems"]);
        assert_eq!(actual_problems, expected_problems, "{name}");
        let checked: &Value = &case["checked"];
        match checked["kind"].as_str().expect("checked kind") {
            "ok" => {
                let returned: ScopeCaps = checked_scope_caps(caps).expect("valid caps return");
                assert_eq!(caps_value(&returned), checked["caps"], "{name}");
            }
            "refused" => match checked_scope_caps(caps) {
                Ok(_) => panic!("{name}: invalid caps must be refused"),
                Err(error) => {
                    assert_eq!(error.name(), "NativeGateError", "{name}");
                    assert_eq!(
                        error.message(),
                        checked["message"].as_str().expect("refusal message"),
                        "{name}"
                    );
                }
            },
            other => panic!("unknown checked kind {other}"),
        }
    }
}

#[test]
fn the_corpus_directory_is_the_committed_fixture_folder() {
    let expected: String = fixture_directory()
        .file_name()
        .expect("fixture folder name")
        .to_string_lossy()
        .into_owned();
    assert_eq!(expected, "bounded-check-command");
}
