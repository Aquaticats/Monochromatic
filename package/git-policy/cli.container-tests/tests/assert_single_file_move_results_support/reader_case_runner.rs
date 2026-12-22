//! What:
//!  Replays the captured moved-tree placement and leaving reader case.
//! Why:
//!  The TypeScript case reads a folder the crate no longer holds
//!  and reads the files one folder leaves by their own rows.

/// Import the reader traits and input records.
use git_policy_cli_container_tests::source_move_model_boundaries::MoveTargetChecks;
use git_policy_cli_container_tests::source_move_model_boundaries::ReadsTheSourceLayout;
use git_policy_cli_container_tests::source_move_model_files_a_folder_leaves::ReadFilesLeavingInput;
use git_policy_cli_container_tests::source_move_model_files_a_folder_leaves::read_files_leaving;
use git_policy_cli_container_tests::source_move_model_reading_the_placement::ReadPlacementInput;
use git_policy_cli_container_tests::source_move_model_reading_the_placement::read_placement;
/// Import the concrete layout and collision seams.
use git_policy_cli_container_tests::source_move_composition_boundaries::ConcreteMoveTargetChecks;
use git_policy_cli_container_tests::source_move_composition_layout::ConcreteLayoutReader;
/// Import fixture helpers.
use super::fixture_files::ReplayedCase;
use super::fixture_files::load_case;
use super::fixture_files::materialize_case;
/// Import outcome helpers.
use super::fixture_values::assert_captured;
use super::fixture_values::normalize_value;
use super::fixture_values::object_of;
/// Import JSON values.
use serde_json::Value;

/// Replay the captured moved-tree reader case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readPlacement(...); await readFilesLeaving(...);
/// ```
pub fn replay_readers_case(case_name: &str) -> ReplayedCase {
    // The committed case JSON.
    let case: Value = load_case(case_name);
    // The disposable fixture and its root text.
    let (temp, root) = materialize_case(&case);
    // The layout seam the placement reader calls.
    let layout_reader = ConcreteLayoutReader;
    // The target checks the placement reader calls.
    let target_checks = ConcreteMoveTargetChecks;
    // The data path text.
    let data_path: String = format!("{root}/data.json");
    // The decided folder path text.
    let decided_path: String = format!("{root}/decided");
    // The libraries path text.
    let lifts_path: String = format!("{root}/lifts.json");
    // The group record path text.
    let group_path: String = format!("{root}/the-group-of-each-target-folder.json");
    // The placement refusal the missing folder answers.
    let refusal: Value = match read_placement(
        &ReadPlacementInput {
            crate_root: root.as_str(),
            source_folder: "native/gone_folder",
            data_path: data_path.as_str(),
            decided_path: decided_path.as_str(),
            lifts_path: Some(lifts_path.as_str()),
            group_path: Some(group_path.as_str()),
        },
        &layout_reader,
        &target_checks,
    ) {
        Ok(_) => Value::Null,
        Err(error) => object_of(vec![
            ("name", Value::String(error.name().to_string())),
            ("message", Value::String(error.message())),
        ]),
    };
    return finish_readers_case(
        case_name,
        case,
        temp,
        root,
        refusal,
        &layout_reader,
        &target_checks,
    );
}

/// Run the leaving reading and compare the reader outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = await readFilesLeaving(...); return { refusal, answer, leaving };
/// ```
fn finish_readers_case(
    case_name: &str,
    case: Value,
    temp: tempfile::TempDir,
    root: String,
    refusal: Value,
    layout_reader: &dyn ReadsTheSourceLayout,
    target_checks: &dyn MoveTargetChecks,
) -> ReplayedCase {
    // The named file whose sidecar follows it.
    let files: Vec<String> = vec!["native/first_folder/alpha.rs".to_string()];
    // The data path text.
    let data_path: String = format!("{root}/data.json");
    // The decided folder path text.
    let decided_path: String = format!("{root}/decided");
    // The libraries path text.
    let lifts_path: String = format!("{root}/lifts.json");
    // The group record path text.
    let group_path: String = format!("{root}/the-group-of-each-target-folder.json");
    // The leaving answer from the fixture.
    let read = read_files_leaving(
        &ReadFilesLeavingInput {
            crate_root: root.as_str(),
            folder: "native/first_folder",
            files: Some(files.as_slice()),
            data_path: data_path.as_str(),
            decided_path: decided_path.as_str(),
            lifts_path: Some(lifts_path.as_str()),
            group_path: Some(group_path.as_str()),
        },
        layout_reader,
        target_checks,
    )
    .expect("the moved-tree leaving reads");
    // The leaving record serialized.
    let leaving = serde_json::to_value(&read.leaving).expect("leaving serializes");
    // The unnormalized outcome object.
    let raw: Value = object_of(vec![
        ("refusal", refusal),
        (
            "answer",
            object_of(vec![
                (
                    "placements",
                    serde_json::to_value(&read.answer.placements).expect("placements serialize"),
                ),
                (
                    "refused",
                    serde_json::to_value(&read.answer.refused).expect("refused serialize"),
                ),
                (
                    "targetFolders",
                    serde_json::to_value(&read.answer.target_folders)
                        .expect("target folders serialize"),
                ),
            ]),
        ),
        ("leaving", leaving),
    ]);
    // The normalized actual outcome.
    let outcome: Value = normalize_value(&raw, root.as_str());
    // The captured expected outcome.
    let expected: &Value = case.get("expected").expect("case carries expected outcome");
    assert_captured(case_name, &outcome, expected);
    return ReplayedCase {
        _temp: temp,
        root,
        outcome,
        case,
    };
}
