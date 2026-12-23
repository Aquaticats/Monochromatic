//! Replay of the verdict fixture group.

use git_policy_cli_container_tests::remote_verdict_verdict::{
    checks_answer_lines_of,
    gate_verdict_of,
};
use serde_json::Value;

use crate::remote_verdict_support::strings;

fn text(value: &Value, key: &str) -> String {
    return value[key].as_str().expect("string field").to_string();
}

fn replay_verdict(input: &Value, expected: &Value, operation: &str) {
    match operation {
        "checksAnswerLinesOf" => {
            let checks_text: String = text(input, "checksText");
            let deadline: f64 = input["checksDeadlineSeconds"]
                .as_f64()
                .expect("deadline number");
            let answer = checks_answer_lines_of(checks_text.as_str(), deadline);
            assert_eq!(answer.lines, strings(&expected["lines"]));
            assert_eq!(
                answer.every_check_passed,
                expected["everyCheckPassed"].as_bool().expect("pass flag")
            );
        }
        "gateVerdictOf" => {
            let actual: i32 = gate_verdict_of(
                input["gateRunStatus"].as_i64().expect("status") as i32,
                input["controlsRan"].as_bool().expect("controls"),
                input["checksPassed"].as_bool().expect("checks"),
            );
            assert_eq!(
                expected["value"].as_i64(),
                Some(i64::from(actual))
            );
        }
        _other => panic!("unknown verdict operation {operation}"),
    }
}

/// Replay one verdict case,
/// answering whether it was handled.
pub fn replay(
    group: &str,
    operation: &str,
    input: &Value,
    expected: &Value,
) -> bool {
    if group != "verdict" {
        return false;
    }
    replay_verdict(input, expected, operation);
    return true;
}
