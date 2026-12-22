//! Test-only replay of captured sweep and runner command cases.

use crate::source_move_sweep_support_command_run::normalized;
use crate::source_move_sweep_support_command_run::run_file_case;
use crate::source_move_sweep_support_command_run::run_folder_case;
use crate::source_move_sweep_support_command_run::run_sweep_case;
use crate::source_move_sweep_support_fixture::fixture_root;
use crate::source_move_sweep_support_fixture::materialize_command_fixture;
use crate::source_move_sweep_support_fixture::read_json;
use crate::source_move_sweep_support_report::TestMoveReport;
use crate::source_move_sweep_support_report_parse::parse_move_report;
use crate::source_move_sweep_support_tree_snapshot::snapshot_tree;
use git_policy_cli_container_tests::source_move_sweep_failure::SweepFailure;
use git_policy_cli_container_tests::source_move_sweep_file_runner::RunnerOutcome;
use serde_json::Value;

pub fn assert_command_case(case_name: &str) {
    let case_root = fixture_root().join("cases").join(case_name);
    let case: Value = read_json(&case_root.join("case.json"));
    let temp = materialize_command_fixture(case_name, &case);
    let before_tree = snapshot_tree(temp.path());
    let command: &str = case
        .get("command")
        .and_then(Value::as_str)
        .unwrap_or("sweep");
    let outcome: Result<RunnerOutcome, SweepFailure> = match command {
        "sweep" => run_sweep_case(&case, temp.path()),
        "source-file" => run_file_case(&case, temp.path()),
        "source-folder" => run_folder_case(&case, temp.path()),
        _other => panic!("unknown command {command}"),
    };
    let resolved: RunnerOutcome = outcome.unwrap_or_else(|error| {
        return RunnerOutcome {
            status: 1,
            stdout: String::new(),
            stderr: format!("unexpected propagated failure: {}", error.message()),
        };
    });
    let expected: &Value = case.get("expected").unwrap_or(&Value::Null);
    let expected_status: i64 = expected
        .get("status")
        .and_then(Value::as_i64)
        .unwrap_or(0);
    let expected_stdout: &str = expected
        .get("stdout")
        .and_then(Value::as_str)
        .unwrap_or("");
    let expected_stderr: &str = expected
        .get("stderr")
        .and_then(Value::as_str)
        .unwrap_or("");
    assert_eq!(
        i64::from(resolved.status),
        expected_status,
        "command case {case_name} status\nstdout: {}\nstderr: {}",
        resolved.stdout,
        resolved.stderr
    );
    assert_eq!(
        normalized(resolved.stdout.as_str(), temp.path()),
        expected_stdout,
        "command case {case_name} standard output"
    );
    assert_eq!(
        normalized(resolved.stderr.as_str(), temp.path()),
        expected_stderr,
        "command case {case_name} standard error"
    );
    assert_eq!(
        snapshot_tree(temp.path()),
        before_tree,
        "command case {case_name} left the fixture tree unchanged"
    );
}

/// Parse one captured command case's layout and return it for folder-report tests.
pub fn folder_report_of(case_name: &str) -> Option<TestMoveReport> {
    let case_root = fixture_root().join("cases").join(case_name);
    let case: Value = read_json(&case_root.join("case.json"));
    let script: &Value = case.get("script")?;
    let result: &Value = script.get("folderResult")?;
    if result.get("kind").and_then(Value::as_str) != Some("report") {
        return None;
    }
    return Some(parse_move_report(
        result.get("report").unwrap_or(&Value::Null),
    ));
}
