//! What:
//!  Replays the captured gate command runner fixtures through the native helper.
//! Why:
//!  The corpus freezes stdout,
//!  nonzero status,
//!  deadline,
//!  missing program,
//!  signal,
//!  working directory,
//!  environment and capture-limit outcomes and refusal sentences.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(await runGateCommand(case.input)).toEqual(case.expected);
//! ```

use super::gate_child_fixture_support::assert_runtime_tail;
use super::gate_child_fixture_support::helper_program;
use super::gate_child_fixture_support::materialize_root;
use super::gate_child_fixture_support::normalize_root;
use super::gate_child_fixture_support::object_value;
use super::gate_child_fixture_support::read_fixture;
use super::gate_child_fixture_support::scratch_dir;
use git_policy_cli_container_tests::gate_child_command_runner::GateChildCommandOutcome;
use git_policy_cli_container_tests::gate_child_command_runner::GateChildCommandRequest;
use git_policy_cli_container_tests::gate_child_command_runner::run_gate_command;
use git_policy_cli_container_tests::gate_child_command_runner::run_gate_command_or_throw;
use git_policy_cli_container_tests::gate_child_command_runner::step_name_of;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// Build the helper PATH for one disposable directory.
fn path_with_helper(bin_dir: &Path) -> String {
    let existing: String = std::env::var("PATH").unwrap_or_default();
    if existing.is_empty() {
        return bin_dir.to_string_lossy().into_owned();
    }
    return format!("{}:{existing}", bin_dir.display());
}

/// Place one helper link named gate-child-test-program in a disposable directory.
fn install_helper(bin_dir: &Path) {
    fs::create_dir_all(bin_dir).expect("helper bin directory exists");
    let link: PathBuf = bin_dir.join("gate-child-test-program");
    if !link.exists() {
        std::os::unix::fs::symlink(helper_program(), link.as_path())
            .expect("helper program link is made");
    }
}

/// Build the environment that tells the helper its captured scenario.
fn helper_environment(
    bin_dir: &Path,
    scenario: &str,
    marker: Option<&str>,
) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(String::from("PATH"), path_with_helper(bin_dir));
    environment.insert(
        String::from("GATE_CHILD_SCENARIO"),
        scenario.to_owned(),
    );
    if let Some(value) = marker {
        environment.insert(String::from("GATE_CHILD_MARKER"), value.to_owned());
    }
    return environment;
}

/// Build one request from a command-runner case,
/// materializing its working directory.
fn request_for_case(
    case: &Value,
    root: &Path,
    bin_dir: &Path,
) -> GateChildCommandRequest {
    let input: &Value = &case["input"];
    let scenario: &str = input["scenario"].as_str().expect("scenario");
    let program: String = input["program"].as_str().expect("program").to_owned();
    let args: Vec<String> = if program.starts_with("/nonexistent/") {
        Vec::new()
    } else {
        vec![String::from("-e"), scenario.to_owned()]
    };
    let marker: Option<String> = input
        .get("environmentMarker")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let environment: BTreeMap<String, String> =
        helper_environment(bin_dir, scenario, marker.as_deref());
    let working_directory: Option<PathBuf> = input
        .get("workingDirectory")
        .and_then(Value::as_str)
        .map(|text| {
            let path: PathBuf = PathBuf::from(materialize_root(text, root));
            fs::create_dir_all(path.as_path()).expect("case working directory is made");
            return path;
        });
    return GateChildCommandRequest {
        program,
        args,
        deadline_milliseconds: input["deadlineMilliseconds"]
            .as_u64()
            .expect("deadline milliseconds"),
        environment: Some(environment),
        working_directory,
    };
}

/// Serialize one command outcome,
/// checking the repeated-char and signal placeholders.
fn outcome_value(
    outcome: &GateChildCommandOutcome,
    expected: &Value,
    root: &Path,
) -> Value {
    let stdout_expected: &Value = &expected["stdout"];
    let stdout_value: Value = match stdout_expected.as_object() {
        Some(object) => {
            let character: String = object["repeatedChar"]
                .as_str()
                .expect("repeated char")
                .to_owned();
            let length: usize = usize::try_from(object["length"].as_u64().expect("length"))
                .expect("length fits usize");
            let all_same: bool = outcome.stdout.len() == length
                && outcome
                    .stdout
                    .chars()
                    .all(|found| return found.to_string() == character);
            assert_eq!(all_same, object["allSame"].as_bool().expect("allSame"), "stdout content");
            assert_eq!(outcome.stdout.len(), length, "stdout length");
            stdout_expected.clone()
        }
        None => Value::String(normalize_root(outcome.stdout.as_str(), root)),
    };
    let mut outcome_map = serde_json::Map::new();
    outcome_map.insert(
        String::from("status"),
        Value::from(outcome.status),
    );
    outcome_map.insert(String::from("stdout"), stdout_value);
    outcome_map.insert(
        String::from("stderr"),
        Value::String(normalize_root(outcome.stderr.as_str(), root)),
    );
    outcome_map.insert(
        String::from("timedOut"),
        Value::Bool(outcome.timed_out),
    );
    if let Some(problem) = outcome.problem.as_deref() {
        let expected_problem: Option<&str> = expected.get("problem").and_then(Value::as_str);
        let value: String = match expected_problem {
            Some("<signal-command-failed>") => {
                assert!(
                    problem.starts_with("Command failed:"),
                    "signal problem {problem:?} must start with Command failed:"
                );
                String::from("<signal-command-failed>")
            }
            _ => problem.to_owned(),
        };
        outcome_map.insert(String::from("problem"), Value::String(value));
    } else {
        assert!(
            expected.get("problem").is_none(),
            "unexpected expected problem for outcome"
        );
    }
    return Value::Object(outcome_map);
}

#[test]
fn step_name_fixture_cases_match() {
    let fixture: Value = read_fixture("command-runner.json");
    let cases: &Vec<Value> = fixture["stepNameCases"]
        .as_array()
        .expect("step name cases");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let program: &str = case["input"]["program"].as_str().expect("program");
        let args: Vec<String> = super::gate_child_fixture_support::strings(&case["input"]["args"]);
        let actual: Value = Value::String(step_name_of(program, args.as_slice()));
        assert_eq!(actual, case["expected"], "step name case {name}");
    }
}

#[tokio::test]
async fn command_runner_fixture_cases_match() {
    let fixture: Value = read_fixture("command-runner.json");
    let cases: &Vec<Value> = fixture["commandCases"]
        .as_array()
        .expect("command cases");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let tree = scratch_dir("command-case-");
        let bin_dir: PathBuf = tree.path().join("bin");
        install_helper(bin_dir.as_path());
        let request: GateChildCommandRequest =
            request_for_case(case, tree.path(), bin_dir.as_path());
        let outcome: GateChildCommandOutcome = run_gate_command(request).await;
        let expected: &Value = &case["expected"];
        assert_eq!(expected["ok"].as_bool(), Some(true), "command case {name} ok");
        let actual_outcome: Value = outcome_value(&outcome, &expected["outcome"], tree.path());
        let actual: Value = object_value(vec![
            ("ok", Value::Bool(true)),
            ("outcome", actual_outcome),
        ]);
        assert_eq!(actual, *expected, "command case {name}");
    }
}

#[tokio::test]
async fn command_throw_fixture_cases_match() {
    let fixture: Value = read_fixture("command-runner.json");
    let cases: &Vec<Value> = fixture["throwCases"]
        .as_array()
        .expect("throw cases");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let tree = scratch_dir("command-throw-");
        let bin_dir: PathBuf = tree.path().join("bin");
        install_helper(bin_dir.as_path());
        let request: GateChildCommandRequest =
            request_for_case(case, tree.path(), bin_dir.as_path());
        let expected: &Value = &case["expected"];
        let actual: Value = match run_gate_command_or_throw(request).await {
            Ok(outcome) => object_value(vec![
                ("ok", Value::Bool(true)),
                (
                    "outcome",
                    outcome_value(&outcome, &expected["outcome"], tree.path()),
                ),
            ]),
            Err(error) => object_value(vec![
                ("ok", Value::Bool(false)),
                (
                    "error",
                    object_value(vec![
                        ("name", Value::String(error.name().to_owned())),
                        ("message", Value::String(error.message().to_owned())),
                    ]),
                ),
            ]),
        };
        if expected["ok"].as_bool() == Some(false) {
            assert_eq!(actual["ok"], expected["ok"], "throw case {name} ok");
            assert_eq!(
                actual["error"]["name"], expected["error"]["name"],
                "throw case {name} error name"
            );
            let actual_message: &str = actual["error"]["message"]
                .as_str()
                .expect("actual message");
            let expected_message: &str = expected["error"]["message"]
                .as_str()
                .expect("expected message");
            assert_runtime_tail(actual_message, expected_message);
        } else {
            assert_eq!(actual, *expected, "throw case {name}");
        }
    }
}
