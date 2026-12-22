//! The capture-case dispatcher that maps one fixture request to a Rust call.

use git_policy_cli_container_tests::source_move_visibility_link_moves::link_moves;
use git_policy_cli_container_tests::source_move_visibility_link_targets::is_a_link;
use git_policy_cli_container_tests::source_move_visibility_link_targets::links_already_aimed;
use git_policy_cli_container_tests::source_move_visibility_link_targets::refuse_taken_link_names;
use git_policy_cli_container_tests::source_move_visibility_links_of_a_move::folders_used;
use git_policy_cli_container_tests::source_move_visibility_links_of_a_move::uses_folder;
use git_policy_cli_container_tests::source_move_visibility_narrow_items::narrow_items_of;
use git_policy_cli_container_tests::source_move_visibility_restricted_fields::restricted_fields_of;
use git_policy_cli_container_tests::source_move_visibility_source_tree::entry_names_of;
use git_policy_cli_container_tests::source_move_visibility_source_tree::folders_under;
use git_policy_cli_container_tests::source_move_visibility_taken_targets::a_retired_index_whose_child_still_stands;
use git_policy_cli_container_tests::source_move_visibility_taken_targets::refuse_collisions;
use git_policy_cli_container_tests::source_move_visibility_types::LeavingFilesInput;
use git_policy_cli_container_tests::source_move_visibility_types::LinkMovesInput;
use git_policy_cli_container_tests::source_move_visibility_types::MovedPath;
use git_policy_cli_container_tests::source_move_visibility_types::PlacementAnswerInput;
use git_policy_cli_container_tests::source_move_visibility_types::SourceMoveVisibilityError;
use git_policy_cli_container_tests::source_move_visibility_types::VisibilityPlacement;
use git_policy_cli_container_tests::source_move_visibility_types::WidenedField;
use git_policy_cli_container_tests::source_move_visibility_types::WidenedItem;
use git_policy_cli_container_tests::source_move_visibility_widened_text::WidenedTextInput;
use git_policy_cli_container_tests::source_move_visibility_widened_text::widened_text_of;
use git_policy_cli_container_tests::source_move_visibility_widenings_of_move::widening_of_the_move;
use git_policy_cli_container_tests::source_move_visibility_widenings_of_move::widening_summary_of;
use git_policy_cli_container_tests::source_move_visibility_widenings_of_move::widenings_of;
use serde_json::Map;
use serde_json::Value;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::Path;
use std::path::PathBuf;

/// Build a JSON object from its key and value pairs without an unwrapping macro.
fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

/// Build a success outcome as the captured corpus records it.
fn success_outcome(value: Value) -> Value {
    return object_of(vec![
        ("ok", Value::Bool(true)),
        ("value", value),
    ]);
}

/// Build a refusal outcome as the captured corpus records it.
fn error_outcome(
    name: &str,
    message: &str,
) -> Value {
    return object_of(vec![
        ("ok", Value::Bool(false)),
        (
            "error",
            object_of(vec![
                ("name", Value::String(name.to_string())),
                ("message", Value::String(message.to_string())),
            ]),
        ),
    ]);
}

/// Read a JSON string map into a sorted map.
fn text_map_of(
    request: &Value,
    key: &str,
) -> BTreeMap<String, String> {
    let mut found: BTreeMap<String, String> = BTreeMap::new();
    let object = match request.get(key).and_then(Value::as_object) {
        Some(value) => value,
        None => return found,
    };
    for (name, value) in object {
        if let Some(text) = value.as_str() {
            found.insert(name.clone(), text.to_string());
        }
    }
    return found;
}

/// Read a JSON array of strings into a sorted set.
fn string_set_of(
    request: &Value,
    key: &str,
) -> Option<BTreeSet<String>> {
    let entries = request.get(key)?.as_array()?;
    let mut found: BTreeSet<String> = BTreeSet::new();
    for entry in entries {
        if let Some(text) = entry.as_str() {
            found.insert(text.to_string());
        }
    }
    return Some(found);
}

/// Parse one camelCase placement array from the request.
fn placements_of(request: &Value) -> Vec<VisibilityPlacement> {
    return serde_json::from_value(request["placements"].clone())
        .expect("placements are valid visibility placement records");
}

/// Parse one request value through serde into a typed record.
fn typed_of<T: serde::de::DeserializeOwned>(
    value: &Value,
    what: &str,
) -> T {
    return serde_json::from_value(value.clone())
        .unwrap_or_else(|error| panic!("{what} is valid: {error}"));
}

/// Serialize a typed successful answer into JSON.
fn value_of<T: serde::Serialize>(answer: &T) -> Value {
    return serde_json::to_value(answer).expect("answer serializes to JSON");
}

/// Run one operation and return the captured success-or-refusal shape.
pub(super) fn outcome_of(
    operation: &str,
    request: &Value,
    root: &Path,
) -> Value {
    let result: Result<Value, SourceMoveVisibilityError> = match operation {
        "narrowItemsOf" => {
            let text: &str = request["text"].as_str().expect("text is a string");
            Ok(value_of(&narrow_items_of(text)))
        }
        "restrictedFieldsOf" => {
            let text: &str = request["text"].as_str().expect("text is a string");
            Ok(value_of(&restricted_fields_of(text)))
        }
        "widenedTextOf" => {
            let text: &str = request["text"].as_str().expect("text is a string");
            let source: &str = request["source"].as_str().expect("source is a string");
            let placement: VisibilityPlacement = typed_of(&request["placement"], "placement");
            let folder_of: BTreeMap<String, String> = text_map_of(request, "folderOf");
            let old_source_text: BTreeMap<String, String> =
                text_map_of(request, "oldSourceText");
            let moved_sources: Option<BTreeSet<String>> = string_set_of(request, "movedSources");
            Ok(value_of(&widened_text_of(WidenedTextInput {
                text,
                source,
                target_folder: &placement.target_folder,
                folder_of: &folder_of,
                old_source_text: &old_source_text,
                moved_sources: moved_sources.as_ref(),
            })))
        }
        "wideningSummaryOf" => {
            let widened: Vec<WidenedItem> = typed_of(&request["widened"], "widened");
            let widened_fields: Vec<WidenedField> =
                typed_of(&request["widenedFields"], "widenedFields");
            Ok(value_of(&widening_summary_of(&widened, &widened_fields)))
        }
        "wideningsOf" => {
            let placements: Vec<VisibilityPlacement> = placements_of(request);
            let moved_sources: Option<BTreeSet<String>> = string_set_of(request, "movedSources");
            widenings_of(root, &placements, moved_sources.as_ref())
                .map(|answer| return value_of(&answer))
                .map_err(|error| return SourceMoveVisibilityError::refusal(error.to_string()))
        }
        "wideningOfTheMove" => {
            let placements: Vec<VisibilityPlacement> = placements_of(request);
            let moved_sources: Option<BTreeSet<String>> = string_set_of(request, "movedSources");
            widening_of_the_move(root, &placements, moved_sources.as_ref())
                .map(|answer| return value_of(&answer))
                .map_err(|error| return SourceMoveVisibilityError::refusal(error.to_string()))
        }
        "foldersUnder" => {
            let source_root: &str = request["sourceRoot"]
                .as_str()
                .expect("sourceRoot is a string");
            folders_under(root, source_root)
                .map(|folders| return value_of(&folders))
                .map_err(|error| return SourceMoveVisibilityError::refusal(error.to_string()))
        }
        "entryNamesOf" => {
            let folder: &str = request["folder"].as_str().expect("folder is a string");
            let folder_path: PathBuf = root.join(folder);
            entry_names_of(&folder_path)
                .map(|names| return value_of(&names))
                .map_err(|error| return SourceMoveVisibilityError::refusal(error.to_string()))
        }
        "foldersUsed" => {
            let placements: Vec<VisibilityPlacement> = placements_of(request);
            let new_source_text: BTreeMap<String, String> =
                text_map_of(request, "newSourceText");
            let old_folder: &str = request["oldFolder"]
                .as_str()
                .expect("oldFolder is a string");
            Ok(value_of(&folders_used(
                &placements,
                &new_source_text,
                old_folder,
            )))
        }
        "usesFolder" => {
            let new_source_text: BTreeMap<String, String> =
                text_map_of(request, "newSourceText");
            let folder: &str = request["folder"]
                .as_str()
                .expect("folder is a string");
            let target: &str = request["target"]
                .as_str()
                .expect("target is a string");
            let module_paths: BTreeMap<String, String> =
                text_map_of(request, "modulePaths");
            Ok(Value::Bool(uses_folder(
                &new_source_text,
                folder,
                target,
                &module_paths,
            )))
        }
        "linkMoves" => {
            let placements: Vec<VisibilityPlacement> = placements_of(request);
            let new_source_text: BTreeMap<String, String> =
                text_map_of(request, "newSourceText");
            let folder_paths: BTreeMap<String, String> =
                text_map_of(request, "folderPaths");
            let module_paths: BTreeMap<String, String> =
                text_map_of(request, "modulePaths");
            let leaving: Option<LeavingFilesInput> = match request.get("leaving") {
                Some(value) if !value.is_null() => {
                    Some(typed_of(value, "leaving"))
                }
                _ => None,
            };
            let input = LinkMovesInput {
                crate_root: root,
                source_folder: request["sourceFolder"]
                    .as_str()
                    .expect("sourceFolder is a string"),
                old_folder: request["oldFolder"]
                    .as_str()
                    .expect("oldFolder is a string"),
                placements: &placements,
                new_source_text: &new_source_text,
                source_root: request["sourceRoot"]
                    .as_str()
                    .expect("sourceRoot is a string"),
                folder_paths: &folder_paths,
                module_paths: &module_paths,
                level_take: request["levelTake"]
                    .as_bool()
                    .expect("levelTake is a boolean"),
                leaving: leaving.as_ref(),
            };
            link_moves(input)
                .map(|answer| return value_of(&answer))
                .map_err(|error| return SourceMoveVisibilityError::refusal(error.to_string()))
        }
        "refuseCollisions" => {
            let answer: PlacementAnswerInput = typed_of(&request["answer"], "answer");
            refuse_collisions(root, &answer.placements).map(|_| return Value::Null)
        }
        "aRetiredIndexWhoseChildStillStands" => {
            let answer: PlacementAnswerInput = typed_of(&request["answer"], "answer");
            a_retired_index_whose_child_still_stands(
                root,
                &answer.placements,
                &answer.retired_index_top_docs,
            )
            .map(|sentence| return Value::String(sentence))
        }
        "linksAlreadyAimed" => {
            let links: Vec<MovedPath> = typed_of(&request["links"], "links");
            let folder_paths: BTreeMap<String, String> =
                text_map_of(request, "folderPaths");
            links_already_aimed(
                root,
                &links,
                request["sourceFolder"]
                    .as_str()
                    .expect("sourceFolder is a string"),
                request["sourceRoot"]
                    .as_str()
                    .expect("sourceRoot is a string"),
                request["levelTake"]
                    .as_bool()
                    .expect("levelTake is a boolean"),
                &folder_paths,
            )
            .map(|kept| return value_of(&kept.into_iter().collect::<Vec<String>>()))
            .map_err(|error| return SourceMoveVisibilityError::refusal(error.to_string()))
        }
        "refuseTakenLinkNames" => {
            let moved: Vec<MovedPath> = typed_of(&request["moved"], "moved");
            refuse_taken_link_names(root, &moved).map(|_| return Value::Null)
        }
        "isALink" => {
            let path: &str = request["path"].as_str().expect("path is a string");
            Ok(Value::Bool(is_a_link(&root.join(path))))
        }
        other => panic!("unknown operation {other}"),
    };
    return match result {
        Ok(value) => success_outcome(value),
        Err(error) => {
            let root_text: String = root.to_string_lossy().into_owned();
            let message: String = error.message().replace(&root_text, "<crate>");
            error_outcome(error.name(), &message)
        }
    };
}
