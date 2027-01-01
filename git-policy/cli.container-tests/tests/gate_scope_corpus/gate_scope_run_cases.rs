//! Captured bounded-command runner cases for the gate scope port.

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::gate_scope_fixture_support::{
    NormalizeContext,
    case_name,
    fixture_cases,
    install_stand_in,
    normalize_text,
    normalize_value,
    prepare_base,
    read_fixture,
    scratch_dir,
    string_list,
};
use crate::gate_scope_json_support::{
    capture_json,
    object,
    text,
};

use git_policy_cli_container_tests::gate_scope_run::{
    GateCommandInput,
    run_gate_command,
    run_gate_command_or_throw,
    step_name_of,
};
use serde_json::Value;

fn runner_environment(fake_bin: &std::path::Path) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(
        String::from("PATH"),
        format!("{}:/usr/bin:/bin", fake_bin.to_string_lossy()),
    );
    return environment;
}

#[test]
fn run_fixture_cases_match() {
    let fixture: Value = read_fixture("run.json");
    let scratch = scratch_dir("run-command");
    prepare_base(scratch.path());
    let fake_bin: PathBuf = scratch.path().join("fake-bin");
    let _stand_in: PathBuf = install_stand_in(fake_bin.as_path(), "gate-scope-stand-in");
    let environment: BTreeMap<String, String> = runner_environment(fake_bin.as_path());
    for case in fixture_cases(&fixture) {
        let name: &str = case_name(case);
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let program: String = input["program"].as_str().expect("program").to_string();
        let arguments: Vec<String> = string_list(&input["args"]);
        let deadline: u64 = input["deadlineMilliseconds"].as_u64().unwrap_or(60_000);
        match case["operation"].as_str().expect("operation is text") {
            "run-gate-command" => {
                let started = std::time::Instant::now();
                let outcome = run_gate_command(GateCommandInput {
                    program: program.as_str(),
                    args: arguments.as_slice(),
                    deadline_milliseconds: deadline,
                    environment: Some(&environment),
                    working_directory: None,
                });
                if name == "accepted-run-command-timeout" {
                    assert!(
                        started.elapsed() < std::time::Duration::from_secs(30),
                        "{name}: the command past its deadline is stopped promptly"
                    );
                }
                let mut value = serde_json::to_value(&outcome).expect("outcome serializes");
                let mut context = NormalizeContext::root(scratch.path());
                context.stamp = false;
                context.start_error = true;
                if let Some(problem) = outcome.problem.as_deref()
                    && input["normalizeStartError"].as_bool() == Some(true)
                {
                    assert!(!problem.is_empty(), "{name}");
                    if name == "rejected-run-command-missing-program" {
                        assert!(
                            problem.contains("No such file or directory"),
                            "{name}: the start error names the missing program: {problem}"
                        );
                    }
                    value["problem"] = text("<start-error>");
                }
                let actual = object(vec![("outcome", value)]);
                assert_eq!(expected, &normalize_value(&actual, &context), "{name}");
            }
            "run-gate-command-or-throw" => {
                let result = run_gate_command_or_throw(GateCommandInput {
                    program: program.as_str(),
                    args: arguments.as_slice(),
                    deadline_milliseconds: deadline,
                    environment: Some(&environment),
                    working_directory: None,
                });
                let actual: Value = match result {
                    Ok(outcome) => capture_json(Ok(object(vec![
                        ("status", Value::from(outcome.status)),
                        ("stdout", text(outcome.stdout.as_str())),
                        ("stderr", text(outcome.stderr.as_str())),
                    ]))),
                    Err(error) => {
                        let message: String =
                            if input["normalizeStartError"].as_bool() == Some(true) {
                                let mut context = NormalizeContext::root(scratch.path());
                                context.stamp = false;
                                context.start_error = true;
                                normalize_text(error.message(), &context)
                            } else {
                                error.message().to_string()
                            };
                        capture_json(Err(
                            git_policy_cli_container_tests::gate_verdict_error::NativeGateError::new(
                                message,
                            ),
                        ))
                    }
                };
                assert_eq!(expected, &actual, "{name}");
            }
            "step-name-of" => {
                let step: String = step_name_of(program.as_str(), arguments.as_slice());
                assert_eq!(expected["step"], text(step.as_str()), "{name}");
            }
            other => panic!("run fixture operation {other} is unknown"),
        }
    }
}

#[test]
fn output_past_the_capture_limit_is_reported_as_a_problem() {
    let scratch = scratch_dir("run-overflow");
    prepare_base(scratch.path());
    let fake_bin: PathBuf = scratch.path().join("fake-bin");
    let _stand_in: PathBuf = install_stand_in(fake_bin.as_path(), "gate-scope-stand-in");
    let environment: BTreeMap<String, String> = runner_environment(fake_bin.as_path());
    let arguments: Vec<String> = vec![String::from("mode"), String::from("overflow")];
    let outcome = run_gate_command(GateCommandInput {
        program: "gate-scope-stand-in",
        args: arguments.as_slice(),
        deadline_milliseconds: 30_000,
        environment: Some(&environment),
        working_directory: None,
    });
    assert_eq!(outcome.status, -1);
    assert!(!outcome.timed_out);
    assert_eq!(
        outcome.problem.as_deref(),
        Some("stdout maxBuffer length exceeded")
    );
}
