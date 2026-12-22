//! What:
//!  Dispatch of the one-target,
//!  leaving-folder and whole-folder index planning fixture operations.
//! Why:
//!  These planners read crate files and the shared placement data,
//!  and answer the reports and texts the captured corpus records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await planIndexes.planIndexes({ crateRoot, ... });
//! ```

/// Import the outcome helpers and input readers.
use super::super::success_outcome;
use super::input_records::{
    blocks_of,
    placements_of,
    split_indexes_of,
    text_of,
};
use super::result_outcome;
/// Import the planners under test.
use git_policy_cli_container_tests::source_move_index_one_target_folder::{
    TheIndexOfOneTargetFolderInput,
    the_index_of_one_target_folder,
};
use git_policy_cli_container_tests::source_move_index_plan::{
    PlanIndexesInput,
    plan_indexes,
};
use git_policy_cli_container_tests::source_move_index_split_folder_indexes::{
    TheIndexesOfTheFilesLeavingInput,
    the_indexes_of_the_files_leaving,
};
/// Import the narrow records.
use git_policy_cli_container_tests::source_move_index_types::{
    LeavingFiles,
    OneTargetsIndexAnswer,
};
/// Import the planning data and group readers.
use git_policy_cli_container_tests::source_placement_reading_the_group_record::read_group_record;
use git_policy_cli_container_tests::source_placement_reading_the_planning_data::read_placement_data;
/// Import ordered maps and sets.
use std::collections::BTreeMap;
use std::collections::BTreeSet;
/// Import fixture paths.
use std::path::Path;

/// Read one captured string map.
fn string_map_of(
    input: &serde_json::Value,
    field: &str,
) -> BTreeMap<String, String> {
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    let entries = match input[field].as_object() {
        Some(found) => found,
        None => return map,
    };
    for (key, value) in entries {
        if let Some(text) = value.as_str() {
            map.insert(key.clone(), text.to_string());
        }
    }
    return map;
}

/// Read one captured string set field.
fn string_set_of(
    input: &serde_json::Value,
    field: &str,
) -> BTreeSet<String> {
    let mut set: BTreeSet<String> = BTreeSet::new();
    let entries = match input[field].as_array() {
        Some(found) => found,
        None => return set,
    };
    for entry in entries {
        if let Some(text) = entry.as_str() {
            set.insert(text.to_string());
        }
    }
    return set;
}

/// Read an optional leaving-files record.
fn optional_leaving(
    input: &serde_json::Value,
    field: &str,
) -> Option<LeavingFiles> {
    if input[field].is_null() {
        return None;
    }
    return Some(
        serde_json::from_value(input[field].clone()).expect("leaving files match the typed record"),
    );
}

/// Run one index planning operation.
pub(crate) fn run_index_planning_operation(
    operation: &str,
    input: &serde_json::Value,
    dir: &Path,
) -> serde_json::Value {
    let group = || {
        return read_group_record(&dir.join("group.json"))
            .expect("captured group record is readable");
    };
    let data = || {
        return read_placement_data(&dir.join("data.json"))
            .expect("captured planning data is readable");
    };
    let placements = placements_of(input);
    let blocks = blocks_of(input);
    let new_source_text = string_map_of(input, "newSourceText");
    let test_only = string_set_of(input, "testOnly");
    return match operation {
        "theIndexOfOneTargetFolder" => {
            let result = the_index_of_one_target_folder(&TheIndexOfOneTargetFolderInput {
                target: &text_of(input, "target"),
                placements: &placements,
                blocks: &blocks,
                new_source_text: &new_source_text,
                crate_root: dir,
                group: &group(),
                data: &data(),
                test_only: &test_only,
            });
            match result {
                Ok(OneTargetsIndexAnswer::NoIndexForThisFolder) => success_outcome(
                    serde_json::Value::String("NO_INDEX_FOR_THIS_FOLDER".to_string()),
                ),
                Ok(OneTargetsIndexAnswer::Index(one)) => {
                    success_outcome(serde_json::to_value(one).expect("one target index serializes"))
                }
                Err(error) => super::super::failure_outcome(error.name(), &error.message(), dir),
            }
        }
        "theIndexesOfTheFilesLeaving" => {
            let leaving: LeavingFiles = serde_json::from_value(input["leaving"].clone())
                .expect("leaving files match the typed record");
            let rewritten_texts = string_map_of(input, "rewrittenTexts");
            let result = the_indexes_of_the_files_leaving(&TheIndexesOfTheFilesLeavingInput {
                crate_root: dir,
                placements: &placements,
                blocks: &blocks,
                new_source_text: &new_source_text,
                group: &group(),
                rewritten_texts: &rewritten_texts,
                leaving: &leaving,
                test_only: &test_only,
            });
            result_outcome(result, dir)
        }
        "planIndexes" => {
            let splits = split_indexes_of(input);
            let rewritten_texts = string_map_of(input, "rewrittenTexts");
            let leaving: Option<LeavingFiles> = optional_leaving(input, "leaving");
            let result = plan_indexes(&PlanIndexesInput {
                crate_root: dir,
                placements: &placements,
                blocks: &blocks,
                new_source_text: &new_source_text,
                split_indexes: &splits,
                group: &group(),
                data: &data(),
                rewritten_texts: &rewritten_texts,
                leaving: leaving.as_ref(),
            });
            result_outcome(result, dir)
        }
        other => panic!("unknown source-move index operation '{other}'"),
    };
}
