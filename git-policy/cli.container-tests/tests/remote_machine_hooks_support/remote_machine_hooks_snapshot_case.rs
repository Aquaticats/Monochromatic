//! Replay one captured worktree snapshot case through the production hooks.

use super::remote_machine_hooks_document::{
    assert_hook_result,
    failure_value,
};
use super::remote_machine_hooks_fixture_runner::FixtureRunner;
use super::remote_machine_hooks_fixture_tree::{
    files_value,
    input_text,
    object_value,
    path_text,
    runner_calls_value,
    scratch_case,
};
use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;
use git_policy_cli_container_tests::guest_options_backend::{
    guest_backend_of,
    kind_of,
};
use git_policy_cli_container_tests::guest_options_guest_facts::GuestFacts;
use git_policy_cli_container_tests::remote_machine_hooks_production::ProductionRemoteMachineHooks;
use git_policy_cli_container_tests::remote_machine_main::RemoteMachineHooks;
use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

pub fn replay_snapshot_case(
    input: &Value,
    expected: &Value,
    id: &str,
    repo_root_text: &str,
) {
    let scratch = scratch_case("snapshot-");
    let case_dir: &Path = scratch.path();
    let log_dir = case_dir.join("logs");
    fs::create_dir_all(log_dir.as_path()).expect("log folder");
    let case_dir_text: String = path_text(case_dir);
    let log_dir_text: String = path_text(log_dir.as_path());
    let root: PathBuf = if input_text(input, "rootKind") == "repo" {
        PathBuf::from(repo_root_text)
    } else {
        let worktree = case_dir.join("worktree");
        fs::create_dir_all(worktree.as_path()).expect("worktree folder");
        worktree
    };
    let root_text: String = path_text(root.as_path());
    let kind = kind_of(input_text(input, "backendWord")).expect("known backend kind");
    let backend = guest_backend_of(kind);
    let chosen: GuestFacts = GuestFacts {
        name: input_text(input, "name").to_owned(),
        log_dir: log_dir_text.clone(),
    };
    let mut runner: FixtureRunner = FixtureRunner::from_input_rules(input);
    // The record holds the crates kept by hand when it was made, so they are handed in.
    let mut hooks: ProductionRemoteMachineHooks =
        ProductionRemoteMachineHooks::new().handing_in(CRATE_ENTRIES);
    let result = hooks.push_worktree_snapshot(&mut runner, &chosen, &backend, root_text.as_str());
    let actual_outcome: Value = match &result {
        Ok(()) => object_value(vec![("kind", Value::String(String::from("ok")))]),
        Err(failure) => failure_value(failure, case_dir_text.as_str(), repo_root_text),
    };
    assert_hook_result(
        id,
        expected,
        actual_outcome,
        String::new(),
        Value::Array(Vec::new()),
        runner_calls_value(&runner, case_dir_text.as_str(), repo_root_text),
        files_value(log_dir.as_path(), case_dir_text.as_str(), repo_root_text),
    );
}
