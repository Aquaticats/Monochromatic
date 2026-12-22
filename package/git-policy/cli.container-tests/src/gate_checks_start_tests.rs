//! Sidecar controls for the captured checks-start arguments and start cases.

use serde_json::Value;

use super::start_test_support::{
    caps_from_json,
    normalize_root,
    run_start_case,
};
use crate::gate_checks_fixture_support::{
    read_fixture_json,
    scratch_case,
    string_list,
};
use crate::gate_checks_start::{
    CHECKS_START_DEADLINE_MILLISECONDS,
    CHECKS_TASK,
    StartChecksArgumentsInput,
    checks_unit_arguments,
};

#[test]
fn checks_start_constants_match_the_fixture() {
    let fixture: Value = read_fixture_json("checks-start.json");
    assert_eq!(
        fixture["constants"]["checksTask"].as_str(),
        Some(CHECKS_TASK)
    );
    assert_eq!(
        fixture["constants"]["checksStartDeadlineMilliseconds"].as_u64(),
        Some(CHECKS_START_DEADLINE_MILLISECONDS)
    );
}

#[test]
fn checks_unit_arguments_match_the_fixture_cases() {
    let fixture: Value = read_fixture_json("checks-start.json");
    let cases: &Vec<Value> = fixture["unitArgumentCases"]
        .as_array()
        .expect("argument cases are a list");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let input: &Value = &case["input"];
        let caps = caps_from_json(&input["caps"]);
        let requested = StartChecksArgumentsInput {
            unit: input["unit"].as_str().expect("unit"),
            worktree: input["worktree"].as_str().expect("worktree"),
            log: input["log"].as_str().expect("log"),
            answers_directory: input["answersDirectory"]
                .as_str()
                .expect("answersDirectory"),
            caps: &caps,
        };
        assert_eq!(
            checks_unit_arguments(&requested),
            string_list(&case["output"]),
            "{name}"
        );
    }
}

#[test]
fn start_checks_cases_match_the_fixture() {
    let fixture: Value = read_fixture_json("checks-start.json");
    let cases: &Vec<Value> = fixture["startCases"]
        .as_array()
        .expect("start cases are a list");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let scratch = scratch_case(name);
        let root: String = scratch.path().to_string_lossy().into_owned();
        let run = run_start_case(case, root.as_str());
        let expected: &Value = &case["outcome"];
        let expected_ok: bool = expected["ok"].as_bool().expect("outcome ok");
        match run.result {
            Ok(started) => {
                assert!(expected_ok, "{name}: expected refusal");
                let expected_value: &Value = &expected["value"];
                assert_eq!(started.unit, expected_value["unit"].as_str().expect("unit"));
                assert_eq!(
                    normalize_root(started.log.as_str(), root.as_str()),
                    expected_value["log"].as_str().expect("log")
                );
                assert_eq!(
                    normalize_root(started.answers_directory.as_str(), root.as_str()),
                    expected_value["answersDirectory"]
                        .as_str()
                        .expect("answersDirectory")
                );
            }
            Err(error) => {
                assert!(!expected_ok, "{name}: expected success");
                assert_eq!(
                    error.name(),
                    expected["error"]["name"].as_str().expect("error name")
                );
                let expected_message: &str = expected["error"]["message"]
                    .as_str()
                    .expect("error message");
                let actual_message: String =
                    normalize_root(error.message().as_str(), root.as_str());
                match expected_message.split_once("<spawn-error>") {
                    Some((prefix, suffix)) => {
                        assert!(
                            actual_message.starts_with(prefix),
                            "{name}: {actual_message:?} starts with {prefix:?}"
                        );
                        assert!(
                            actual_message.len() > prefix.len() + suffix.len(),
                            "{name}: spawn detail present"
                        );
                        assert!(
                            actual_message.ends_with(suffix),
                            "{name}: message ends with {suffix:?}"
                        );
                    }
                    None => {
                        assert_eq!(actual_message, expected_message, "{name}");
                    }
                }
            }
        }
        assert_eq!(
            run.printed,
            string_list(&case["printed"]),
            "{name}: printed lines"
        );
        let expected_invocations: &Vec<Value> = case["recordedInvocations"]
            .as_array()
            .expect("recorded invocations are a list");
        let actual_invocations: Vec<Vec<String>> = run
            .layer
            .invocations
            .into_inner()
            .into_iter()
            .map(|arguments| {
                return arguments
                    .into_iter()
                    .map(|word| return normalize_root(word.as_str(), root.as_str()))
                    .collect();
            })
            .collect();
        assert_eq!(
            actual_invocations.len(),
            expected_invocations.len(),
            "{name}: invocation count"
        );
        for (actual_words, expected_words) in
            actual_invocations.iter().zip(expected_invocations.iter())
        {
            assert_eq!(
                *actual_words,
                string_list(expected_words),
                "{name}: invocation words"
            );
        }
        let started_path = run.answers_directory.join("started.json");
        match case["files"].get("started.json") {
            Some(expected_text_value) => {
                let actual_text: String =
                    std::fs::read_to_string(started_path).expect("start record is readable");
                assert_eq!(
                    normalize_root(actual_text.as_str(), root.as_str()),
                    expected_text_value
                        .as_str()
                        .expect("start record is a string"),
                    "{name}: start record"
                );
            }
            None => {
                assert!(
                    !run.answers_directory.exists(),
                    "{name}: no answers folder is made"
                );
            }
        }
    }
}
