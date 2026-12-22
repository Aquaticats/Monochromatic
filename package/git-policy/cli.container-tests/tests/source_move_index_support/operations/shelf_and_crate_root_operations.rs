//! What:
//!  Dispatch of the shelf and crate-root fixture operations.
//! Why:
//!  These operations read the captured group record and syntax texts through the typed planners.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await crateRoot.crateRootDeclaring({ text, placements, group });
//! ```

/// Import the outcome helpers and input readers.
use super::super::success_outcome;
use super::input_records::{
    placement_of_value,
    placements_of,
    text_of,
};
use super::result_outcome;
/// Import the shelf and crate-root operations.
use git_policy_cli_container_tests::source_move_index_crate_root::{
    crate_root_declaring,
    crate_root_text,
    manifest_text,
};
use git_policy_cli_container_tests::source_move_index_crate_root_reexports::{
    drop_one_parent,
    reexports_of_the_files_leaving,
};
use git_policy_cli_container_tests::source_move_index_crate_roots_text::{
    TheCrateRootsTextOfInput,
    the_crate_roots_text_of,
};
use git_policy_cli_container_tests::source_move_index_shelf_indexes::shelf_texts;
use git_policy_cli_container_tests::source_move_index_top_docs_of_a_shelf::{
    doc_lines_of,
    level_sentence,
};
/// Import the narrow records.
use git_policy_cli_container_tests::source_move_index_types::{
    DOC_LINE_TEXT_LIMIT,
    LeavingFiles,
};
/// Import the group record reader.
use git_policy_cli_container_tests::source_placement_reading_the_group_record::read_group_record;
/// Import ordered maps for captured text maps.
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

/// Run one shelf or crate-root operation.
pub(crate) fn run_shelf_and_crate_root_operation(
    operation: &str,
    input: &serde_json::Value,
    dir: &Path,
) -> Option<serde_json::Value> {
    let group = || {
        return read_group_record(&dir.join("group.json"))
            .expect("captured group record is readable");
    };
    return match operation {
        "docLinesOf" => {
            let limit: usize = match input["limit"].as_u64() {
                Some(found) => usize::try_from(found).expect("limit fits usize"),
                None => DOC_LINE_TEXT_LIMIT,
            };
            Some(success_outcome(
                serde_json::to_value(doc_lines_of(&text_of(input, "sentence"), limit))
                    .expect("doc lines serialize"),
            ))
        }
        "levelSentence" => {
            let placement = placement_of_value(&input["placement"]);
            Some(success_outcome(serde_json::Value::String(level_sentence(
                &placement,
                &text_of(input, "name"),
                &group(),
            ))))
        }
        "shelfTexts" => Some(result_outcome(
            shelf_texts(
                dir,
                &placements_of(input),
                &group(),
                &string_map_of(input, "texts"),
            ),
            dir,
        )),
        "crateRootDeclaring" => Some(success_outcome(serde_json::Value::String(
            crate_root_declaring(&text_of(input, "text"), &placements_of(input), &group()),
        ))),
        "crateRootText" => Some(success_outcome(serde_json::Value::String(crate_root_text(
            &text_of(input, "text"),
            &text_of(input, "oldFolder"),
            &placements_of(input),
            &group(),
        )))),
        "manifestText" => Some(success_outcome(serde_json::Value::String(manifest_text(
            &text_of(input, "text"),
            &text_of(input, "sourceRoot"),
        )))),
        "dropOneParent" => Some(success_outcome(serde_json::Value::String(drop_one_parent(
            &text_of(input, "text"),
            &text_of(input, "path"),
        )))),
        "reexportsOfTheFilesLeaving" => {
            let leaving: LeavingFiles = serde_json::from_value(input["leaving"].clone())
                .expect("leaving files match the typed record");
            Some(result_outcome(
                reexports_of_the_files_leaving(
                    dir,
                    &text_of(input, "oldFolder"),
                    &leaving,
                    &placements_of(input),
                ),
                dir,
            ))
        }
        "theCrateRootsTextOf" => {
            let leaving: Option<LeavingFiles> = optional_leaving(input, "leavingFiles");
            Some(result_outcome(
                the_crate_roots_text_of(&TheCrateRootsTextOfInput {
                    text: &text_of(input, "text"),
                    crate_root: dir,
                    old_folder: &text_of(input, "oldFolder"),
                    placements: &placements_of(input),
                    group: &group(),
                    the_folder_goes: input["theFolderGoes"].as_bool().unwrap_or(false),
                    leaving_files: leaving.as_ref(),
                }),
                dir,
            ))
        }
        _ => None,
    };
}
