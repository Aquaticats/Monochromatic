//! Test-only execution of captured sweep and runner command cases.

use crate::source_move_sweep_support_fixture::parse_placement_answer;
use crate::source_move_sweep_support_report::TestMoveReport;
use crate::source_move_sweep_support_report_parse::parse_move_report;
use git_policy_cli_container_tests::source_move_sweep_boundary::LayoutNames;
use git_policy_cli_container_tests::source_move_sweep_boundary::LayoutRequest;
use git_policy_cli_container_tests::source_move_sweep_boundary::MoveCall;
use git_policy_cli_container_tests::source_move_sweep_boundary::SourceFileCallbacks;
use git_policy_cli_container_tests::source_move_sweep_boundary::SourceFolderCallbacks;
use git_policy_cli_container_tests::source_move_sweep_boundary::SweepCallbacks;
use git_policy_cli_container_tests::source_move_sweep_command::run_sweep_argv;
use git_policy_cli_container_tests::source_move_sweep_failure::SweepFailure;
use git_policy_cli_container_tests::source_move_sweep_file_runner::RunnerOutcome;
use git_policy_cli_container_tests::source_move_sweep_file_runner::run_source_file_argv;
use git_policy_cli_container_tests::source_move_sweep_folder_runner::run_source_folder_argv;
use git_policy_cli_container_tests::source_move_sweep_options::WordDefaults;
use git_policy_cli_container_tests::source_placement::PlacementAnswer;
use serde_json::Value;
use std::path::Path;

fn strings_of(value: &Value) -> Vec<String> {
    let mut texts: Vec<String> = Vec::new();
    if let Some(items) = value.as_array() {
        for item in items {
            texts.push(item.as_str().unwrap_or("").to_string());
        }
    }
    return texts;
}

fn layout_of(script: &Value) -> Option<LayoutNames> {
    let layout: &Value = script.get("layout")?;
    if layout.is_null() {
        return None;
    }
    return Some(LayoutNames {
        program_crate: layout
            .get("programCrate")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        source_folder: layout
            .get("sourceFolder")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
    });
}

fn failure_of_error_name(
    error_name: &str,
    message: &str,
) -> SweepFailure {
    if error_name == "PlacementDataError" || error_name == "SourceLayoutError" {
        return SweepFailure::PlacementData(message.to_string());
    }
    return SweepFailure::Refusal(message.to_string());
}

fn move_report_result(entry: &Value) -> Result<TestMoveReport, SweepFailure> {
    let kind: &str = entry
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or("refusal");
    if kind == "report" {
        return Ok(parse_move_report(entry.get("report").unwrap_or(&Value::Null)));
    }
    let message: &str = entry
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or("");
    let error_name: &str = entry
        .get("errorName")
        .and_then(Value::as_str)
        .unwrap_or("SourceFolderMoveRefusalError");
    return Err(failure_of_error_name(error_name, message));
}

fn placement_result(entry: &Value) -> Result<PlacementAnswer, SweepFailure> {
    if let Some(message) = entry.get("refusal").and_then(Value::as_str) {
        return Err(SweepFailure::PlacementData(message.to_string()));
    }
    return Ok(parse_placement_answer(entry));
}

fn full_argv(
    case: &Value,
    root: &Path,
) -> Vec<String> {
    let root_text: String = root.to_string_lossy().into_owned();
    let command: &str = case
        .get("command")
        .and_then(Value::as_str)
        .unwrap_or("sweep");
    let mut argv: Vec<String> = vec![
        "--crate-root".to_string(),
        root_text.clone(),
        "--repository-root".to_string(),
        root_text.clone(),
        "--data".to_string(),
        root.join("data.json").to_string_lossy().into_owned(),
        "--decided".to_string(),
        root.join("decided").to_string_lossy().into_owned(),
        "--target-tree-files".to_string(),
        root.join("target-tree.md").to_string_lossy().into_owned(),
        "--lifts".to_string(),
        root.join("lifts.json").to_string_lossy().into_owned(),
        "--group".to_string(),
        root.join("the-group-of-each-target-folder.json")
            .to_string_lossy()
            .into_owned(),
    ];
    if command == "sweep" {
        argv.push("--message-prefix".to_string());
        argv.push("refactor".to_string());
    }
    argv.extend(strings_of(case.get("args").unwrap_or(&Value::Null)));
    return argv;
}

pub fn run_sweep_case(
    case: &Value,
    root: &Path,
) -> Result<RunnerOutcome, SweepFailure> {
    let script: &Value = case.get("script").unwrap_or(&Value::Null);
    let layout: Option<LayoutNames> = layout_of(script);
    let dir = script.get("dirtyRefusals").unwrap_or(&Value::Null);
    let move_results: &Value = script.get("moveResults").unwrap_or(&Value::Null);
    let placements: &Value = script.get("placements").unwrap_or(&Value::Null);
    let mut read_layout = |_request: &LayoutRequest<'_>| -> Result<LayoutNames, SweepFailure> {
        return match &layout {
            Some(found) => Ok(found.clone()),
            None => Err(SweepFailure::Other("unscripted layout read".to_string())),
        };
    };
    let mut refuse_dirty_tree =
        |call: &MoveCall<'_>, _source_root: &str| -> Result<(), SweepFailure> {
            if let Some(message) = dir.get(call.source_folder).and_then(Value::as_str) {
                return Err(SweepFailure::Refusal(message.to_string()));
            }
            return Ok(());
        };
    let mut read_placement = |call: &MoveCall<'_>| -> Result<PlacementAnswer, SweepFailure> {
        let entry: Option<&Value> = placements.get(call.source_folder);
        return match entry {
            Some(found) => placement_result(found),
            None => Err(SweepFailure::Other(format!(
                "unscripted placement read for {}",
                call.source_folder
            ))),
        };
    };
    let mut move_source_folder =
        |call: &MoveCall<'_>| -> Result<TestMoveReport, SweepFailure> {
            let entry: Option<&Value> = move_results.get(call.source_folder);
            return match entry {
                Some(found) => move_report_result(found),
                None => Err(SweepFailure::Other(format!(
                    "unscripted folder move for {}",
                    call.source_folder
                ))),
            };
        };
    let defaults = WordDefaults {
        crate_root: root.to_string_lossy().into_owned(),
        repository_root: root.to_string_lossy().into_owned(),
    };
    let argv: Vec<String> = full_argv(case, root);
    let mut callbacks = SweepCallbacks {
        read_layout: &mut read_layout,
        refuse_dirty_tree: &mut refuse_dirty_tree,
        read_placement: &mut read_placement,
        move_source_folder: &mut move_source_folder,
    };
    return run_sweep_argv(&defaults, &argv, &mut callbacks);
}

pub fn run_file_case(
    case: &Value,
    root: &Path,
) -> Result<RunnerOutcome, SweepFailure> {
    let script: &Value = case.get("script").unwrap_or(&Value::Null);
    let layout: Option<LayoutNames> = layout_of(script);
    let dirty: Option<&str> = script.get("dirtyRefusal").and_then(Value::as_str);
    let move_results: &Value = script.get("moveResults").unwrap_or(&Value::Null);
    let mut read_layout = |_request: &LayoutRequest<'_>| -> Result<LayoutNames, SweepFailure> {
        return match &layout {
            Some(found) => Ok(found.clone()),
            None => Err(SweepFailure::Other("unscripted layout read".to_string())),
        };
    };
    let mut refuse_dirty_tree =
        |_call: &MoveCall<'_>, _source_root: &str| -> Result<(), SweepFailure> {
            return match dirty {
                Some(message) => Err(SweepFailure::Refusal(message.to_string())),
                None => Ok(()),
            };
        };
    let mut move_source_files =
        |call: &MoveCall<'_>| -> Result<TestMoveReport, SweepFailure> {
            let entry: Option<&Value> = move_results.get(call.source_folder);
            return match entry {
                Some(found) => move_report_result(found),
                None => Err(SweepFailure::Other(format!(
                    "unscripted file move for {}",
                    call.source_folder
                ))),
            };
        };
    let defaults = WordDefaults {
        crate_root: root.to_string_lossy().into_owned(),
        repository_root: root.to_string_lossy().into_owned(),
    };
    let argv: Vec<String> = full_argv(case, root);
    let mut callbacks = SourceFileCallbacks {
        read_layout: &mut read_layout,
        refuse_dirty_tree: &mut refuse_dirty_tree,
        move_source_files: &mut move_source_files,
    };
    return run_source_file_argv(&defaults, &argv, &mut callbacks);
}

pub fn run_folder_case(
    case: &Value,
    root: &Path,
) -> Result<RunnerOutcome, SweepFailure> {
    let script: &Value = case.get("script").unwrap_or(&Value::Null);
    let layout: Option<LayoutNames> = layout_of(script);
    let dirty: Option<&str> = script.get("dirtyRefusal").and_then(Value::as_str);
    let folder_result: &Value = script.get("folderResult").unwrap_or(&Value::Null);
    let mut read_layout = |_request: &LayoutRequest<'_>| -> Result<LayoutNames, SweepFailure> {
        return match &layout {
            Some(found) => Ok(found.clone()),
            None => Err(SweepFailure::Other("unscripted layout read".to_string())),
        };
    };
    let mut refuse_dirty_tree =
        |_call: &MoveCall<'_>, _source_root: &str| -> Result<(), SweepFailure> {
            return match dirty {
                Some(message) => Err(SweepFailure::Refusal(message.to_string())),
                None => Ok(()),
            };
        };
    let mut move_source_folder =
        |_call: &MoveCall<'_>| -> Result<TestMoveReport, SweepFailure> {
            if folder_result.is_null() {
                return Err(SweepFailure::Other("unscripted folder move".to_string()));
            }
            return move_report_result(folder_result);
        };
    let defaults = WordDefaults {
        crate_root: root.to_string_lossy().into_owned(),
        repository_root: root.to_string_lossy().into_owned(),
    };
    let argv: Vec<String> = full_argv(case, root);
    let mut callbacks = SourceFolderCallbacks {
        read_layout: &mut read_layout,
        refuse_dirty_tree: &mut refuse_dirty_tree,
        move_source_folder: &mut move_source_folder,
    };
    return run_source_folder_argv(&defaults, &argv, &mut callbacks);
}

pub fn normalized(
    text: &str,
    root: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    return text.replace(root_text.as_str(), "<root>");
}
