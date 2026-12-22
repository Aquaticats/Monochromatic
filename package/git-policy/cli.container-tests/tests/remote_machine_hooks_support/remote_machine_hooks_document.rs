//! Shared renderers for replayed hook outcomes.

use super::remote_machine_hooks_fixture_tree::{
    normalize_text,
    object_value,
};
use git_policy_cli_container_tests::remote_machine_error::RemoteMachineFailure;
use serde_json::Value;

pub fn failure_value(
    failure: &RemoteMachineFailure,
    case_dir_text: &str,
    repo_root_text: &str,
) -> Value {
    return object_value(vec![
        ("kind", Value::String(String::from("error"))),
        ("name", Value::String(failure.name().to_owned())),
        (
            "message",
            Value::String(normalize_text(
                failure.message(),
                case_dir_text,
                repo_root_text,
            )),
        ),
    ]);
}

pub fn expected_outcome<'a>(
    expected: &'a Value,
    id: &str,
) -> &'a Value {
    return expected
        .get("outcome")
        .unwrap_or_else(|| panic!("case {id} has outcome"));
}

pub fn assert_hook_result(
    id: &str,
    expected: &Value,
    actual_outcome: Value,
    actual_stdout: String,
    actual_stderr_lines: Value,
    actual_calls: Value,
    actual_files: Value,
) {
    assert_eq!(
        actual_outcome,
        *expected_outcome(expected, id),
        "case {id} outcome"
    );
    assert_eq!(
        actual_stdout,
        expected["stdout"].as_str().expect("expected stdout"),
        "case {id} stdout"
    );
    assert_eq!(
        actual_stderr_lines, expected["stderrLines"],
        "case {id} stderr lines"
    );
    assert_eq!(actual_calls, expected["calls"], "case {id} calls");
    assert_eq!(actual_files, expected["files"], "case {id} files");
}
