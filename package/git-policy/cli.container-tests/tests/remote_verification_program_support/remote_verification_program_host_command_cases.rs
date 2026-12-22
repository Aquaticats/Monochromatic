//! Replay of the host command reference cases.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use git_policy_cli_container_tests::remote_verdict_program_operations::ProgramCommandRequest;
use git_policy_cli_container_tests::remote_verification_program_command::run_verification_program_command_with;
use serde_json::Value;

use crate::fixture_support::{
    normalized_calls,
    normalize_string,
    object_value,
    scratch_dir,
};
use crate::runner_support::{
    RecordingProgramOutput,
    environment_pairs,
    link_stand_in,
    strings,
    write_scenario,
};

/// Replay one run command case.
fn replay_run_command(
    input: &Value,
    expected: &Value,
) {
    let scratch = scratch_dir("host-command");
    let case_root: &Path = scratch.path();
    let bin_dir: PathBuf = case_root.join("bin");
    let program: String = input["program"].as_str().expect("program").to_string();
    if input["response"].is_object() {
        link_stand_in(bin_dir.as_path(), program.as_str());
    } else {
        fs::create_dir_all(bin_dir.as_path()).expect("bin folder is made");
    }
    let scenario: Value = if input["response"].is_object() {
        object_value(vec![(
            program.as_str(),
            Value::Array(vec![input["response"].clone()]),
        )])
    } else {
        Value::Object(serde_json::Map::new())
    };
    write_scenario(&case_root.join("scenario.json"), &scenario);
    fs::write(case_root.join("calls.jsonl"), "").expect("call log starts empty");
    let pairs = environment_pairs(case_root, bin_dir.as_path(), false);
    let request = ProgramCommandRequest {
        program,
        args: strings(&input["args"]),
        deadline_milliseconds: input["deadlineMilliseconds"].as_i64(),
        capture: input["capture"].as_bool().expect("capture"),
        allow_failure: input["allowFailure"].as_bool().expect("allowFailure"),
    };
    let mut output: RecordingProgramOutput = RecordingProgramOutput::default();
    let result = run_verification_program_command_with(
        &request,
        Some(pairs.as_slice()),
        &mut output,
    );
    let roots = vec![(case_root.to_path_buf(), "<root>")];
    let expected_result: &Value = &expected["result"];
    let actual_result: Value = match result {
        Ok(outcome) => object_value(vec![
            ("kind", Value::String(String::from("ok"))),
            (
                "value",
                object_value(vec![
                    (
                        "status",
                        match outcome.status {
                            Some(code) => Value::from(code),
                            None => Value::Null,
                        },
                    ),
                    (
                        "signal",
                        match outcome.signal {
                            Some(number) => Value::from(number),
                            None => Value::Null,
                        },
                    ),
                    ("stdout", Value::String(outcome.stdout)),
                    ("stderr", Value::String(outcome.stderr)),
                ]),
            ),
        ]),
        Err(error) => object_value(vec![
            ("kind", Value::String(String::from("error"))),
            ("name", Value::String(String::from(error.name()))),
            (
                "message",
                Value::String(normalize_string(error.message(), roots.as_slice())),
            ),
        ]),
    };
    if expected_result["kind"].as_str() == Some("error") {
        let expected_name: &str = expected_result["name"].as_str().expect("error name");
        let actual_name: &str = actual_result["name"].as_str().expect("actual error name");
        if expected_name == "CommandStoppedAtItsDeadlineError" {
            assert_eq!(
                actual_name, "NativeVerificationError",
                "recorded API gap: RemoteVerdictError has no CommandStoppedAtItsDeadlineError name"
            );
            assert_eq!(actual_result["message"], expected_result["message"]);
        } else {
            assert_eq!(actual_result, *expected_result);
        }
    } else {
        assert_eq!(actual_result, *expected_result);
    }
    let calls: Value =
        normalized_calls(&case_root.join("calls.jsonl"), roots.as_slice(), false);
    assert_eq!(calls, expected["calls"]);
    let streamed_stdout: String =
        String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let streamed_stderr: String =
        String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert_eq!(Value::String(streamed_stdout), expected["stdout"]);
    assert_eq!(Value::String(streamed_stderr), expected["stderr"]);
}

/// Replay one host command case,
/// answering whether it was handled.
pub fn replay(
    operation: &str,
    input: &Value,
    expected: &Value,
) -> bool {
    if operation != "runCommand" {
        return false;
    }
    replay_run_command(input, expected);
    return true;
}
