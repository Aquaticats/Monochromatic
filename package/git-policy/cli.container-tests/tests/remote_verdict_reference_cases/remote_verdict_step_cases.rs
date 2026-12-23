//! Replay of the step fixture group.

use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
use git_policy_cli_container_tests::remote_verdict_step::{
    StepReport,
    seconds_rounded,
    stage_line_of,
    step_of,
};
use serde_json::Value;

use crate::remote_verdict_support::{
    RecordingConsole,
    strings,
};

fn text(value: &Value, key: &str) -> String {
    return value[key].as_str().expect("string field").to_string();
}

fn replay_step(input: &Value, expected: &Value, operation: &str) {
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
        "stepOf" => {
            let clock: Vec<i64> = input["clock"]
                .as_array()
                .expect("clock")
                .iter()
                .map(|entry| return entry.as_i64().expect("clock value"))
                .collect();
            let name: String = text(input, "name");
            let status_value: &Value = &input["status"];
            let mut console = RecordingConsole::new(clock, 0);
            let printed_expected: Vec<String> = strings(&expected["printed"]);
            if let Some(status_text) = status_value.as_str() {
                assert_eq!(status_text, "throw");
                let refused = step_of(
                    name.as_str(),
                    || return Err(RemoteVerdictError::plain("boom")),
                    &mut console,
                );
                let error: RemoteVerdictError = refused.expect_err("throw is returned");
                assert_eq!(expected["refused"].as_bool(), Some(true));
                assert_eq!(expected["errorName"].as_str(), Some(error.name()));
                assert_eq!(
                    expected["errorMessage"].as_str(),
                    Some(error.message())
                );
                assert_eq!(console.stdout, printed_expected);
                return;
            }
            let status: i32 = status_value.as_i64().expect("step status") as i32;
            let report: StepReport = step_of(
                name.as_str(),
                || return Ok(status),
                &mut console,
            )
            .expect("step returns");
            let wanted: &Value = &expected["report"];
            assert_eq!(report.name, text(wanted, "name"));
            assert_eq!(report.seconds, wanted["seconds"].as_f64().expect("seconds"));
            assert_eq!(
                i64::from(report.status),
                wanted["status"].as_i64().expect("status")
            );
            assert_eq!(console.stdout, printed_expected);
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
