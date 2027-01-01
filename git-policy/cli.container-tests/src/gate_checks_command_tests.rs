//! Sidecar controls for the captured gate command cases and inert command runs.

use serde_json::Value;

use crate::gate_checks_command::{
    DefaultGateCommandLayer,
    GateCommandLayer,
    GateCommandOutcome,
    GateCommandRequest,
    outcome_or_refusal,
    run_gate_command,
    run_gate_command_or_throw,
    step_name_of,
};
use crate::gate_checks_fixture_support::{
    read_fixture_json,
    string_list,
};

/// Read one fixture command case by name.
fn case_by_name<'a>(
    fixture: &'a Value,
    name: &str,
) -> &'a Value {
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases are a list");
    return cases
        .iter()
        .find(|entry| return entry["name"].as_str() == Some(name))
        .expect("case exists");
}

#[test]
fn step_names_match_the_fixture() {
    let fixture: Value = read_fixture_json("command.json");
    for name in ["step-name", "step-name-no-args"] {
        let case: &Value = case_by_name(&fixture, name);
        let input: &Value = &case["input"];
        let args: Vec<String> = string_list(&input["args"]);
        let actual: String = step_name_of(
            input["program"].as_str().expect("program is a string"),
            args.as_slice(),
        );
        assert_eq!(
            actual,
            case["output"].as_str().expect("step output is a string"),
            "{name}"
        );
    }
}

#[test]
fn outcome_refusals_match_the_captured_sentences() {
    let fixture: Value = read_fixture_json("command.json");
    // A zero exit is returned unchanged.
    let success_case: &Value = case_by_name(&fixture, "accepted-command-success");
    let success_value: &Value = &success_case["outcome"]["value"];
    let success_outcome = GateCommandOutcome {
        status: success_value["status"].as_i64().expect("status") as i32,
        stdout: success_value["stdout"]
            .as_str()
            .expect("stdout")
            .to_string(),
        stderr: success_value["stderr"]
            .as_str()
            .expect("stderr")
            .to_string(),
        timed_out: success_value["timedOut"].as_bool().expect("timedOut"),
        problem: None,
    };
    let answered: GateCommandOutcome =
        outcome_or_refusal("node -e", 10_000, success_outcome.clone())
            .expect("zero exit is accepted");
    assert_eq!(answered, success_outcome);
    // A nonzero exit quotes the trimmed last lines of stderr then stdout.
    let nonzero_case: &Value = case_by_name(&fixture, "rejected-command-or-throw-nonzero");
    let nonzero_outcome = GateCommandOutcome {
        status: 3,
        stdout: String::from("out\n"),
        stderr: String::from("bad\n"),
        timed_out: false,
        problem: None,
    };
    let nonzero_error: crate::gate_verdict_error::NativeGateError =
        outcome_or_refusal("node -e", 10_000, nonzero_outcome).expect_err("nonzero exit refuses");
    assert_eq!(
        nonzero_error.message(),
        nonzero_case["outcome"]["error"]["message"]
            .as_str()
            .expect("error message is a string")
    );
    // A deadline names the bound and says nothing was told.
    let timeout_case: &Value = case_by_name(&fixture, "rejected-command-timeout");
    let timeout_outcome = GateCommandOutcome {
        status: -1,
        stdout: String::new(),
        stderr: String::new(),
        timed_out: true,
        problem: None,
    };
    let timeout_error =
        outcome_or_refusal("node -e", 50, timeout_outcome).expect_err("timed out command refuses");
    assert_eq!(
        timeout_error.message(),
        timeout_case["outcome"]["orThrow"]["error"]["message"]
            .as_str()
            .expect("error message is a string")
    );
    // A missing program quotes its start problem after the stable prefix.
    let missing_case: &Value = case_by_name(&fixture, "rejected-command-missing-program");
    let missing_outcome = GateCommandOutcome {
        status: -1,
        stdout: String::new(),
        stderr: String::new(),
        timed_out: false,
        problem: Some(String::from("spawn fixture ENOENT")),
    };
    let missing_error = outcome_or_refusal(
        "definitely-no-such-program-gate-checks-fixture",
        10_000,
        missing_outcome,
    )
    .expect_err("missing program refuses");
    let expected_missing: &str = missing_case["outcome"]["orThrow"]["error"]["message"]
        .as_str()
        .expect("error message is a string");
    let prefix: &str = expected_missing
        .split("<spawn-error>")
        .next()
        .expect("prefix is present");
    assert!(
        missing_error.message().starts_with(prefix),
        "message {:?} starts with {prefix:?}",
        missing_error.message()
    );
    assert!(missing_error.message().len() > prefix.len());
}

#[test]
fn default_layer_runs_inert_programs_and_reports_a_missing_one() {
    let layer = DefaultGateCommandLayer;
    let no_args: Vec<String> = Vec::new();
    let true_request = GateCommandRequest {
        program: "true",
        args: no_args.as_slice(),
        deadline_milliseconds: 5_000,
        environment: None,
        working_directory: None,
    };
    let true_outcome: GateCommandOutcome = layer.run(&true_request);
    assert_eq!(true_outcome.status, 0);
    assert!(!true_outcome.timed_out);
    assert!(true_outcome.problem.is_none());
    let false_request = GateCommandRequest {
        program: "false",
        args: no_args.as_slice(),
        deadline_milliseconds: 5_000,
        environment: None,
        working_directory: None,
    };
    assert_eq!(run_gate_command(&false_request).status, 1);
    let missing_request = GateCommandRequest {
        program: "definitely-no-such-program-gate-checks-fixture",
        args: no_args.as_slice(),
        deadline_milliseconds: 5_000,
        environment: None,
        working_directory: None,
    };
    let missing_outcome: GateCommandOutcome = run_gate_command(&missing_request);
    assert_eq!(missing_outcome.status, -1);
    assert!(missing_outcome.problem.is_some());
    assert!(run_gate_command_or_throw(&missing_request).is_err());
}
