//! What:
//!  Captured lookup,
//!  ordering,
//!  process-error and check-command case runners.
//! Why:
//!  These operations compare small direct outputs and their normalized outcomes without changing a real checkout.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // foldersToMake, isThere, textOrNothing, everyWrittenPath, emptiedFolders,
//! // repositoryPath, processErrorText and runCheck replay
//! ```

/// Import the check command entry point.
use git_policy_cli_container_tests::source_move_apply_check::run_check;
/// Import the emptied folder order and repository path helpers.
use git_policy_cli_container_tests::source_move_apply_commit_paths::{
    emptied_folders,
    repository_path,
};
/// Import the folder helpers.
use git_policy_cli_container_tests::source_move_apply_folders::{
    folders_to_make,
    is_there,
};
/// Import the plan record type.
use git_policy_cli_container_tests::source_move_apply_plan_types::{
    ApplyMovedPath,
    ApplyPlan,
};
/// Import the process failure helpers.
use git_policy_cli_container_tests::source_move_apply_process_error::{
    ProcessFailure,
    exit_code_of,
    printed_tail_of,
};
/// Import the error type for typed results.
use git_policy_cli_container_tests::source_move_apply_error::SourceMoveApplyError;
/// Import the text reader.
use git_policy_cli_container_tests::source_move_apply_texts::text_or_nothing;
/// Import the written path list helper.
use git_policy_cli_container_tests::source_move_apply_written_paths::every_written_path;
/// Import JSON values.
use serde_json::Value;
/// Import owned and borrowed path types.
use std::path::{
    Path,
    PathBuf,
};

use super::source_move_apply_program_stand_ins::ScriptedCheck;
use super::source_move_apply_tree::{
    materialize_tree,
    object_of,
    string_array,
    string_field,
};
use super::source_move_apply_values::{
    compare,
    moved_of,
    outcome_value,
    plan_of,
};

/// Build a value outcome and compare it with the captured expectation.
fn compare_value(
    case_name: &str,
    result: Result<Value, SourceMoveApplyError>,
    root: &Path,
    expected: &Value,
) {
    let outcome: Value = outcome_value(
        match result {
            Ok(value) => Ok(Some(value)),
            Err(error) => Err(error),
        },
        Vec::new(),
        root,
    );
    compare(case_name, &outcome, expected);
}

/// Run one captured foldersToMake case.
pub fn run_folders_to_make_case(
    case_name: &str,
    request: &Value,
    expected: &Value,
    root: &Path,
) {
    materialize_tree(root, &request["tree"]);
    let result = folders_to_make(root, string_field(request, "path"))
        .map(|folders| return string_array(folders.as_slice()));
    compare_value(case_name, result, root, expected);
}

/// Run one captured isThere case.
pub fn run_is_there_case(
    case_name: &str,
    request: &Value,
    expected: &Value,
    root: &Path,
) {
    materialize_tree(root, &request["tree"]);
    let path: PathBuf = root.join(string_field(request, "path"));
    let result = is_there(path.as_path()).map(|found| return Value::Bool(found));
    compare_value(case_name, result, root, expected);
}

/// Run one captured textOrNothing case.
pub fn run_text_or_nothing_case(
    case_name: &str,
    request: &Value,
    expected: &Value,
    root: &Path,
) {
    materialize_tree(root, &request["tree"]);
    let path: PathBuf = root.join(string_field(request, "path"));
    let result = text_or_nothing(path.as_path()).map(|found| {
        return match found {
            Some(text) => object_of(vec![
                ("kind", Value::String("text".to_string())),
                ("text", Value::String(text)),
            ]),
            None => object_of(vec![("kind", Value::String("nothing".to_string()))]),
        };
    });
    compare_value(case_name, result, root, expected);
}

/// Run one captured everyWrittenPath case.
pub fn run_every_written_path_case(
    case_name: &str,
    request: &Value,
    expected: &Value,
) {
    let plan: ApplyPlan = plan_of(request);
    let paths: Vec<String> = every_written_path(&plan);
    let value: Value = object_of(vec![
        ("ok", Value::Bool(true)),
        ("value", string_array(paths.as_slice())),
        ("calls", Value::Array(Vec::new())),
    ]);
    compare(case_name, &value, expected);
}

/// Run one captured emptiedFolders case.
pub fn run_emptied_folders_case(
    case_name: &str,
    request: &Value,
    expected: &Value,
) {
    let moved: Vec<ApplyMovedPath> = moved_of(&request["moved"]);
    let folders: Vec<String> =
        emptied_folders(string_field(request, "sourceFolder"), moved.as_slice());
    let value: Value = object_of(vec![
        ("ok", Value::Bool(true)),
        ("value", string_array(folders.as_slice())),
        ("calls", Value::Array(Vec::new())),
    ]);
    compare(case_name, &value, expected);
}

/// Run one captured repositoryPath case.
pub fn run_repository_path_case(
    case_name: &str,
    request: &Value,
    expected: &Value,
    root: &Path,
) {
    let crate_relative: &str = string_field(request, "crateRelative");
    let crate_text: String = if crate_relative == "." {
        String::from("/repo/.")
    } else {
        format!("/repo/{crate_relative}")
    };
    let spelled = repository_path(
        Path::new(crate_text.as_str()),
        Path::new("/repo"),
        string_field(request, "path"),
    );
    let result: Result<Value, SourceMoveApplyError> =
        spelled.map(|found| return Value::String(found));
    compare_value(case_name, result, root, expected);
}

/// Run one captured process-error text case.
pub fn run_process_error_text_case(
    case_name: &str,
    request: &Value,
    expected: &Value,
) {
    let caught: &Value = &request["caught"];
    let failure: ProcessFailure = ProcessFailure {
        exit_code: caught["code"]
            .as_i64()
            .map(|number| return i32::try_from(number).expect("exit code fits i32")),
        stdout: caught["stdout"].as_str().map(str::to_string),
        stderr: caught["stderr"].as_str().map(str::to_string),
    };
    let value: Value = object_of(vec![
        ("ok", Value::Bool(true)),
        (
            "value",
            object_of(vec![
                ("exitCode", Value::from(exit_code_of(&failure))),
                ("tail", Value::String(printed_tail_of(&failure))),
            ]),
        ),
        ("calls", Value::Array(Vec::new())),
    ]);
    compare(case_name, &value, expected);
}

/// Run one captured check-command case.
pub fn run_check_case(
    case_name: &str,
    request: &Value,
    expected: &Value,
    root: &Path,
) {
    let check: ScriptedCheck = ScriptedCheck::from_answer(&request["checkAnswer"]);
    let result = run_check(root, string_field(request, "command"), &check);
    let outcome = outcome_value(
        result.map(|answer| {
            return Some(serde_json::to_value(&answer).expect("check answer serializes"));
        }),
        Vec::new(),
        root,
    );
    compare(case_name, &outcome, expected);
}
