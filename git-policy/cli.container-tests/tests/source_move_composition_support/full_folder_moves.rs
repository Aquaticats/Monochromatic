//! Run the production folder mover on the captured inputs and verify the intended changes.
//! Only Git is a stand-in.
//! Its complete argument lists form part of each expected result.

use super::folder_move_trees::{
    apply_changes,
    check_tree,
    load_capture,
    prepare_tree,
};
use super::source_move_composition_cases::failure_name_and_message;
use super::source_move_composition_fixture::{
    build_move_options,
    scratch_parent,
};
use crate::git_calls_in_source_moves::{
    install_stand_in_git,
    read_git_calls,
};
use git_policy_cli_container_tests::apply_source_move_git_stand_in_program::STAND_IN_COMMIT_HASH;
use git_policy_cli_container_tests::source_move_apply_check::ShellCheckRunner;
use git_policy_cli_container_tests::source_move_apply_format::PlainRustFormatter;
use git_policy_cli_container_tests::source_move_apply_git_command::PlainGitBackend;
use git_policy_cli_container_tests::source_move_composition_apply::MoveRuntime;
use git_policy_cli_container_tests::source_move_composition_boundaries::ConcreteMoveTargetChecks;
use git_policy_cli_container_tests::source_move_composition_folder::move_source_folder;
use git_policy_cli_container_tests::source_move_composition_layout::ConcreteLayoutReader;
use git_policy_cli_container_tests::source_move_model_reading_the_placement::{
    ReadPlacementInput,
    read_placement,
};
use git_policy_cli_container_tests::source_move_model_records::MoveOptions;
use git_policy_cli_container_tests::source_placement::{
    FilePlacement,
    PlacementAnswer,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use tempfile::TempDir;

/// The only program on the mover's Git search path records every argument.
/// Keep its log outside the tree so an extra file in the tree always fails the comparison.
fn recording_git(
    folder: &Path,
    log: &Path,
) -> BTreeMap<String, String> {
    let tools: PathBuf = folder.join("tools");
    fs::create_dir(&tools).expect("disposable program directory");
    install_stand_in_git(&tools);
    return BTreeMap::from([
        (String::from("PATH"), tools.to_string_lossy().into_owned()),
        (
            String::from("FIXTURE_GIT_LOG"),
            log.to_string_lossy().into_owned(),
        ),
    ]);
}

/// The captured Node stand-in needed its interpreter.
/// The replacement must run on its own.
#[test]
fn the_isolated_path_runs_the_native_git_recorder() {
    let temp: TempDir = tempfile::tempdir_in(scratch_parent()).expect("recording directory");
    let log: PathBuf = temp.path().join("git.jsonl");
    let args: [&str; 2] = ["rev-parse", "HEAD"];
    let result = Command::new("git")
        .args(args)
        .env_clear()
        .envs(recording_git(temp.path(), &log))
        .current_dir(temp.path())
        .output()
        .expect("the stand-in is executable");
    assert!(result.status.success());
    assert_eq!(
        String::from_utf8_lossy(&result.stdout).trim(),
        STAND_IN_COMMIT_HASH
    );
    assert_eq!(read_git_calls(&log), [args]);
}

/// Report just the first field that failed to match the TypeScript report.
fn compare_report(
    expected: &Value,
    observed: &Value,
) {
    for (field, value) in expected.as_object().expect("expected report") {
        assert_eq!(&observed[field], value, "report field {field}");
    }
    assert_eq!(expected, observed, "unexpected field in the report");
}

/// Run one captured move in a disposable folder of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const temp = await mkdtemp(join(scratchParent, 'move-'));
/// await runMoveIn(temp, run);
/// ```
fn run_move(run: &Value) {
    // The disposable folder that holds this run's fixture crate and Git log.
    let temp: TempDir = tempfile::tempdir_in(scratch_parent()).expect("move test folder");
    run_move_in(&temp, run);
}

/// Run one captured move inside a disposable folder the caller keeps,
/// so the caller can read the tree again after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await moveSourceFolder(options);
/// ```
fn run_move_in(
    temp: &TempDir,
    run: &Value,
) {
    // The fixture crate's Git call log, kept outside the crate tree.
    let log: PathBuf = temp.path().join("git.jsonl");
    // The fixture crate's root inside the disposable folder.
    let root: PathBuf = temp.path().join("crate");
    fs::create_dir(&root).expect("fixture root");
    // The original TypeScript fixtures lived outside the checkout.
    // An empty parent configuration prevents repository settings from changing their formatting.
    fs::write(temp.path().join("rustfmt.toml"), "").expect("isolated formatting");
    let mut tree: Value = prepare_tree(&root, run);
    let mut environment: BTreeMap<String, String> = recording_git(temp.path(), &log);
    for (key, value) in run["environment"].as_object().expect("Git answers") {
        assert_eq!(key, "FIXTURE_GIT_STATUS");
        environment.insert(
            key.clone(),
            value.as_str().expect("recorded status").to_owned(),
        );
    }
    let options: MoveOptions =
        build_move_options(run, root.to_str().expect("fixture path"), &environment);
    let runtime = MoveRuntime {
        git: &PlainGitBackend,
        check: &ShellCheckRunner,
        formatter: &PlainRustFormatter,
    };
    let expected: &Value = &run["expected"];
    let result = move_source_folder(&options, &runtime);
    match result {
        Ok(report) => {
            assert_eq!(expected["ok"], true, "unexpected success {expected}");
            let value: Value = serde_json::to_value(&report).expect("serializable report");
            compare_report(&expected["report"], &value);
        }
        Err(error) => {
            let (name, message) = failure_name_and_message(&error);
            assert_eq!(expected["ok"], false, "{name} {message}");
            assert_eq!(expected["name"], name);
            assert_eq!(expected["message"], message);
        }
    }
    let calls: Value = serde_json::to_value(read_git_calls(&log)).expect("recorded commands");
    assert_eq!(calls, run["git"], "Git arguments in call order");
    apply_changes(&mut tree, &run["changes"]);
    check_tree(&root, &tree, "after the move");
}

/// Read one source folder's placement from the tree a captured move left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readPlacement({ crateRoot: root, sourceFolder, dataPath, decidedPath, liftsPath, groupPath });
/// ```
fn read_placement_in(
    root: &Path,
    source_folder: &str,
) -> PlacementAnswer {
    // The crate root text the placement reader receives.
    let crate_root: String = root.to_string_lossy().into_owned();
    // The fixture's planning data file path.
    let data_path: String = root.join("data.json").to_string_lossy().into_owned();
    // The fixture's decided rows folder path.
    let decided_path: String = root.join("decided").to_string_lossy().into_owned();
    // The fixture's libraries file path.
    let lifts_path: String = root.join("lifts.json").to_string_lossy().into_owned();
    // The fixture's target-folder group file path.
    let group_path: String = root
        .join("the-group-of-each-target-folder.json")
        .to_string_lossy()
        .into_owned();
    // The placement answer the real reader gives or the error it raises.
    let reading = read_placement(
        &ReadPlacementInput {
            crate_root: crate_root.as_str(),
            source_folder,
            data_path: data_path.as_str(),
            decided_path: decided_path.as_str(),
            lifts_path: Some(lifts_path.as_str()),
            group_path: Some(group_path.as_str()),
        },
        &ConcreteLayoutReader,
        &ConcreteMoveTargetChecks,
    );
    // The placement answer, refusing a thrown error.
    return reading.expect("the moved tree's placement reads without a refusal");
}

/// Run every operation of the named control in the captured order.
fn replay(test_name: &str) {
    let mut case: Value = load_capture(&test_name.replace('_', "-"));
    // The TypeScript report retains an empty source level in this one link.
    // Its Git arguments and actual path have one slash and are compared without edits.
    if test_name == "redirects_an_existing_link_without_renaming_it" {
        let last = case["runs"]
            .as_array_mut()
            .expect("move attempts")
            .last_mut()
            .expect("move after the level change");
        let link = last["expected"]["report"]["moved"]
            .as_array_mut()
            .expect("reported moves")
            .last_mut()
            .expect("redirected link");
        for field in ["from", "to"] {
            let captured = link[field].as_str().expect("captured link name");
            assert_eq!(captured, "src//reader_folder/uses/same_name_folder");
            link[field] = Value::String(captured.replacen("src//", "src/", 1));
        }
    }
    let runs: &Vec<Value> = case["runs"].as_array().expect("captured operations");
    assert!(!runs.is_empty(), "{test_name}");
    for run in runs {
        run_move(run);
    }
}

/// Give each captured title its own nextest result.
macro_rules! folder_move_cases {
    ($($name:ident),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                replay(stringify!($name));
            }
        )+
    };
}

folder_move_cases!(
    dry_run_reports_each_placement_rule_without_writes,
    moves_files_paths_links_and_index_in_one_commit,
    keeps_a_dependency_sorted_file_list,
    rewrites_super_across_target_folders,
    names_the_source_without_a_placement,
    names_the_missing_item_and_its_module,
    ignores_a_removed_item_when_placing_the_folder,
    refuses_to_overwrite_an_existing_target,
    refuses_two_files_with_the_same_target_name,
    refuses_literal_and_segment_spellings_of_the_same_path,
    refuses_a_source_field_and_longer_text_naming_one_path,
    keeps_examples_in_the_folder_mover,
    keeps_fixture_strings_in_the_folder_mover_tests,
    keeps_fixture_strings_in_the_file_mover_tests,
    restores_every_path_when_the_check_fails,
    refuses_uncommitted_changes_before_writing_a_path,
    preserves_unrelated_uncommitted_changes,
    sorts_imports_after_rewriting_paths,
    splits_an_index_across_all_target_folders,
    splits_a_single_target_index_when_a_file_changes_target,
    excludes_removed_files_from_formatting,
    keeps_only_staying_files_in_the_source_index,
    rewrites_the_nested_endpoint_of_a_rule,
    rewrites_either_end_of_a_missing_link_rule,
    omits_links_proved_only_by_test_items,
    records_the_file_pair_for_each_extra_link_rule,
    preserves_the_target_index_and_its_module_list,
    keeps_module_visibility_attributes_and_docs,
    carries_the_crate_root_gate_to_the_new_declaration,
    preserves_the_module_name_used_in_the_body,
    rewrites_the_module_declared_by_a_split_index_path,
    rewrites_the_path_and_file_list_together,
    rewrites_grouped_reexports_under_the_new_folder,
    distinguishes_siblings_with_a_common_prefix,
    rebases_path_attributes_from_the_new_folder,
    removes_moved_declarations_of_every_visibility,
    rewrites_super_to_a_renamed_sibling_in_the_same_folder,
    merges_into_an_existing_folder_index,
    orders_dependencies_after_two_index_merges,
    refuses_an_unplaceable_line_in_the_second_merge,
    rebases_a_sibling_path_across_target_folders,
    widens_only_items_used_across_target_folders,
    preserves_use_aliases_after_renaming_modules,
    finds_the_new_folder_of_a_reexported_item,
    leaves_the_tree_intact_on_an_unsplittable_index,
    reports_split_index_lines_without_writes,
    moves_grouped_lifted_and_folded_folders_with_their_lint_level,
    updates_paths_and_links_from_an_outdated_placement,
    avoids_a_commit_when_every_file_is_already_placed,
    proves_the_only_target_naming_a_group,
    updates_the_group_end_of_a_names_group_rule,
    updates_the_group_end_of_a_summary_rule,
    proves_both_targets_naming_a_group,
    replaces_missing_links_at_all_targets,
    expands_a_names_group_rule_for_a_nested_source,
    rewrites_both_ends_of_a_names_group_rule,
    drops_missing_links_between_siblings_created_by_the_split,
    refuses_a_group_endpoint_inside_the_moved_folder,
    proves_missing_summaries_only_for_shelves_that_need_them,
    removes_only_the_moved_group_file_rule,
    preserves_unrelated_link_names_with_a_common_prefix,
    proves_each_full_path_use_at_its_target,
    deduplicates_rules_and_reports_only_real_changes,
    inserts_new_children_in_group_order_on_successive_moves,
    drops_uses_proved_only_by_test_files,
    omits_self_edges_from_both_rule_kinds,
    proves_every_edge_of_a_new_dependency_cycle,
    redirects_a_link_according_to_its_name,
    refuses_a_link_name_collision_before_writing,
    drops_links_to_the_destination_itself,
    reuses_a_link_that_already_has_the_right_target,
    restores_the_link_target_when_the_check_fails,
    redirects_an_existing_link_without_renaming_it,
    checks_the_item_row_against_the_new_file,
    updates_item_rows_when_renaming_the_module,
    rebases_includes_when_siblings_move_apart,
    names_nested_index_items_by_their_full_folder_chain,
    merges_the_index_of_a_previously_moved_child,
    retires_an_index_after_its_only_child_moves,
    refuses_to_retire_an_index_with_a_remaining_child,
    keeps_an_index_with_an_unplaced_use_or_list_entry,
    orders_the_new_file_list_and_excludes_tests,
    wraps_the_shelf_purpose_at_clause_boundaries,
    updates_manifest_paths_file_rules_and_published_names,
    rewrites_a_folder_reference_on_a_page,
    lists_both_destinations_for_a_split_folder_on_a_page,
    preserves_a_page_reference_to_an_untouched_child,
    keeps_folder_names_in_code_distinct_from_prose,
    recognizes_every_file_on_the_second_move,
);

/// Reading the source folder again after the captured notes move proves the item row against the moved file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await moveSourceFolder(options);
/// const answer = await readPlacement({ crateRoot, sourceFolder: 'native/source_folder', ... });
/// expect(answer.refused).toEqual([]);
/// ```
#[test]
fn reads_the_item_row_against_the_new_file_after_the_move() {
    // The captured move whose item row names the module that stands at the target folder.
    let case: Value = load_capture("checks-the-item-row-against-the-new-file");
    // The one captured move the case runs.
    let run: &Value = case["runs"]
        .as_array()
        .expect("move attempts")
        .first()
        .expect("one captured move");
    // The disposable folder holding the moved crate.
    let temp: TempDir = tempfile::tempdir_in(scratch_parent()).expect("move test folder");
    run_move_in(&temp, run);
    // The crate root the move wrote.
    let root: PathBuf = temp.path().join("crate");
    // The placement answer the second reading gives.
    let answer: PlacementAnswer = read_placement_in(&root, "native/source_folder");
    assert!(
        answer.refused.is_empty(),
        "the moved notes folder still refuses nothing: {:?}",
        answer.refused
    );
}

/// Reading the source folder again after the captured rename move proves the rewritten item row against the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await moveSourceFolder(options);
/// const answer = await readPlacement({ crateRoot, sourceFolder: 'native/source_folder', ... });
/// expect(answer.refused).toEqual([]);
/// ```
#[test]
fn reads_the_item_row_after_a_module_rename() {
    // The captured move that renames the notes folder's module and rewrites its item row.
    let case: Value = load_capture("updates-item-rows-when-renaming-the-module");
    // The one captured move the case runs.
    let run: &Value = case["runs"]
        .as_array()
        .expect("move attempts")
        .first()
        .expect("one captured move");
    // The disposable folder holding the moved crate.
    let temp: TempDir = tempfile::tempdir_in(scratch_parent()).expect("move test folder");
    run_move_in(&temp, run);
    // The crate root the move wrote.
    let root: PathBuf = temp.path().join("crate");
    // The placement answer the second reading gives.
    let answer: PlacementAnswer = read_placement_in(&root, "native/source_folder");
    assert!(
        answer.refused.is_empty(),
        "the renamed module's row refuses nothing: {:?}",
        answer.refused
    );
}

/// Reading the target folder the captured move wrote again places every file at itself and refuses nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await moveSourceFolder(options);
/// const answer = await readPlacement({ crateRoot, sourceFolder: 'native/target_folder', ... });
/// expect(answer.refused).toEqual([]);
/// ```
#[test]
fn rereads_the_folder_the_move_already_wrote() {
    // The captured move that writes the folder's third module where its one target names.
    let case: Value = load_capture("recognizes-every-file-on-the-second-move");
    // The one captured move the case runs.
    let run: &Value = case["runs"]
        .as_array()
        .expect("move attempts")
        .first()
        .expect("one captured move");
    // The disposable folder holding the moved crate.
    let temp: TempDir = tempfile::tempdir_in(scratch_parent()).expect("move test folder");
    run_move_in(&temp, run);
    // The crate root the move wrote.
    let root: PathBuf = temp.path().join("crate");
    // The placement answer the second reading gives for the target folder.
    let answer: PlacementAnswer = read_placement_in(&root, "native/target_folder");
    assert!(
        answer.refused.is_empty(),
        "the moved target folder refuses nothing: {:?}",
        answer.refused
    );
    // The placement of the file no planning row names.
    let third: &FilePlacement = answer
        .placements
        .iter()
        .find(|placement| return placement.source == "native/target_folder/third_module.rs")
        .expect("the unplaced third module is placed");
    assert_eq!(third.target, "native/target_folder/third_module.rs");
    // Every placement of the moved folder stands at its own source.
    for placement in &answer.placements {
        assert_eq!(
            placement.source, placement.target,
            "the placement at {} targets itself",
            placement.source
        );
    }
}
