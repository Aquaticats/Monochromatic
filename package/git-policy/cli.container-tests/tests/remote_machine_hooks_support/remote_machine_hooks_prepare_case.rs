//! Replay one captured preparation case through the production hooks.

use super::remote_machine_hooks_document::{
    assert_hook_result,
    failure_value,
};
use super::remote_machine_hooks_fixture_runner::FixtureRunner;
use super::remote_machine_hooks_fixture_tree::{
    files_value,
    input_text,
    normalize_text,
    object_value,
    path_text,
    runner_calls_value,
    scratch_case,
    write_fixture_lock,
};
use git_policy_cli_container_tests::guest_options_backend::{
    guest_backend_of,
    kind_of,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::remote_machine_hooks_production::ProductionRemoteMachineHooks;
use git_policy_cli_container_tests::remote_machine_main::RemoteMachineHooks;
use serde_json::Value;
use std::fs;
use std::path::Path;

pub fn replay_prepare_case(
    input: &Value,
    expected: &Value,
    id: &str,
    lock_text: &str,
    repo_root_text: &str,
) {
    let scratch = scratch_case("prepare-");
    let case_dir: &Path = scratch.path();
    let log_dir = case_dir.join("logs");
    fs::create_dir_all(log_dir.as_path()).expect("log folder");
    let case_dir_text: String = path_text(case_dir);
    let log_dir_text: String = path_text(log_dir.as_path());
    let lock_path: String = write_fixture_lock(case_dir, lock_text);
    let kind = kind_of(input_text(input, "backendKind")).expect("known backend kind");
    let backend = guest_backend_of(kind);
    let chosen: GuestFacts = GuestFacts {
        name: input_text(input, "name").to_owned(),
        log_dir: log_dir_text.clone(),
    };
    let call_token: &str = input_text(input, "callToken");
    let mut runner: FixtureRunner = FixtureRunner::from_input_rules(input);
    let mut hooks: ProductionRemoteMachineHooks = ProductionRemoteMachineHooks::new();
    let mut stdout: String = String::new();
    let mut write = |text: &str| {
        stdout.push_str(text);
    };
    let result = hooks.prepare(
        &mut runner,
        &chosen,
        &backend,
        call_token,
        Some(lock_path.as_str()),
        &mut write,
    );
    let actual_outcome: Value = match &result {
        Ok(()) => object_value(vec![("kind", Value::String(String::from("ok")))]),
        Err(failure) => failure_value(failure, case_dir_text.as_str(), repo_root_text),
    };
    assert_hook_result(
        id,
        expected,
        actual_outcome,
        normalize_text(stdout.as_str(), case_dir_text.as_str(), repo_root_text),
        Value::Array(Vec::new()),
        runner_calls_value(&runner, case_dir_text.as_str(), repo_root_text),
        files_value(log_dir.as_path(), case_dir_text.as_str(), repo_root_text),
    );
}
