//! What:
//!  Dispatch of the published-name,
//!  old-index re-export and replaced-top-docs fixture operations.
//! Why:
//!  These planners read crate files and return a text,
//!  a page or a sentinel that the captured corpus records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await itemList.planItemList({ crateRoot, ... });
//! ```

/// Import the outcome helpers and input readers.
use super::super::success_outcome;
use super::input_records::{
    placements_of,
    retired_top_docs_of,
    split_indexes_of,
    text_of,
};
use super::result_outcome;
/// Import the operations under test.
use git_policy_cli_container_tests::source_move_index_old_index_reexports::{
    ReexportsForTheMovedIndexesInput,
    reexports_for_the_moved_indexes,
};
use git_policy_cli_container_tests::source_move_index_published_name_list::{
    PlanItemListInput,
    plan_item_list,
    rewritten_item_rows,
};
use git_policy_cli_container_tests::source_move_index_top_docs_of_replaced::{
    PlanOldTopDocsInput,
    plan_old_top_docs,
};
/// Import the narrow records.
use git_policy_cli_container_tests::source_move_index_types::{
    ItemRowsAnswer,
    LeavingFiles,
    OldTopDocsAnswer,
};
/// Import ordered maps for moved paths.
use std::collections::BTreeMap;
/// Import fixture paths.
use std::path::Path;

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

/// Run one re-export or replaced-top-docs operation.
pub(crate) fn run_reexport_and_page_operation(
    operation: &str,
    input: &serde_json::Value,
    dir: &Path,
) -> Option<serde_json::Value> {
    return match operation {
        "planItemList" => {
            let new_path_of: BTreeMap<String, String> = string_map_of(input, "newPathOf");
            let old_module_path: Option<String> = input["oldModulePath"]
                .as_str()
                .map(|found| return found.to_string());
            let result = plan_item_list(&PlanItemListInput {
                crate_root: dir,
                old_folder: &text_of(input, "oldFolder"),
                placements: &placements_of(input),
                source_root: &text_of(input, "sourceRoot"),
                new_path_of: &new_path_of,
                level_take: input["levelTake"].as_bool().unwrap_or(false),
                old_module_path: old_module_path.as_deref(),
            });
            Some(result_outcome(result, dir))
        }
        "rewrittenItemRows" => {
            let result =
                rewritten_item_rows(&dir.join(text_of(input, "dataPath")), &placements_of(input));
            Some(match result {
                Ok(ItemRowsAnswer::NoRowNamedARenamedModule) => success_outcome(
                    serde_json::Value::String("NO_ROW_NAMED_A_RENAMED_MODULE".to_string()),
                ),
                Ok(ItemRowsAnswer::Text(text)) => success_outcome(serde_json::Value::String(text)),
                Err(error) => super::super::failure_outcome(error.name(), &error.message(), dir),
            })
        }
        "reexportsForTheMovedIndexes" => {
            let answer = super::input_records::placement_answer_of(input);
            let leaving: Option<LeavingFiles> = optional_leaving(input, "leavingFiles");
            let result = reexports_for_the_moved_indexes(&ReexportsForTheMovedIndexesInput {
                crate_root: dir,
                answer: &answer,
                placements: &placements_of(input),
                leaving_files: leaving.as_ref(),
                old_folder: &text_of(input, "oldFolder"),
                source_root: &text_of(input, "sourceRoot"),
            });
            Some(result_outcome(result, dir))
        }
        "planOldTopDocs" => {
            let splits = split_indexes_of(input);
            let retired = retired_top_docs_of(input);
            let result = plan_old_top_docs(&PlanOldTopDocsInput {
                crate_root: dir,
                old_folder: &text_of(input, "oldFolder"),
                split_indexes: &splits,
                retired_index_top_docs: &retired,
                message: &text_of(input, "message"),
            });
            Some(match result {
                Ok(OldTopDocsAnswer::NoPage) => success_outcome(serde_json::Value::String(
                    "NO_OLD_TOP_DOCS_PAGE".to_string(),
                )),
                Ok(OldTopDocsAnswer::Page(page)) => {
                    success_outcome(serde_json::to_value(page).expect("page serializes"))
                }
                Err(error) => super::super::failure_outcome(error.name(), &error.message(), dir),
            })
        }
        _ => None,
    };
}
