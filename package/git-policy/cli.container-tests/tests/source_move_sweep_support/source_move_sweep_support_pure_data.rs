//! Test-only input data builders for pure fixture cases.

use git_policy_cli_container_tests::source_move_sweep_options::SweepWords;
use git_policy_cli_container_tests::source_placement::FolderTarget;
use git_policy_cli_container_tests::source_placement::PlacementData;
use git_policy_cli_container_tests::source_placement::PlacementRow;
use git_policy_cli_container_tests::source_placement_group_record::Library;
use git_policy_cli_container_tests::source_placement_group_record::Shelf;
use git_policy_cli_container_tests::source_placement_group_record::ShelfKind;
use git_policy_cli_container_tests::source_placement_group_record::TargetRow;
use git_policy_cli_container_tests::source_placement_group_record::TheGroupOfEachTargetFolder;
use serde_json::Map;
use serde_json::Value;
use std::collections::BTreeMap;

pub fn strings_of(value: &Value) -> Vec<String> {
    let mut texts: Vec<String> = Vec::new();
    if let Some(items) = value.as_array() {
        for item in items {
            texts.push(item.as_str().unwrap_or("").to_string());
        }
    }
    return texts;
}

pub fn string_array(items: &[String]) -> Value {
    let mut values: Vec<Value> = Vec::new();
    for item in items {
        values.push(Value::String(item.clone()));
    }
    return Value::Array(values);
}

pub fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        let _old = map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

pub fn number_value(value: usize) -> Value {
    return Value::from(u64::try_from(value).unwrap_or(u64::MAX));
}

pub fn placement_data_of(value: &Value) -> PlacementData {
    let mut placements: BTreeMap<String, PlacementRow> = BTreeMap::new();
    if let Some(object) = value.get("placements").and_then(Value::as_object) {
        for (module, row) in object {
            placements.insert(
                module.clone(),
                PlacementRow {
                    crate_name: row
                        .get("crate")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    folder: row
                        .get("folder")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    file: row
                        .get("file")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                },
            );
        }
    }
    let mut folder_placement: BTreeMap<String, Vec<FolderTarget>> = BTreeMap::new();
    if let Some(object) = value.get("folderPlacement").and_then(Value::as_object) {
        for (folder, targets) in object {
            let mut parsed: Vec<FolderTarget> = Vec::new();
            if let Some(items) = targets.as_array() {
                for target in items {
                    parsed.push(FolderTarget {
                        target: target
                            .get("target")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        files: usize::try_from(
                            target.get("files").and_then(Value::as_u64).unwrap_or(0),
                        )
                        .unwrap_or(0),
                    });
                }
            }
            folder_placement.insert(folder.clone(), parsed);
        }
    }
    return PlacementData {
        placements,
        folder_placement,
        new_target_folders: BTreeMap::new(),
        rows_whose_file_is_gone: Vec::new(),
        item_placements: BTreeMap::new(),
    };
}

pub fn group_of(value: &Value) -> Option<TheGroupOfEachTargetFolder> {
    if value.is_null() {
        return None;
    }
    let mut shelves: BTreeMap<String, Shelf> = BTreeMap::new();
    if let Some(object) = value.get("shelves").and_then(Value::as_object) {
        for (name, shelf) in object {
            shelves.insert(
                name.clone(),
                Shelf {
                    kind: if shelf.get("kind").and_then(Value::as_str) == Some("group") {
                        ShelfKind::Group
                    } else {
                        ShelfKind::Entry
                    },
                    purpose: shelf
                        .get("purpose")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    children: strings_of(shelf.get("children").unwrap_or(&Value::Null)),
                },
            );
        }
    }
    let mut libraries: BTreeMap<String, Library> = BTreeMap::new();
    if let Some(object) = value.get("libraries").and_then(Value::as_object) {
        for (name, library) in object {
            libraries.insert(
                name.clone(),
                Library {
                    spelled_as: library
                        .get("spelled_as")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    stands: library
                        .get("stands")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    holds_target_folders: library
                        .get("holds_target_folders")
                        .and_then(Value::as_bool)
                        .unwrap_or(false),
                },
            );
        }
    }
    let mut rows: BTreeMap<String, TargetRow> = BTreeMap::new();
    if let Some(object) = value.get("target_folders").and_then(Value::as_object) {
        for (key, row) in object {
            rows.insert(
                key.clone(),
                TargetRow {
                    crate_name: row
                        .get("crate")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    folder: row
                        .get("folder")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    stands_under: row
                        .get("stands_under")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    why: row
                        .get("why")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    what_it_holds: row
                        .get("what_it_holds")
                        .and_then(Value::as_str)
                        .map(str::to_string),
                },
            );
        }
    }
    return Some(TheGroupOfEachTargetFolder {
        shelves,
        libraries,
        rows,
    });
}

pub fn decided_of(value: &Value) -> Option<BTreeMap<String, PlacementRow>> {
    if value.is_null() || !value.is_object() {
        return None;
    }
    let mut rows: BTreeMap<String, PlacementRow> = BTreeMap::new();
    if let Some(object) = value.as_object() {
        for (key, row) in object {
            rows.insert(
                key.clone(),
                PlacementRow {
                    crate_name: row
                        .get("crate")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    folder: row
                        .get("folder")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                    file: row
                        .get("file")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string(),
                },
            );
        }
    }
    return Some(rows);
}

pub fn uses_of(value: &Value) -> BTreeMap<String, Vec<String>> {
    let mut uses: BTreeMap<String, Vec<String>> = BTreeMap::new();
    if let Some(pairs) = value.as_array() {
        for pair in pairs {
            let folder: String = pair
                .get(0)
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            let used: Vec<String> = strings_of(pair.get(1).unwrap_or(&Value::Null));
            let _old = uses.insert(folder, used);
        }
    }
    return uses;
}

pub fn options_value(words: &SweepWords) -> Value {
    let mut pairs: Vec<(&str, Value)> = vec![
        ("crate-root", Value::String(words.crate_root.clone())),
        (
            "repository-root",
            Value::String(words.repository_root.clone()),
        ),
        ("data", Value::String(words.data.clone())),
        ("decided", Value::String(words.decided.clone())),
        (
            "target-tree-files",
            Value::String(words.target_tree_files.clone()),
        ),
        ("beside-the-crate", string_array(&words.beside_the_crate)),
        ("dry-run", Value::Bool(words.dry_run)),
        (
            "message-prefix",
            Value::String(words.message_prefix.clone()),
        ),
    ];
    if let Some(lifts) = &words.lifts {
        pairs.push(("lifts", Value::String(lifts.clone())));
    }
    if let Some(group) = &words.group {
        pairs.push(("group", Value::String(group.clone())));
    }
    if let Some(check) = &words.check_command {
        pairs.push(("check-command", Value::String(check.clone())));
    }
    return object_of(vec![
        ("ok", Value::Bool(true)),
        ("values", object_of(pairs)),
    ]);
}
