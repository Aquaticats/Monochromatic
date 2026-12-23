//! What:
//!  Captured Git command,
//!  dirty-tree refusal,
//!  unstaging,
//!  staging and commit case runners.
//! Why:
//!  Every case compares the exact normalized error or value
//!  and the exact recorded Git argument arrays and working folders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // git, refuseDirtyTree, refuseUncommittedPaths, unstagePaths, stageEveryPath, commitMove replay
//! ```

/// Import the Git command entry point.
use git_policy_cli_container_tests::source_move_apply_git_command::git;
/// Import the commit boundary helpers.
use git_policy_cli_container_tests::source_move_apply_commit::{
    commit_move,
    refuse_uncommitted_paths,
    unstage_paths,
};
/// Import the path and staging helpers.
use git_policy_cli_container_tests::source_move_apply_commit_paths::stage_every_path;
/// Import the narrow Git context.
use git_policy_cli_container_tests::source_move_apply_options::GitContext;
/// Import the plan record type.
use git_policy_cli_container_tests::source_move_apply_plan_types::ApplyPlan;
/// Import the dirty-tree refusal entry point.
use git_policy_cli_container_tests::source_move_apply_refuse_dirty_tree::refuse_dirty_tree;
/// Import JSON values.
use serde_json::Value;
/// Import owned path type.
use std::path::PathBuf;
/// Import borrowed path type.
use std::path::Path;

use super::source_move_apply_git_stand_in::ScriptedGit;
use super::source_move_apply_tree::string_field;
use super::source_move_apply_values::{
    compare,
    outcome_value,
    plan_of,
    string_list,
};

/// Build a test Git context whose repository root is the disposable root.
fn context_of(root: &Path) -> GitContext {
    return GitContext {
        repository_root: root.to_path_buf(),
        environment: None,
    };
}

/// Run one captured Git command case.
pub fn run_git_command_case(
    case_name: &str,
    request: &Value,
    expected: &Value,
    root: &Path,
) {
    let missing: bool = request["gitMissing"].as_bool().unwrap_or(false);
    let backend: ScriptedGit = ScriptedGit::from_input(request, missing);
    let context: GitContext = context_of(root);
    let args: Vec<String> = string_list(&request["args"]);
    let result = git(&context, args.as_slice(), &backend);
    let outcome = outcome_value(
        result.map(|found| return Some(Value::String(found))),
        backend.recorded_calls(),
        root,
    );
    compare(case_name, &outcome, expected);
}

/// Run one captured dirty-tree refusal case.
pub fn run_refuse_dirty_tree_case(
    case_name: &str,
    request: &Value,
    expected: &Value,
    root: &Path,
) {
    let missing: bool = request["gitMissing"].as_bool().unwrap_or(false);
    let backend: ScriptedGit = ScriptedGit::from_input(request, missing);
    let crate_root: PathBuf = root.join("package/git-policy/cli");
    let context: GitContext = context_of(root);
    let result = refuse_dirty_tree(
        crate_root.as_path(),
        &context,
        string_field(request, "sourceRoot"),
        &backend,
    );
    let outcome = outcome_value(
        result.map(|()| return None),
        backend.recorded_calls(),
        root,
    );
    compare(case_name, &outcome, expected);
}

/// Run one captured uncommitted-path refusal case.
pub fn run_refuse_uncommitted_case(
    case_name: &str,
    request: &Value,
    expected: &Value,
    root: &Path,
) {
    let missing: bool = request["gitMissing"].as_bool().unwrap_or(false);
    let backend: ScriptedGit = ScriptedGit::from_input(request, missing);
    let crate_root: PathBuf = root.join("package/git-policy/cli");
    let context: GitContext = context_of(root);
    let paths: Vec<String> = string_list(&request["paths"]);
    let result = refuse_uncommitted_paths(
        crate_root.as_path(),
        &context,
        paths.as_slice(),
        string_field(request, "startCommit"),
        &backend,
    );
    let outcome = outcome_value(
        result.map(|()| return None),
        backend.recorded_calls(),
        root,
    );
    compare(case_name, &outcome, expected);
}

/// Run one captured unstaging case.
pub fn run_unstage_case(
    case_name: &str,
    request: &Value,
    expected: &Value,
    root: &Path,
) {
    let backend: ScriptedGit = ScriptedGit::from_input(request, false);
    let crate_root: PathBuf = root.join("package/git-policy/cli");
    let context: GitContext = context_of(root);
    let written: Vec<String> = string_list(&request["written"]);
    let result = unstage_paths(
        crate_root.as_path(),
        &context,
        string_field(request, "startCommit"),
        written.as_slice(),
        &backend,
    );
    let outcome = outcome_value(
        result.map(|answer| {
            return Some(serde_json::to_value(&answer).expect("git answer serializes"));
        }),
        backend.recorded_calls(),
        root,
    );
    compare(case_name, &outcome, expected);
}

/// Run one captured staging case.
pub fn run_stage_case(
    case_name: &str,
    request: &Value,
    expected: &Value,
    root: &Path,
) {
    let backend: ScriptedGit = ScriptedGit::from_input(request, false);
    let crate_root: PathBuf = root.join("package/git-policy/cli");
    let context: GitContext = context_of(root);
    let plan: ApplyPlan = plan_of(request);
    let result = stage_every_path(crate_root.as_path(), &context, &plan, &backend);
    let outcome = outcome_value(
        result.map(|()| return None),
        backend.recorded_calls(),
        root,
    );
    compare(case_name, &outcome, expected);
}

/// Run one captured commit case.
pub fn run_commit_case(
    case_name: &str,
    request: &Value,
    expected: &Value,
    root: &Path,
) {
    let backend: ScriptedGit = ScriptedGit::from_input(request, false);
    let context: GitContext = context_of(root);
    let paths: Vec<String> = string_list(&request["paths"]);
    let message: Option<&str> = request["message"].as_str();
    let result = commit_move(&context, message, paths.as_slice(), &backend);
    let outcome = outcome_value(
        result.map(|hash| return Some(Value::String(hash))),
        backend.recorded_calls(),
        root,
    );
    compare(case_name, &outcome, expected);
}
