//! Replay of the step fixture group.

use git_policy_cli_container_tests::remote_verdict_step::{
    StepReport,
    seconds_rounded,
    stage_line_of,
};
use serde_json::Value;

fn text(
    value: &Value,
    key: &str,
) -> String {
    return value[key].as_str().expect("string field").to_string();
}

fn replay_step(
    input: &Value,
    expected: &Value,
    operation: &str,
) {
    match operation {
        "stageLineOf" => {
            let report_value: &Value = &input["report"];
            let report: StepReport = StepReport {
                name: text(report_value, "name"),
                seconds: report_value["seconds"].as_f64().expect("seconds"),
                status: report_value["status"].as_i64().expect("status") as i32,
            };
            assert_eq!(
                stage_line_of(&report),
                expected["value"].as_str().expect("line")
            );
        }
        "secondsRounded" => {
            let milliseconds: f64 = input["milliseconds"].as_f64().expect("milliseconds");
            let actual: f64 = seconds_rounded(milliseconds);
            let wanted: f64 = expected["value"].as_f64().expect("rounded");
            assert_eq!(actual, wanted);
        }
        _other => panic!("unknown step operation {operation}"),
    }
}

/// Replay one step case,
/// answering whether it was handled.
pub fn replay(
    group: &str,
    operation: &str,
    input: &Value,
    expected: &Value,
) -> bool {
    if group != "step" {
        return false;
    }
    replay_step(input, expected, operation);
    return true;
}
