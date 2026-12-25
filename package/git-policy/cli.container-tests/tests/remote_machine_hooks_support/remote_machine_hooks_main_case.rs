//! Replay one captured main case with the production hooks bound.

use super::remote_machine_hooks_document::{
    assert_hook_result,
    failure_value,
};
use super::remote_machine_hooks_fixture_runner::FixtureRunner;
use super::remote_machine_hooks_fixture_tree::{
    files_value,
    input_string_list,
    input_text,
    normalize_text,
    object_value,
    path_text,
    runner_calls_value,
    scratch_case,
    write_fixture_lock,
};
use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;
use git_policy_cli_container_tests::remote_machine_hooks_production::ProductionRemoteMachineHooks;
use git_policy_cli_container_tests::remote_machine_main::main as run_main;
use git_policy_cli_container_tests::rented_commit_source::RentedCommitSource;
use serde_json::Value;
use std::fs;
use std::path::Path;

pub fn replay_main_case(
    input: &Value,
    expected: &Value,
    id: &str,
    lock_text: &str,
    repo_root_text: &str,
) {
    let scratch = scratch_case("main-");
    let case_dir: &Path = scratch.path();
    let log_dir = case_dir.join("logs");
    fs::create_dir_all(log_dir.as_path()).expect("log folder");
    let case_dir_text: String = path_text(case_dir);
    let log_dir_text: String = path_text(log_dir.as_path());
    let lock_path: String = write_fixture_lock(case_dir, lock_text);
    let argv: Vec<String> = input_string_list(input, "argv");
    let call_token: &str = input_text(input, "callToken");
    let source: RentedCommitSource = RentedCommitSource::Push {
        reason: input_text(input, "commitSourceReason").to_owned(),
    };
    let mut runner: FixtureRunner = FixtureRunner::from_input_rules(input);
    let mut hooks: ProductionRemoteMachineHooks =
        // The record holds the crates kept by hand when it was made, so they are handed in.
        ProductionRemoteMachineHooks::with_lock_path(Some(lock_path)).handing_in(CRATE_ENTRIES);
    let mut report_lines: Vec<String> = Vec::new();
    let mut report = |line: &str| {
        report_lines.push(line.to_owned());
    };
    let mut stdout: String = String::new();
    let mut write = |text: &str| {
        stdout.push_str(text);
    };
    let result = run_main(
        &mut runner,
        &mut hooks,
        argv.as_slice(),
        repo_root_text,
        Some(log_dir_text.as_str()),
        Some(call_token),
        Some(source),
        &mut report,
        &mut write,
    );
    let actual_outcome: Value = match &result {
        Ok(status) => object_value(vec![
            ("kind", Value::String(String::from("ok"))),
            ("status", Value::from(*status)),
        ]),
        Err(failure) => failure_value(failure, case_dir_text.as_str(), repo_root_text),
    };
    let stderr_lines: Value = Value::Array(
        report_lines
            .iter()
            .map(|line| {
                return Value::String(normalize_text(
                    line.as_str(),
                    case_dir_text.as_str(),
                    repo_root_text,
                ));
            })
            .collect(),
    );
    assert_hook_result(
        id,
        expected,
        actual_outcome,
        normalize_text(stdout.as_str(), case_dir_text.as_str(), repo_root_text),
        stderr_lines,
        runner_calls_value(&runner, case_dir_text.as_str(), repo_root_text),
        files_value(log_dir.as_path(), case_dir_text.as_str(), repo_root_text),
    );
}
