//! Command-level tests for the captured sidecar check entry point cases.

use monochromatic_empty_home as _;

mod sidecar_command_fixture_support;

use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use serde_json::Value;
use sidecar_command_fixture_support::{
    normalize_text, normalized_roots, prepare_fixture, read_fixture_json, read_invocations,
};
use std::path::Path;
use std::process::Command;
use std::time::Duration;

const FIXTURE_COMMAND_BOUND: Duration = Duration::from_secs(60);

struct ProgramOutcome {
    exit_code: i32,
    stdout: String,
    stderr: String,
}

fn run_program(
    program: &str,
    arguments: &[&str],
    current_dir: &Path,
    environment: &[(&str, String)],
) -> ProgramOutcome {
    let mut command = Command::new(program);
    command.args(arguments);
    command.current_dir(current_dir);
    command.env_clear();
    for (name, value) in environment {
        command.env(name, value);
    }
    let output = output_of_within_bound(&mut command, FIXTURE_COMMAND_BOUND)
        .expect("fixture command finishes within its bound");
    let exit_code: i32 = match output.status.code() {
        Some(code) => code,
        None => {
            panic!("fixture command ended by a signal instead of an exit code");
        }
    };
    return ProgramOutcome {
        exit_code,
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    };
}

fn binary_of(program: &str) -> &'static str {
    match program {
        "locks" => {
            return env!("CARGO_BIN_EXE_check_sidecar_locks");
        }
        "builds" => {
            return env!("CARGO_BIN_EXE_check_sidecar_builds");
        }
        other => {
            panic!("unknown sidecar check program {other}");
        }
    }
}

fn run_command_case(
    case: &Value,
    explicit_package_directory: bool,
) {
    let id: &str = case.get("id").and_then(Value::as_str).expect("case id");
    let program: &str = case
        .get("program")
        .and_then(Value::as_str)
        .expect("case program");
    let tree: &str = case.get("tree").and_then(Value::as_str).expect("case tree");
    let cargo: &str = case
        .get("cargo")
        .and_then(Value::as_str)
        .expect("case cargo selection");
    let plan = case.get("plan").expect("case plan");
    let expected = case.get("expected").expect("case expected");
    let fixture = prepare_fixture(tree, plan);
    let roots = normalized_roots(fixture.root.as_path());
    let path_value: String = match cargo {
        "standin" => return_path_of_parent(fixture.standin_path.as_path()),
        "missing" => fixture
            .root
            .join("empty-bin")
            .to_string_lossy()
            .into_owned(),
        other => {
            panic!("unknown cargo selection {other} in case {id}");
        }
    };
    let environment: Vec<(&str, String)> = vec![
        ("PATH", path_value),
        (
            "SIDECAR_COMMAND_STANDIN_PLAN",
            fixture
                .standin_path
                .parent()
                .expect("stand-in path has a parent")
                .join("plan.json")
                .to_string_lossy()
                .into_owned(),
        ),
        (
            "SIDECAR_COMMAND_STANDIN_RECORD",
            fixture.record_dir.to_string_lossy().into_owned(),
        ),
    ];
    let package_directory = fixture.root.join("package/git-policy/cli");
    let owned_arguments: Vec<String> = if explicit_package_directory {
        vec![
            "--package-directory".to_string(),
            package_directory.to_string_lossy().into_owned(),
        ]
    } else {
        Vec::new()
    };
    let argument_refs: Vec<&str> = owned_arguments.iter().map(String::as_str).collect();
    let current_directory: std::path::PathBuf = if explicit_package_directory {
        fixture.root.clone()
    } else {
        package_directory.clone()
    };
    let outcome = run_program(
        binary_of(program),
        argument_refs.as_slice(),
        current_directory.as_path(),
        environment.as_slice(),
    );
    let expected_exit: i64 = expected
        .get("exitCode")
        .and_then(Value::as_i64)
        .expect("expected exit code");
    let expected_stdout: &str = expected
        .get("stdout")
        .and_then(Value::as_str)
        .expect("expected stdout");
    let expected_stderr: &str = expected
        .get("stderr")
        .and_then(Value::as_str)
        .expect("expected stderr");
    assert_eq!(i64::from(outcome.exit_code), expected_exit, "{id}");
    assert_eq!(
        normalize_text(outcome.stdout.as_str(), roots.as_slice()),
        expected_stdout,
        "{id}"
    );
    assert_eq!(
        normalize_text(outcome.stderr.as_str(), roots.as_slice()),
        expected_stderr,
        "{id}"
    );
    assert_eq!(
        read_invocations(fixture.record_dir.as_path(), roots.as_slice()),
        *expected.get("invocations").expect("expected invocations"),
        "{id}"
    );
}

fn return_path_of_parent(path: &std::path::Path) -> String {
    return path
        .parent()
        .expect("stand-in path has a parent")
        .to_string_lossy()
        .into_owned();
}

#[test]
fn command_cases_match_the_captured_entry_point_behavior() {
    let fixture: Value = read_fixture_json("command-cases.json");
    let Some(cases) = fixture.get("cases").and_then(Value::as_array) else {
        panic!("fixture holds a cases array");
    };
    let mut seen: usize = 0;
    for case in cases {
        seen += 1;
        run_command_case(case, false);
    }
    assert!(seen > 0, "captured command cases ran");
}

#[test]
fn explicit_package_directory_option_checks_the_same_fixture() {
    let fixture: Value = read_fixture_json("command-cases.json");
    let Some(cases) = fixture.get("cases").and_then(Value::as_array) else {
        panic!("fixture holds a cases array");
    };
    let Some(case) = cases.iter().find(|candidate| -> bool {
        return candidate.get("id").and_then(Value::as_str)
            == Some("locks-one-sidecar-stale-lock-reports-stale-packages");
    }) else {
        panic!("captured stale lock case exists");
    };
    run_command_case(case, true);
}
