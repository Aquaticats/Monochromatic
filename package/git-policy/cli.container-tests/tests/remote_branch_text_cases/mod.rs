//! Compare the ported branch printed lines,
//! masking,
//! settings and task cases with the committed TypeScript reference corpus.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of fixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

use crate::remote_branch_fixture_support as support;

use git_policy_cli_container_tests::remote_branch_error::RemoteBranchError;
use git_policy_cli_container_tests::remote_branch_lines::{
    RedStep,
    StepLine,
    error_excerpt_of,
    landing_summary_of,
    python_list_repr_of,
    red_message_of,
    step_line_of,
    time_text_of_milliseconds,
};
use git_policy_cli_container_tests::remote_branch_mask::{
    failed_test_names_of,
    mask_machine_text,
    new_failed_test_names_of,
    step_is_bad,
    summary_lines_of,
};
use git_policy_cli_container_tests::remote_branch_pattern::KnownPattern;
use git_policy_cli_container_tests::remote_branch_settings::{
    are_two_lower_case_letters,
    branch_settings_of,
};
use git_policy_cli_container_tests::remote_branch_task::{
    account_is_full_of,
    account_is_full_of_file,
    filter_slug_of,
    script_action_of,
    step_log_name_of,
    step_name_slug_of,
};
use serde_json::Value;
use std::fs;
use std::io;
use support::{
    fixture_cases,
    normalize_value,
    object_of,
    outcome_value,
    scratch_root,
    strings_of,
};

fn red_steps_of(value: &Value) -> Vec<RedStep> {
    return value
        .as_array()
        .expect("red array")
        .iter()
        .map(|entry| {
            return RedStep {
                what: entry["what"].as_str().expect("what").to_owned(),
                words: strings_of(&entry["words"]),
            };
        })
        .collect();
}

fn step_line_input_of(input: &Value) -> StepLine {
    return StepLine {
        time: input["time"].as_str().expect("time").to_owned(),
        machine: input["machine"].as_str().expect("machine").to_owned(),
        what: input["what"].as_str().expect("what").to_owned(),
        filter_words: strings_of(&input["filterWords"]),
        status: input["status"].as_i64().expect("status") as i32,
        seconds: input["seconds"].as_i64().expect("seconds"),
        summary_lines: strings_of(&input["summaryLines"]),
        failed: strings_of(&input["failed"]),
        new_failed: strings_of(&input["newFailed"]),
    };
}

fn expected_string(expected: &Value) -> String {
    return expected.as_str().expect("expected string").to_owned();
}

#[test]
fn printed_lines_match_the_captured_corpus() {
    support::use_utc_timezone();
    for case in fixture_cases() {
        let id: &str = case["id"].as_str().expect("id");
        let group: &str = case["group"].as_str().expect("group");
        if group != "lines" {
            continue;
        }
        let operation: &str = case["operation"].as_str().expect("operation");
        let input: &Value = &case["input"];
        let actual: String = match operation {
            "pythonListReprOf" => python_list_repr_of(strings_of(&input["items"]).as_slice()),
            "redMessageOf" => red_message_of(red_steps_of(&input["red"]).as_slice()),
            "timeTextOf" => time_text_of_milliseconds(input["epochMs"].as_i64().expect("epochMs")),
            "stepLineOf" => step_line_of(&step_line_input_of(input)),
            "errorExcerptOf" => error_excerpt_of(input["text"].as_str().expect("text")),
            "landingSummaryOf" => landing_summary_of(input["text"].as_str().expect("text")),
            other => panic!("unknown lines operation {other} in {id}"),
        };
        assert_eq!(actual, expected_string(&case["expected"]), "{id}");
    }
}

#[test]
fn masking_and_step_judgement_match_the_captured_corpus() {
    for case in fixture_cases() {
        let id: &str = case["id"].as_str().expect("id");
        let group: &str = case["group"].as_str().expect("group");
        if group != "mask" {
            continue;
        }
        let operation: &str = case["operation"].as_str().expect("operation");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        match operation {
            "maskMachineText" => {
                let actual: String = mask_machine_text(
                    input["text"].as_str().expect("text"),
                    input["letters"].as_str().expect("letters"),
                    input["testLetters"].as_str().expect("testLetters"),
                );
                assert_eq!(actual, expected_string(expected), "{id}");
            }
            "failedTestNamesOf" => {
                let actual: Value = support::value_of_strings(
                    failed_test_names_of(input["text"].as_str().expect("text")).as_slice(),
                );
                assert_eq!(actual, *expected, "{id}");
            }
            "newFailedTestNamesOf" => {
                let failed: Vec<String> = strings_of(&input["failed"]);
                let patterns: Vec<KnownPattern> = strings_of(&input["known"])
                    .iter()
                    .map(|source| {
                        return KnownPattern::compile(source.as_str())
                            .expect("known pattern compiles");
                    })
                    .collect();
                let actual: Value = support::value_of_strings(
                    new_failed_test_names_of(failed.as_slice(), patterns.as_slice()).as_slice(),
                );
                assert_eq!(actual, *expected, "{id}");
            }
            "summaryLinesOf" => {
                let actual: Value = support::value_of_strings(
                    summary_lines_of(input["text"].as_str().expect("text")).as_slice(),
                );
                assert_eq!(actual, *expected, "{id}");
            }
            "stepIsBad" => {
                let actual: bool = step_is_bad(
                    input["what"].as_str().expect("what"),
                    input["status"].as_i64().expect("status") as i32,
                    strings_of(&input["failed"]).as_slice(),
                    strings_of(&input["newFailed"]).as_slice(),
                    input["text"].as_str().expect("text"),
                );
                assert_eq!(Value::Bool(actual), *expected, "{id}");
            }
            other => panic!("unknown mask operation {other} in {id}"),
        }
    }
}

fn settings_value_of(
    settings: &git_policy_cli_container_tests::remote_branch_settings::BranchSettings
) -> Value {
    let known: Vec<Value> = settings
        .known
        .iter()
        .map(|pattern| {
            return object_of(vec![
                ("source", Value::String(pattern.source().to_owned())),
                ("flags", Value::String(String::from("u"))),
            ]);
        })
        .collect();
    return object_of(vec![
        ("branch", Value::String(settings.branch.clone())),
        ("letters", Value::String(settings.letters.clone())),
        (
            "lettersForTests",
            Value::String(settings.letters_for_tests.clone()),
        ),
        (
            "library",
            support::value_of_strings(settings.library.as_slice()),
        ),
        (
            "program",
            support::value_of_strings(settings.program.as_slice()),
        ),
        ("known", Value::Array(known)),
        ("land", support::value_of_strings(settings.land.as_slice())),
        (
            "lints",
            support::value_of_strings(settings.lints.as_slice()),
        ),
        ("mergeMain", Value::Bool(settings.merge_main)),
        ("oneMachine", Value::Bool(settings.one_machine)),
    ]);
}

#[test]
fn settings_reader_matches_the_captured_corpus() {
    for case in fixture_cases() {
        let id: &str = case["id"].as_str().expect("id");
        let group: &str = case["group"].as_str().expect("group");
        if group != "settings" {
            continue;
        }
        let operation: &str = case["operation"].as_str().expect("operation");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        if operation == "knownPatternTest" {
            continue;
        }
        if operation == "areTwoLowerCaseLetters" {
            let actual: bool = are_two_lower_case_letters(input["text"].as_str().expect("text"));
            assert_eq!(Value::Bool(actual), *expected, "{id}");
            continue;
        }
        let temp = scratch_root("settings");
        let relative: &str = input["relativePath"].as_str().expect("relativePath");
        let settings_path = temp.path().join(relative);
        let settings_path_text: String = settings_path.to_string_lossy().into_owned();
        if input.get("exists").and_then(|value| return value.as_bool()) != Some(false) {
            if let Some(parent) = settings_path.parent() {
                fs::create_dir_all(parent).expect("settings parent");
            }
            let content: &str = input["content"].as_str().expect("content");
            fs::write(settings_path.as_path(), content).expect("settings file written");
        }
        let actual: Value = outcome_value(
            branch_settings_of(settings_path_text.as_str())
                .map(|settings| return settings_value_of(&settings)),
        );
        let normalized: Value = normalize_value(&actual, temp.path());
        assert_eq!(normalized, *expected, "{id}");
    }
}

/// What:
///  Replays the captured settings known-pattern tests against the Rust pattern reader.
/// Why:
///  the TypeScript settings unit test tested each compiled pattern against a failed test name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(settings.known[1]?.test('a::flaky')).toBe(true);
/// ```
#[test]
fn known_pattern_tests_match_the_captured_corpus() {
    for case in fixture_cases() {
        let id: &str = case["id"].as_str().expect("id");
        let group: &str = case["group"].as_str().expect("group");
        let operation: &str = case["operation"].as_str().expect("operation");
        if group != "settings" || operation != "knownPatternTest" {
            continue;
        }
        let temp = scratch_root("known-pattern");
        let input: &Value = &case["input"];
        let relative: &str = input["relativePath"].as_str().expect("relativePath");
        let settings_path = temp.path().join(relative);
        if let Some(parent) = settings_path.parent() {
            fs::create_dir_all(parent).expect("settings parent");
        }
        let content: &str = input["content"].as_str().expect("content");
        fs::write(settings_path.as_path(), content).expect("settings file written");
        let settings_path_text: String = settings_path.to_string_lossy().into_owned();
        let settings = branch_settings_of(settings_path_text.as_str()).expect("settings read");
        let index_value: i64 = input["knownIndex"].as_i64().expect("knownIndex");
        let index: usize = usize::try_from(index_value).expect("known index fits");
        let pattern: &KnownPattern = settings.known.get(index).expect("known pattern exists");
        let name: &str = input["name"].as_str().expect("name");
        let expected: &Value = &case["expected"];
        assert_eq!(Value::Bool(pattern.test(name)), *expected, "{id}");
    }
}

#[test]
fn task_helpers_match_the_captured_corpus() {
    for case in fixture_cases() {
        let id: &str = case["id"].as_str().expect("id");
        let group: &str = case["group"].as_str().expect("group");
        if group != "task" {
            continue;
        }
        let operation: &str = case["operation"].as_str().expect("operation");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        match operation {
            "scriptActionOf" => {
                let actual: String = script_action_of(input["action"].as_str().expect("action"));
                assert_eq!(Value::String(actual), *expected, "{id}");
            }
            "stepNameSlugOf" => {
                let actual: String = step_name_slug_of(input["action"].as_str().expect("action"));
                assert_eq!(Value::String(actual), *expected, "{id}");
            }
            "filterSlugOf" => {
                let actual: String = filter_slug_of(strings_of(&input["filterWords"]).as_slice());
                assert_eq!(Value::String(actual), *expected, "{id}");
            }
            "stepLogNameOf" => {
                let actual: String = step_log_name_of(
                    input["backendKind"].as_str().expect("backendKind"),
                    input["letters"].as_str().expect("letters"),
                    input["slot"].as_str().expect("slot"),
                    input["action"].as_str().expect("action"),
                    strings_of(&input["filterWords"]).as_slice(),
                );
                assert_eq!(Value::String(actual), *expected, "{id}");
            }
            "accountIsFullOf" => {
                let temp = scratch_root("account-full");
                let path = temp.path().join("create/mvm-create.log");
                let path_text: String = path.to_string_lossy().into_owned();
                let text: &str = input["text"].as_str().expect("text");
                let mode: &str = input["logMode"].as_str().expect("logMode");
                let log_content: Option<&str> = input["logContent"].as_str();
                let result: Result<bool, RemoteBranchError> = match mode {
                    "file" => {
                        if let Some(parent) = path.parent() {
                            fs::create_dir_all(parent).expect("create log parent");
                        }
                        match log_content {
                            Some(content) => {
                                fs::write(path.as_path(), content).expect("create log")
                            }
                            None => {
                                if path.exists() {
                                    fs::remove_file(path.as_path()).expect("create log removed");
                                }
                            }
                        }
                        account_is_full_of_file(text, path_text.as_str())
                    }
                    "injected" => {
                        let content: String = log_content.unwrap_or("").to_owned();
                        account_is_full_of(text, path_text.as_str(), |_path| {
                            return Ok(content.clone());
                        })
                    }
                    "missing-error" => account_is_full_of(text, path_text.as_str(), |_path| {
                        return Err(io::Error::new(io::ErrorKind::NotFound, "missing"));
                    }),
                    "other-error" => account_is_full_of(text, path_text.as_str(), |_path| {
                        return Err(io::Error::other("permission denied"));
                    }),
                    other => panic!("unknown log mode {other} in {id}"),
                };
                let actual: Value = outcome_value(result.map(|value| return Value::Bool(value)));
                assert_eq!(actual, *expected, "{id}");
            }
            other => panic!("unknown task operation {other} in {id}"),
        }
    }
}
