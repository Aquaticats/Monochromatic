//! What:
//!  Replays one captured `moveSourceFiles` case through the Rust composition.
//! Why:
//!  The committed TypeScript capture fixes the report,
//!  the whole tree and the recorded Git words the Rust run must answer.

/// Import the move runtime and its production formatter and check runner.
use git_policy_cli_container_tests::source_move_composition_apply::MoveRuntime;
use git_policy_cli_container_tests::source_move_composition_files::move_source_files;
use git_policy_cli_container_tests::source_move_apply_check::ShellCheckRunner;
use git_policy_cli_container_tests::source_move_apply_format::PlainRustFormatter;
/// Import the shared move options record.
use git_policy_cli_container_tests::source_move_model_records::MoveOptions;
/// Import the typed failure the composition returns.
use git_policy_cli_container_tests::source_move_sweep_failure::SweepFailure;
/// Import the in-process Git stand-in.
use super::recording_git::RecordingGit;
/// Import fixture materialization and snapshots.
use super::fixture_files::{
    ReplayedCase,
    load_case,
    materialize_case,
    stand_in_hash,
};
/// Import the tree snapshot helper.
use super::fixture_snapshot::snapshot_tree;
/// Import normalization and object building.
use super::fixture_values::{
    normalize_value,
    object_of,
};
/// Import JSON values and paths.
use serde_json::Value;
use std::path::Path;

/// What:
///  `failure_name_and_message` maps one Rust failure to its TypeScript class name and sentence.
/// Why:
///  Captured refusals compare the class name before the sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: error.name, message: error.message }
/// ```
fn failure_name_and_message(failure: &SweepFailure) -> (&'static str, String) {
    return match failure {
        SweepFailure::Refusal(message) => ("SourceFolderMoveRefusalError", message.clone()),
        SweepFailure::PlacementData(message) => ("PlacementDataError", message.clone()),
        SweepFailure::GroupRecord(message) => ("TheGroupOfEachTargetFolderError", message.clone()),
        SweepFailure::Other(message) => ("Error", message.clone()),
    };
}

/// Serialize the stand-in's recorded calls as JSON arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await gitCalls({ log: fixture.gitLog });
/// ```
pub fn git_calls_value(git: &RecordingGit) -> Value {
    return serde_json::to_value(git.calls()).expect("recorded Git calls serialize");
}

/// Build one move options record from a case's options and disposable root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { crateRoot: root, repositoryRoot: root, sourceFolder, dataPath, ..., gitEnvironment }
/// ```
pub fn move_options_from(
    root: &str,
    spec: &Value,
) -> MoveOptions {
    // The source folder's path under `src/`.
    let source_folder: String = spec
        .get("sourceFolder")
        .and_then(Value::as_str)
        .expect("options name the source folder")
        .to_string();
    // The commit message, defaulting to the fixture's sentence.
    let message: String = match spec.get("message").and_then(Value::as_str) {
        Some(named) => named.to_string(),
        None => format!(
            "refactor(cli): the files of '{}' that its rows send elsewhere move",
            source_folder
        ),
    };
    return MoveOptions {
        crate_root: root.to_string(),
        repository_root: root.to_string(),
        source_folder,
        files: spec.get("files").and_then(Value::as_array).map(|items| {
            return items
                .iter()
                .map(|item| {
                    return item
                        .as_str()
                        .expect("file name is text")
                        .to_string();
                })
                .collect();
        }),
        data_path: format!("{root}/data.json"),
        decided_path: format!("{root}/decided"),
        target_tree_files_path: format!("{root}/target-tree.md"),
        dry_run: spec
            .get("dryRun")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        check_command: spec
            .get("checkCommand")
            .and_then(Value::as_str)
            .map(str::to_string),
        message: Some(message),
        lifts_path: Some(format!("{root}/lifts.json")),
        group_path: Some(format!("{root}/the-group-of-each-target-folder.json")),
        beside_the_crate: None,
        git_environment: None,
    };
}

/// Run one move and build its normalized outcome object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: true, report, tree, gitCalls } | { ok: false, name, message, tree, gitCalls }
/// ```
pub fn outcome_of_move(
    root: &str,
    options: &MoveOptions,
    git: &RecordingGit,
) -> Value {
    // The production formatter the move runs over written Rust files.
    let formatter = PlainRustFormatter;
    // The production check runner, unused without a check command.
    let check = ShellCheckRunner;
    // The runtime the composition receives.
    let runtime = MoveRuntime {
        git,
        formatter: &formatter,
        check: &check,
    };
    // The unnormalized outcome object.
    let raw: Value = match move_source_files(options, &runtime) {
        Ok(report) => object_of(vec![
            ("ok", Value::Bool(true)),
            (
                "report",
                serde_json::to_value(&report).expect("report serializes"),
            ),
            ("tree", snapshot_tree(Path::new(root))),
            ("gitCalls", git_calls_value(git)),
        ]),
        Err(failure) => {
            // The TypeScript class name the failure stands for.
            let (name, message) = failure_name_and_message(&failure);
            object_of(vec![
                ("ok", Value::Bool(false)),
                ("name", Value::String(name.to_string())),
                ("message", Value::String(message)),
                ("tree", snapshot_tree(Path::new(root))),
                ("gitCalls", git_calls_value(git)),
            ])
        }
    };
    return normalize_value(&raw, root);
}

/// Replay one captured move case and compare every expected field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect({ report, tree, gitCalls }).toEqual(expected);
/// ```
pub fn replay_move_case(case_name: &str) -> ReplayedCase {
    // The committed case JSON.
    let case: Value = load_case(case_name);
    // The disposable fixture, root text and overlay application.
    let (temp, root) = materialize_case(&case);
    // The options the case options spell.
    let spec: &Value = case.get("options").expect("move case carries options");
    // The options for this disposable root.
    let options: MoveOptions = move_options_from(root.as_str(), spec);
    // The stand-in that records every Git word.
    let git = RecordingGit::new(stand_in_hash());
    // The normalized actual outcome.
    let outcome: Value = outcome_of_move(root.as_str(), &options, &git);
    // The captured expected outcome.
    let expected: &Value = case.get("expected").expect("case carries expected outcome");
    assert_eq!(
        &outcome,
        expected,
        "case {case_name} differs from its captured outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&outcome).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
    return ReplayedCase {
        _temp: temp,
        root,
        outcome,
        case,
    };
}
