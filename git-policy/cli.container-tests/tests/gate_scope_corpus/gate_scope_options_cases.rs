//! Captured option,
//! deadline and cap cases for the gate scope port.

use crate::gate_scope_fixture_support::{
    case_name,
    fixture_cases,
    read_fixture,
    string_list,
    string_map,
};
use crate::gate_scope_json_support::{
    caps_from_value,
    caps_json,
    capture_json,
    number,
    object,
    scope_caps_from_value,
    scope_caps_json,
    text,
    text_list,
};

use git_policy_cli_container_tests::gate_scope_arguments::{
    CONTAINER_MEMORY_OPTION,
    CONTAINER_PIDS_LIMIT_OPTION,
    CPU_QUOTA_OPTION,
    GATE_CAPS_OPTION_NAMES,
    IO_WEIGHT_OPTION,
    MEMORY_MAX_OPTION,
    TASKS_MAX_OPTION,
    deadline_milliseconds_option,
    gate_caps_from_options,
};
use git_policy_cli_container_tests::gate_scope_caps::{
    MAXIMUM_UNIT_IO_WEIGHT,
    checked_gate_caps,
    default_gate_caps,
    gate_caps_problems,
};
use git_policy_cli_container_tests::gate_scope_checks_start::{
    checked_scope_caps,
    default_checks_unit_caps,
    scope_caps_problems,
};
use git_policy_cli_container_tests::gate_scope_cli_options::{
    every_option_text,
    missing_option_value_detail,
    parse_options_refusal,
    unknown_option_detail,
};
use git_policy_cli_container_tests::gate_verdict_arguments::{
    GateOptions,
    is_whole_number_text,
    number_option,
    parse_gate_options,
    repeated_flags,
    text_option,
    whole_number,
};
use serde_json::Value;

fn options_from_value(value: &Value) -> GateOptions {
    let positionals: Vec<String> = match value.get("positionals") {
        Some(found) => string_list(found),
        None => Vec::new(),
    };
    return GateOptions {
        values: string_map(&value["values"]),
        positionals,
    };
}

fn known_options(input: &Value) -> Vec<String> {
    return string_list(&input["knownOptions"]);
}

fn parse_input_options(
    input: &Value
) -> Result<GateOptions, git_policy_cli_container_tests::gate_verdict_error::NativeGateError> {
    let known: Vec<String> = known_options(input);
    let known_refs: Vec<&str> = known.iter().map(String::as_str).collect();
    return parse_gate_options(&string_list(&input["argv"]), known_refs.as_slice());
}

#[test]
fn option_fixture_cases_match() {
    let fixture: Value = read_fixture("options.json");
    for case in fixture_cases(&fixture) {
        let name: &str = case_name(case);
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        match case["operation"].as_str().expect("operation is text") {
            "option-constants" => {
                let defaults = caps_json(&default_gate_caps());
                let actual = object(vec![
                    ("cpuQuotaOption", text(CPU_QUOTA_OPTION)),
                    ("memoryMaxOption", text(MEMORY_MAX_OPTION)),
                    ("tasksMaxOption", text(TASKS_MAX_OPTION)),
                    ("ioWeightOption", text(IO_WEIGHT_OPTION)),
                    (
                        "containerPidsLimitOption",
                        text(CONTAINER_PIDS_LIMIT_OPTION),
                    ),
                    ("containerMemoryOption", text(CONTAINER_MEMORY_OPTION)),
                    (
                        "gateCapsOptionNames",
                        text_list(&GATE_CAPS_OPTION_NAMES.map(String::from)),
                    ),
                    ("maximumUnitIoWeight", number(MAXIMUM_UNIT_IO_WEIGHT)),
                    ("defaultGateCaps", defaults),
                ]);
                assert_eq!(expected, &actual, "{name}");
            }
            "gate-options" => {
                let parsed = parse_input_options(input);
                let actual: Value = match parsed {
                    Ok(options) => {
                        let mut values = serde_json::Map::new();
                        for (key, value) in &options.values {
                            values.insert(key.clone(), text(value.as_str()));
                        }
                        capture_json(Ok(object(vec![
                            ("values", Value::Object(values)),
                            ("positionals", text_list(options.positionals.as_slice())),
                        ])))
                    }
                    Err(error) => capture_json(Err(error)),
                };
                assert_eq!(expected, &actual, "{name}");
            }
            "repeated-flags" => {
                let known: Vec<String> = known_options(input);
                let known_refs: Vec<&str> = known.iter().map(String::as_str).collect();
                let flags: Vec<String> =
                    repeated_flags(&string_list(&input["argv"]), known_refs.as_slice());
                assert_eq!(expected["flags"], text_list(flags.as_slice()), "{name}");
            }
            "is-whole-number-text" => {
                assert_eq!(
                    expected["value"],
                    Value::Bool(is_whole_number_text(input["text"].as_str().expect("text"))),
                    "{name}"
                );
            }
            "whole-number" => {
                let result = whole_number(
                    input["text"].as_str().expect("text"),
                    input["name"].as_str().expect("name"),
                );
                let actual: Value = match result {
                    Ok(value) => capture_json(Ok(Value::from(value))),
                    Err(error) => capture_json(Err(error)),
                };
                assert_eq!(expected, &actual, "{name}");
            }
            "text-option" => {
                let options = options_from_value(input);
                let value: String = text_option(
                    &options,
                    input["name"].as_str().expect("name"),
                    input["fallback"].as_str().expect("fallback"),
                );
                assert_eq!(expected["value"], text(value.as_str()), "{name}");
            }
            "number-option" => {
                let result = parse_input_options(input).and_then(|options| {
                    return number_option(
                        &options,
                        input["name"].as_str().expect("name"),
                        input["fallback"].as_u64().expect("fallback"),
                    );
                });
                let actual: Value = match result {
                    Ok(value) => capture_json(Ok(Value::from(value))),
                    Err(error) => capture_json(Err(error)),
                };
                assert_eq!(expected, &actual, "{name}");
            }
            "deadline-milliseconds-option" => {
                let result = parse_input_options(input).and_then(|options| {
                    return deadline_milliseconds_option(
                        &options,
                        input["name"].as_str().expect("name"),
                        input["fallbackSeconds"].as_u64().expect("fallbackSeconds"),
                    );
                });
                let actual: Value = match result {
                    Ok(value) => capture_json(Ok(Value::from(value))),
                    Err(error) => capture_json(Err(error)),
                };
                assert_eq!(expected, &actual, "{name}");
            }
            "gate-caps-from-options" => {
                let result = parse_input_options(input).and_then(|options| {
                    return gate_caps_from_options(&options).map(|caps| return caps_json(&caps));
                });
                assert_eq!(expected, &capture_json(result), "{name}");
            }
            "gate-caps-problems" => {
                let caps = caps_from_value(&input["caps"]);
                let problems: Vec<String> = gate_caps_problems(&caps);
                assert_eq!(
                    expected["problems"],
                    text_list(problems.as_slice()),
                    "{name}"
                );
            }
            "checked-gate-caps" => {
                let caps = caps_from_value(&input["caps"]);
                let result = checked_gate_caps(caps).map(|checked| return caps_json(&checked));
                assert_eq!(expected, &capture_json(result), "{name}");
            }
            "scope-caps-problems" => {
                let caps = scope_caps_from_value(&input["caps"]);
                let problems: Vec<String> = scope_caps_problems(&caps);
                assert_eq!(
                    expected["problems"],
                    text_list(problems.as_slice()),
                    "{name}"
                );
            }
            "checked-scope-caps" => {
                let caps = scope_caps_from_value(&input["caps"]);
                let result =
                    checked_scope_caps(caps).map(|checked| return scope_caps_json(&checked));
                assert_eq!(expected, &capture_json(result), "{name}");
            }
            other => panic!("options fixture operation {other} is unknown"),
        }
    }
}

#[test]
fn check_scope_default_caps_match_the_recorded_values() {
    let caps = scope_caps_json(&default_checks_unit_caps());
    assert_eq!(caps["unitCpuQuota"], text("200%"));
    assert_eq!(caps["unitMemoryMax"], text("1G"));
    assert_eq!(caps["unitTasksMax"], number(256.0));
    assert_eq!(caps["unitIoWeight"], number(1.0));
}

#[test]
fn cli_option_refusal_helpers_match_captured_wording() {
    let fixture: Value = read_fixture("options.json");
    let unknown_case = fixture_cases(&fixture)
        .iter()
        .find(|entry| return entry["name"] == "rejected-gate-options-unknown")
        .expect("unknown option case exists");
    let known: Vec<String> = known_options(&unknown_case["input"]);
    let known_refs: Vec<&str> = known.iter().map(String::as_str).collect();
    let unknown = parse_options_refusal(
        unknown_option_detail("--worktre").as_str(),
        known_refs.as_slice(),
    );
    assert_eq!(
        text(unknown.message()),
        unknown_case["expected"]["error"]["message"]
    );
    let missing_case = fixture_cases(&fixture)
        .iter()
        .find(|entry| return entry["name"] == "rejected-gate-options-missing-value")
        .expect("missing value case exists");
    let missing = parse_options_refusal(
        missing_option_value_detail("--repository", false).as_str(),
        known_refs.as_slice(),
    );
    assert_eq!(
        text(missing.message()),
        missing_case["expected"]["error"]["message"]
    );
    assert_eq!(every_option_text(&[]), String::from("no options"));
    assert!(
        missing_option_value_detail("--repository", true)
            .contains("Option '--repository' argument is ambiguous.")
    );
}

/// What:
///  `overflowing_container_memory_is_refused_by_gate_caps` checks that a gate container memory
///  size whose byte product does not fit `u64` is reported as a cap problem.
/// Why:
///  The gate validates its container memory with the kept memory-size reader,
///  so a size the reader refuses must not pass the caps check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const caps = { ...defaultGateCaps, containerMemory: `${2 ** 64 - 1}g` };
/// expect(gateCapsProblems({ caps })).toHaveLength(1);
/// ```
#[test]
fn overflowing_container_memory_is_refused_by_gate_caps() {
    let overflowing_memory_size: String = format!("{}g", u64::MAX);
    let mut caps = default_gate_caps();
    caps.container_memory = Some(overflowing_memory_size.clone());
    let problems: Vec<String> = gate_caps_problems(&caps);
    assert_eq!(problems.len(), 1);
    assert!(problems[0].contains("--container-memory"));
    assert!(problems[0].contains(overflowing_memory_size.as_str()));
}
