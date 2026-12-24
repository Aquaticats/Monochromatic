//! Captured direct gate start cases for the gate scope port.

use crate::gate_scope_fixture_support::{
    NormalizeContext,
    case_name,
    create_gate_repository,
    entries_if_exists,
    fixture_cases,
    normalize_value,
    prepare_base,
    read_fixture,
    replace_root,
    scratch_dir,
    string_map,
};
use crate::gate_scope_json_support::{
    caps_from_value,
    object,
    text,
    text_list,
};
use crate::gate_scope_launcher_support::FakeUnitLauncher;

use git_policy_cli_container_tests::gate_scope_start::{
    StartGateUnitInput,
    start_gate_unit_with_launcher,
};
use git_policy_cli_container_tests::gate_scope_unit_name::LocalMoment;
use serde_json::Value;

#[test]
fn start_fixture_cases_match() {
    let fixture: Value = read_fixture("start.json");
    for case in fixture_cases(&fixture) {
        let name: &str = case_name(case);
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let scratch = scratch_dir("start");
        prepare_base(scratch.path());
        let _repository = create_gate_repository(scratch.path());
        let repository_text: String = replace_root(
            input["repository"].as_str().expect("repository"),
            scratch.path(),
        );
        let worktree: String = input["worktree"].as_str().expect("worktree").to_string();
        let label: String = input["label"].as_str().expect("label").to_string();
        let log_directory: String = replace_root(
            input["logDirectory"].as_str().expect("logDirectory"),
            scratch.path(),
        );
        let caps = caps_from_value(&input["caps"]);
        let moment = LocalMoment {
            unix_milliseconds: input["momentMilliseconds"]
                .as_i64()
                .expect("momentMilliseconds"),
            timezone_offset_minutes: 0,
        };
        let extra: std::collections::BTreeMap<String, String> =
            string_map(&input["extraEnvironment"]);
        let fail: bool = extra.get("GATE_STAND_IN_FAIL").map(String::as_str) == Some("1");
        let mut launcher: FakeUnitLauncher = if fail {
            FakeUnitLauncher::refusing()
        } else {
            FakeUnitLauncher::accepting()
        };
        launcher.extra_stderr = extra.get("GATE_STAND_IN_EXTRA_STDERR").cloned();
        let mut printed: Vec<String> = Vec::new();
        let mut print = |line: &str| {
            printed.push(line.to_string());
        };
        let result = start_gate_unit_with_launcher(
            StartGateUnitInput {
                repository: repository_text.as_str(),
                worktree: worktree.as_str(),
                label: label.as_str(),
                log_directory: log_directory.as_str(),
                caps: &caps,
                moment,
                print: &mut print,
            },
            &mut launcher,
        );
        let (result_json, error_json) = match &result {
            Ok(started) => (
                object(vec![
                    ("unit", text(started.unit.as_str())),
                    ("log", text(started.log.as_str())),
                    ("worktree", text(started.worktree.as_str())),
                ]),
                Value::Null,
            ),
            Err(error) => (
                Value::Null,
                object(vec![
                    ("name", text(error.name())),
                    ("message", text(error.message())),
                ]),
            ),
        };
        let printed_json: Vec<Value> = printed
            .iter()
            .map(|line| return text(line.as_str()))
            .collect();
        let captured = object(vec![
            ("result", result_json),
            ("error", error_json),
            ("printed", Value::Array(printed_json)),
        ]);
        let starts: Vec<Value> = launcher
            .starts
            .iter()
            .map(|entry| return text_list(entry))
            .collect();
        let log_path = std::path::Path::new(log_directory.as_str());
        let actual = object(vec![
            ("captured", captured),
            ("starts", Value::Array(starts)),
            ("logDirectoryExists", Value::Bool(log_path.exists())),
            (
                "logDirectoryEntries",
                text_list(entries_if_exists(log_path).as_slice()),
            ),
        ]);
        let context = NormalizeContext::root(scratch.path());
        assert_eq!(expected, &normalize_value(&actual, &context), "{name}");
    }
}
