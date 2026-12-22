//! JSON-to-record parsers for the source-move path fixture cases.

use git_policy_cli_container_tests::source_move_path_types::CarriedFolder;
use git_policy_cli_container_tests::source_move_path_types::MovedPath;
use git_policy_cli_container_tests::source_move_path_types::PathRewrite;
use git_policy_cli_container_tests::source_placement::FilePlacement;
use git_policy_cli_container_tests::source_placement::PlacementAnswer;
use git_policy_cli_container_tests::source_placement::RefusedFile;
use git_policy_cli_container_tests::source_placement::RetiredIndexTopDoc;
use git_policy_cli_container_tests::source_placement::SplitIndexPlacement;
use serde_json::Value;

/// Read one required string field.
fn text_of(
    value: &Value,
    key: &str,
) -> String {
    return value[key].as_str().expect("field is a string").to_string();
}

/// Read one optional string field.
fn optional_text_of(
    value: &Value,
    key: &str,
) -> Option<String> {
    return value
        .get(key)
        .and_then(Value::as_str)
        .map(|text| return text.to_string());
}

/// Read one string list field.
fn strings_of(
    value: &Value,
    key: &str,
) -> Vec<String> {
    return value[key]
        .as_array()
        .expect("field is a list")
        .iter()
        .map(|item| return item.as_str().expect("list item is a string").to_string())
        .collect();
}

/// Read one placement record.
pub(super) fn placement_of(value: &Value) -> FilePlacement {
    return FilePlacement {
        source: text_of(value, "source"),
        module: text_of(value, "module"),
        target: text_of(value, "target"),
        target_module: text_of(value, "targetModule"),
        target_folder: text_of(value, "targetFolder"),
        module_path: text_of(value, "modulePath"),
        shelf: optional_text_of(value, "shelf"),
        crate_name: text_of(value, "crate"),
        rule: text_of(value, "rule"),
    };
}

/// Read one placement list.
pub(super) fn placements_of(value: &Value) -> Vec<FilePlacement> {
    return value
        .as_array()
        .expect("placements is a list")
        .iter()
        .map(placement_of)
        .collect();
}

/// Read one split-index placement record.
fn split_index_of(value: &Value) -> SplitIndexPlacement {
    return SplitIndexPlacement {
        source: text_of(value, "source"),
        target_folder: text_of(value, "targetFolder"),
        target: text_of(value, "target"),
        module_path: text_of(value, "modulePath"),
        text: text_of(value, "text"),
        carried: strings_of(value, "carried"),
        reexported_names: strings_of(value, "reexportedNames"),
        old_paragraph: text_of(value, "oldParagraph"),
        old_note_after_the_list: text_of(value, "oldNoteAfterTheList"),
    };
}

/// Read one placement answer record.
pub fn placement_answer_of(value: &Value) -> PlacementAnswer {
    let refused: Vec<RefusedFile> = value["refused"]
        .as_array()
        .expect("refused is a list")
        .iter()
        .map(|item| {
            return RefusedFile {
                source: text_of(item, "source"),
                message: text_of(item, "message"),
            };
        })
        .collect();
    let split_indexes: Vec<SplitIndexPlacement> = value["splitIndexes"]
        .as_array()
        .expect("splitIndexes is a list")
        .iter()
        .map(split_index_of)
        .collect();
    let retired: Vec<RetiredIndexTopDoc> = value["retiredIndexTopDocs"]
        .as_array()
        .expect("retiredIndexTopDocs is a list")
        .iter()
        .map(|item| {
            return RetiredIndexTopDoc {
                source: text_of(item, "source"),
                folder: text_of(item, "folder"),
                children: strings_of(item, "children"),
                top_doc: text_of(item, "topDoc"),
            };
        })
        .collect();
    return PlacementAnswer {
        placements: placements_of(&value["placements"]),
        refused,
        target_folders: strings_of(value, "targetFolders"),
        split_indexes,
        removed_indexes: strings_of(value, "removedIndexes"),
        retired_index_top_docs: retired,
        reported_target_folders: strings_of(value, "reportedTargetFolders"),
    };
}

/// Read one path rewrite list.
pub(super) fn rewrites_of(value: &Value) -> Vec<PathRewrite> {
    return serde_json::from_value(value.clone()).expect("path rewrites parse");
}

/// Read one carried folder list.
pub(super) fn carried_of(value: &Value) -> Vec<CarriedFolder> {
    return serde_json::from_value(value.clone()).expect("carried folders parse");
}

/// Read one moved path list.
pub(super) fn moved_of(value: &Value) -> Vec<MovedPath> {
    return serde_json::from_value(value.clone()).expect("moved paths parse");
}

/// Read one ordered string pair list.
pub(super) fn pairs_of(value: &Value) -> Vec<(String, String)> {
    return serde_json::from_value(value.clone()).expect("string pairs parse");
}
