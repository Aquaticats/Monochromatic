//! What:
//!  Captured plan application,
//!  undo log and formatter case runners.
//! Why:
//!  These cases compare the whole disposable tree before,
//!  after and after undo,
//!  plus the recorded Git or formatter calls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // applyPlan / undoLog / formatRewrittenRust fixture replay
//! ```

/// Import the formatter entry point.
use git_policy_cli_container_tests::source_move_apply_format::format_rewritten_rust;
/// Import the narrow apply options and Git context.
use git_policy_cli_container_tests::source_move_apply_options::{
    ApplyOptions,
    GitContext,
};
/// Import the plan application entry point.
use git_policy_cli_container_tests::source_move_apply_plan::apply_plan;
/// Import the plan record type.
use git_policy_cli_container_tests::source_move_apply_plan_types::ApplyPlan;
/// Import the error type for the typed results.
use git_policy_cli_container_tests::source_move_apply_error::SourceMoveApplyError;
/// Import the undo log record type.
use git_policy_cli_container_tests::source_move_apply_undo_log::UndoLog;
/// Import JSON values.
use serde_json::Value;
/// Import borrowed path type.
use std::path::Path;

use super::source_move_apply_git_stand_in::ScriptedGit;
use super::source_move_apply_helper_stand_ins::{
    ReferenceLinkTargets,
    ScriptedDisagreements,
};
use super::source_move_apply_program_stand_ins::ScriptedFormatter;
use super::source_move_apply_tree::{
    array_field,
    materialize_tree,
    object_of,
    snapshot_tree,
    string_array,
    string_field,
};
use super::source_move_apply_values::{
    calls_value,
    compare,
    error_value,
    plan_of,
    string_list,
    undo_outcome_value,
};

/// Run the applyPlan-captured family.
pub fn run_apply_plan_case(
    case_name: &str,
    input: &Value,
    expected: &Value,
    root: &Path,
) {
    materialize_tree(root, &input["tree"]);
    let plan: ApplyPlan = plan_of(input);
    let options: ApplyOptions = ApplyOptions {
        crate_root: root.to_path_buf(),
        source_folder: string_field(input, "sourceFolder").to_string(),
    };
    let git_backend: ScriptedGit = ScriptedGit::from_input(input, false);
    let context: GitContext = GitContext {
        repository_root: root.to_path_buf(),
        environment: None,
    };
    let disagreements: ScriptedDisagreements = ScriptedDisagreements::from_input(input);
    let mut undo: UndoLog = UndoLog::new();
    let before: Value = snapshot_tree(root);
    let applied: Result<(), SourceMoveApplyError> = apply_plan(
        &options,
        &plan,
        &mut undo,
        &ReferenceLinkTargets,
        &disagreements,
    );
    let apply_value: Value = match applied {
        Ok(()) => object_of(vec![
            ("ok", Value::Bool(true)),
            ("value", Value::Null),
        ]),
        Err(error) => object_of(vec![
            ("ok", Value::Bool(false)),
            ("error", error_value(&error, root)),
        ]),
    };
    let after_apply: Value = snapshot_tree(root);
    let written: Vec<String> = string_list(&input["written"]);
    let undone = undo.undo_all(
        root,
        &context,
        string_field(input, "startCommit"),
        written.as_slice(),
        &git_backend,
    );
    let undo_value: Value = undo_outcome_value(undone, root);
    let after_undo: Value = snapshot_tree(root);
    let actual: Value = object_of(vec![
        ("apply", apply_value),
        ("filesBefore", before),
        ("filesAfterApply", after_apply),
        ("undo", undo_value),
        ("filesAfterUndo", after_undo),
        (
            "calls",
            calls_value(git_backend.recorded_calls().as_slice(), root),
        ),
    ]);
    compare(case_name, &actual, expected);
}

/// Apply one captured undo step record to the undo log builder.
fn record_step(
    undo: &mut UndoLog,
    step: &Value,
) {
    let kind: &str = step["kind"].as_str().expect("step kind is text");
    if kind == "rename" {
        undo.rename(
            step["from"].as_str().expect("from is text").to_string(),
            step["to"].as_str().expect("to is text").to_string(),
        );
    } else if kind == "write" {
        undo.write(
            step["path"].as_str().expect("path is text").to_string(),
            Some(step["before"].as_str().expect("before is text").to_string()),
        );
    } else if kind == "write-created" {
        undo.write(
            step["path"].as_str().expect("path is text").to_string(),
            None,
        );
    } else if kind == "link" {
        undo.link(
            step["from"].as_str().expect("from is text").to_string(),
            step["to"].as_str().expect("to is text").to_string(),
            step["target"].as_str().expect("target is text").to_string(),
        );
    } else if kind == "folder-made" {
        undo.folder_made(step["path"].as_str().expect("path is text").to_string());
    } else if kind == "folder-removed" {
        undo.folder_removed(step["path"].as_str().expect("path is text").to_string());
    } else if kind == "link-made" {
        undo.link_made(step["path"].as_str().expect("path is text").to_string());
    } else if kind == "link-removed" {
        undo.link_removed(
            step["path"].as_str().expect("path is text").to_string(),
            step["target"].as_str().expect("target is text").to_string(),
        );
    } else {
        panic!("unknown captured undo step kind {kind}");
    }
}

/// Run the undoLog-captured family.
pub fn run_undo_log_case(
    case_name: &str,
    input: &Value,
    expected: &Value,
    root: &Path,
) {
    materialize_tree(root, &input["tree"]);
    let git_backend: ScriptedGit = ScriptedGit::from_input(input, false);
    let context: GitContext = GitContext {
        repository_root: root.to_path_buf(),
        environment: None,
    };
    let mut undo: UndoLog = UndoLog::new();
    for step in array_field(input, "steps") {
        record_step(&mut undo, step);
    }
    let after_replay: Value = snapshot_tree(root);
    let written: Vec<String> = string_list(&input["written"]);
    let undone = undo.undo_all(
        root,
        &context,
        string_field(input, "startCommit"),
        written.as_slice(),
        &git_backend,
    );
    let after_undo: Value = snapshot_tree(root);
    let actual: Value = object_of(vec![
        ("filesAfterReplay", after_replay),
        ("undo", undo_outcome_value(undone, root)),
        ("filesAfterUndo", after_undo),
        (
            "calls",
            calls_value(git_backend.recorded_calls().as_slice(), root),
        ),
    ]);
    compare(case_name, &actual, expected);
}

/// Run the formatRewrittenRust-captured family.
pub fn run_format_case(
    case_name: &str,
    input: &Value,
    expected: &Value,
    root: &Path,
) {
    materialize_tree(root, &input["tree"]);
    let plan: ApplyPlan = plan_of(input);
    let formatter: ScriptedFormatter = ScriptedFormatter::from_answer(&input["formatterAnswer"]);
    let mut undo: UndoLog = UndoLog::new();
    let formatted: Result<Vec<String>, SourceMoveApplyError> = format_rewritten_rust(
        root,
        string_field(input, "edition"),
        &plan,
        &mut undo,
        &formatter,
    );
    let format_value: Value = match formatted {
        Ok(files) => object_of(vec![
            ("ok", Value::Bool(true)),
            ("value", string_array(files.as_slice())),
        ]),
        Err(error) => object_of(vec![
            ("ok", Value::Bool(false)),
            ("error", error_value(&error, root)),
        ]),
    };
    let after_format: Value = snapshot_tree(root);
    let git_backend: ScriptedGit = ScriptedGit::from_input(&Value::Null, false);
    let context: GitContext = GitContext {
        repository_root: root.to_path_buf(),
        environment: None,
    };
    let undone = undo.undo_all(root, &context, "abc123", &[], &git_backend);
    let after_undo: Value = snapshot_tree(root);
    let actual: Value = object_of(vec![
        ("format", format_value),
        ("filesAfterFormat", after_format),
        ("undo", undo_outcome_value(undone, root)),
        ("filesAfterUndo", after_undo),
        (
            "calls",
            calls_value(formatter.recorded_calls().as_slice(), root),
        ),
    ]);
    compare(case_name, &actual, expected);
}
