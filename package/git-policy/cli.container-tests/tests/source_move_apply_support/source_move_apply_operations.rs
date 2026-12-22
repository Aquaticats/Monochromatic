//! What:
//!  Loading one captured case file and dispatching its operation name.
//! Why:
//!  Every fixture case names one operation and the dispatcher routes it
//!  to the matching typed runner in its own folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // switch (case.operation) { case 'applyPlan': ... }
//! ```

/// Import JSON values.
use serde_json::Value;
/// Import filesystem reading.
use std::fs;
/// Import path types for the fixture and disposable folders.
use std::path::{
    Path,
    PathBuf,
};

use super::source_move_apply_git_cases::{
    run_commit_case,
    run_git_command_case,
    run_refuse_dirty_tree_case,
    run_refuse_uncommitted_case,
    run_stage_case,
    run_unstage_case,
};
use super::source_move_apply_plan_cases::{
    run_apply_plan_case,
    run_format_case,
    run_undo_log_case,
};
use super::source_move_apply_small_cases::{
    run_check_case,
    run_emptied_folders_case,
    run_every_written_path_case,
    run_folders_to_make_case,
    run_is_there_case,
    run_process_error_text_case,
    run_repository_path_case,
    run_text_or_nothing_case,
};
use super::source_move_apply_tree::scratch_parent;
use super::source_move_apply_values::fixture_root;

/// Dispatch one captured case and assert its expected object.
pub fn run_case(case_name: &str) {
    let case_root: PathBuf = fixture_root().join("cases").join(case_name);
    let case_text: String = fs::read_to_string(case_root.join("case.json"))
        .expect("case file is readable");
    let case: Value = serde_json::from_str(case_text.as_str()).expect("case is valid JSON");
    let request: &Value = &case["input"];
    let expected: &Value = &case["expected"];
    let temp = tempfile::tempdir_in(scratch_parent())
        .expect("disposable fixture directory is created");
    let root: &Path = temp.path();
    let operation: &str = case["operation"].as_str().expect("operation is a string");
    match operation {
        "applyPlan" => run_apply_plan_case(case_name, request, expected, root),
        "undoLog" => run_undo_log_case(case_name, request, expected, root),
        "formatRewrittenRust" => run_format_case(case_name, request, expected, root),
        "foldersToMake" => run_folders_to_make_case(case_name, request, expected, root),
        "isThere" => run_is_there_case(case_name, request, expected, root),
        "textOrNothing" => run_text_or_nothing_case(case_name, request, expected, root),
        "everyWrittenPath" => run_every_written_path_case(case_name, request, expected),
        "emptiedFolders" => run_emptied_folders_case(case_name, request, expected),
        "repositoryPath" => run_repository_path_case(case_name, request, expected, root),
        "processErrorText" => run_process_error_text_case(case_name, request, expected),
        "gitCommand" => run_git_command_case(case_name, request, expected, root),
        "refuseDirtyTree" => run_refuse_dirty_tree_case(case_name, request, expected, root),
        "refuseUncommittedPaths" => {
            run_refuse_uncommitted_case(case_name, request, expected, root);
        }
        "unstagePaths" => run_unstage_case(case_name, request, expected, root),
        "stageEveryPath" => run_stage_case(case_name, request, expected, root),
        "commitMove" => run_commit_case(case_name, request, expected, root),
        "runCheck" => run_check_case(case_name, request, expected, root),
        other => panic!("unknown captured operation {other}"),
    }
}
