//! Plan data parsing for the split file placement fixture cases.

use super::split_file_placement_fixture_facts::{
    stands_of,
    tree_option_of,
};
use super::split_file_placement_fixture_json::{
    optional_str,
    split_rows_of,
    string_lists_of,
    strings_of,
};
use super::split_file_placement_fixture_mover::mover_of;
use git_policy_cli_container_tests::split_file_placement::{
    PlacementDataWithTheFacts,
    PlacementTree,
    TheMoversReading,
    WhereEachTargetFolderStands,
};
use serde_json::Value;
use std::collections::BTreeSet;

pub(super) fn data_of(value: &Value) -> PlacementDataWithTheFacts {
    let stands: Option<WhereEachTargetFolderStands> = match value.get("stands") {
        Some(held) if !held.is_null() => Some(stands_of(held)),
        _ => None,
    };
    let test_targets: Option<BTreeSet<String>> = match value.get("testTargets") {
        Some(held) if !held.is_null() => {
            Some(strings_of(held).into_iter().collect())
        }
        _ => None,
    };
    let tree: Option<PlacementTree> = tree_option_of(value);
    let mover: Option<TheMoversReading> = match value.get("mover") {
        Some(held) if !held.is_null() => Some(mover_of(held)),
        _ => None,
    };
    return PlacementDataWithTheFacts {
        placements: split_rows_of(
            value.get("placements").expect("placements are present"),
        ),
        folder_targets: string_lists_of(
            value
                .get("folderTargets")
                .expect("folder targets are present"),
        ),
        stands,
        stands_problem: optional_str(value, "standsProblem"),
        decided: split_rows_of(
            value.get("decided").expect("decided rows are present"),
        ),
        test_targets,
        lifted: match value.get("lifted") {
            Some(held) if !held.is_null() => strings_of(held),
            _ => Vec::new(),
        },
        folded: match value.get("folded") {
            Some(held) if !held.is_null() => strings_of(held),
            _ => Vec::new(),
        },
        lifted_libraries_problem: optional_str(value, "liftedLibrariesProblem"),
        tree,
        mover,
        mover_problem: optional_str(value, "moverProblem"),
    };
}
