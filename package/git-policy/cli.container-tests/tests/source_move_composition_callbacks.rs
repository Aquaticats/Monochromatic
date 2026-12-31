//! Concrete sweep callback checks over the committed source-move-composition fixtures.
//!
//! These tests exercise the layout,
//! placement,
//! folder-mover and file-mover callbacks without starting Git,
//! using dry-run fixtures and the captured expected report bytes.

use monochromatic_empty_home as _;

#[path = "source_move_composition_support/source_move_composition_fixture.rs"]
mod source_move_composition_fixture;
#[path = "source_move_composition_support/source_move_composition_tree.rs"]
mod source_move_composition_tree;

use git_policy_cli_container_tests::source_move_composition_callbacks::{
    move_source_files_callback,
    move_source_folder_callback,
    read_placement_callback,
};
use git_policy_cli_container_tests::source_move_composition_layout::read_layout_callback;
use git_policy_cli_container_tests::source_move_sweep_boundary::{
    LayoutRequest,
    MoveCall,
};
use git_policy_cli_container_tests::source_move_sweep_folder_report::print_source_folder_report;
use serde_json::Value;
use source_move_composition_fixture::{
    build_move_options,
    load_case,
    materialize_case,
};
use source_move_composition_tree::{
    normalize_value,
    snapshot_tree,
};
use std::path::Path;

/// Build the sweep move call the callbacks receive from one fixture's options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const call = { ...options, sourceFolder };
/// ```
fn call_from_options<'a>(
    options: &'a git_policy_cli_container_tests::source_move_model_records::MoveOptions
) -> MoveCall<'a> {
    return MoveCall {
        crate_root: options.crate_root.as_str(),
        repository_root: options.repository_root.as_str(),
        source_folder: options.source_folder.as_str(),
        files: options.files.as_deref(),
        data_path: options.data_path.as_str(),
        decided_path: options.decided_path.as_str(),
        target_tree_files_path: options.target_tree_files_path.as_str(),
        dry_run: options.dry_run,
        check_command: options.check_command.as_deref(),
        message: options.message.as_deref(),
        lifts_path: options.lifts_path.as_deref(),
        group_path: options.group_path.as_deref(),
        beside_the_crate: &[],
    };
}

/// Compare one callback report and tree against a captured dry-run case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect({ report, tree }).toEqual({ report: expected.report, tree: expected.tree });
/// ```
fn assert_dry_run_matches(
    callback_report: &Value,
    callback_tree: &Value,
    expected: &Value,
    root: &str,
) {
    // The normalized callback report.
    let actual_report: Value = normalize_value(callback_report, root);
    // The normalized callback tree.
    let actual_tree: Value = normalize_value(callback_tree, root);
    assert_eq!(
        Some(&actual_report),
        expected.get("report"),
        "callback report differs"
    );
    assert_eq!(
        Some(&actual_tree),
        expected.get("tree"),
        "callback tree differs"
    );
}

/// The layout callback reads the two names from a captured folder fixture.
#[test]
fn source_move_composition_read_layout_callback() {
    // The dry-run folder case as a fixture source.
    let case: Value = load_case("move-source-folder-dry-run");
    // The disposable fixture, root text and sterile environment.
    let (_temp, root, environment) = materialize_case(&case);
    // The options of this fixture.
    let options = build_move_options(&case, root.as_str(), &environment);
    // The layout request the sweep passes.
    let request = LayoutRequest {
        crate_root: options.crate_root.as_str(),
        data_path: options.data_path.as_str(),
        lifts_path: options.lifts_path.as_deref(),
    };
    // The layout names the callback answered.
    let names = read_layout_callback(&request).expect("layout reads");
    assert_eq!(names.program_crate, "cli");
    assert_eq!(names.source_folder, "native");
}

/// The placement callback answers the captured folder placements.
#[test]
fn source_move_composition_read_placement_callback() {
    // The dry-run folder case as a fixture source.
    let case: Value = load_case("move-source-folder-dry-run");
    // The disposable fixture, root text and sterile environment.
    let (_temp, root, environment) = materialize_case(&case);
    // The options of this fixture.
    let options = build_move_options(&case, root.as_str(), &environment);
    // The callback call value.
    let call = call_from_options(&options);
    // The placement answer the callback returned.
    let answer = read_placement_callback(&call).expect("placement reads");
    assert_eq!(answer.placements.len(), 3);
    assert_eq!(answer.target_folders, vec!["target_folder".to_string()]);
    assert!(answer.refused.is_empty());
}

/// The folder mover callback matches the captured dry-run report and tree.
#[test]
fn source_move_composition_move_source_folder_callback_dry_run() {
    // The dry-run folder case.
    let case: Value = load_case("move-source-folder-dry-run");
    // The disposable fixture, root text and sterile environment.
    let (_temp, root, environment) = materialize_case(&case);
    // The options of this fixture.
    let options = build_move_options(&case, root.as_str(), &environment);
    // The callback call value.
    let call = call_from_options(&options);
    // The report the callback answered.
    let report = move_source_folder_callback(&call).expect("dry run answers");
    // The report serialized for comparison.
    let report_value: Value = serde_json::to_value(&report).expect("report serializes");
    // The tree after the dry run.
    let tree_value: Value = snapshot_tree(Path::new(root.as_str()));
    // The captured expected outcome.
    let expected: &Value = case.get("expected").expect("case carries expected outcome");
    assert_dry_run_matches(&report_value, &tree_value, expected, root.as_str());
    // The printed dry-run report.
    let mut printed: Vec<u8> = Vec::new();
    print_source_folder_report(&report, &mut printed).expect("report prints");
    // The printed text.
    let text: String = String::from_utf8(printed).expect("printed text is UTF-8");
    assert!(text.contains("native-move-source-folder: dry run of src/native/source_folder"));
    assert!(text.contains("placements: 3 placed, 0 refused"));
}

/// The file mover callback matches the captured dry-run report and tree.
#[test]
fn source_move_composition_move_source_files_callback_dry_run() {
    // The dry-run file case.
    let case: Value = load_case("move-source-files-dry-run");
    // The disposable fixture, root text and sterile environment.
    let (_temp, root, environment) = materialize_case(&case);
    // The options of this fixture.
    let options = build_move_options(&case, root.as_str(), &environment);
    // The callback call value.
    let call = call_from_options(&options);
    // The report the callback answered.
    let report = move_source_files_callback(&call).expect("dry run answers");
    // The report serialized for comparison.
    let report_value: Value = serde_json::to_value(&report).expect("report serializes");
    // The tree after the dry run.
    let tree_value: Value = snapshot_tree(Path::new(root.as_str()));
    // The captured expected outcome.
    let expected: &Value = case.get("expected").expect("case carries expected outcome");
    assert_dry_run_matches(&report_value, &tree_value, expected, root.as_str());
}
