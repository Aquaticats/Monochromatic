//! Mover record parsing for the split file placement fixture cases.

use super::split_file_placement_fixture_json::{
    mover_rows_of,
    object_of_field,
    optional_str,
    str_field,
    string_map_of,
    strings_of,
};
use git_policy_cli_container_tests::source_placement::{
    FolderTarget,
    PlacementData as MoverData,
};
use git_policy_cli_container_tests::source_placement_group_record::{
    Library,
    Shelf,
    ShelfKind,
    TargetRow,
    TheGroupOfEachTargetFolder,
};
use git_policy_cli_container_tests::split_file_placement::TheMoversReading;
use serde_json::Value;
use std::collections::BTreeMap;

fn group_of(value: &Value) -> TheGroupOfEachTargetFolder {
    let mut shelves: BTreeMap<String, Shelf> = BTreeMap::new();
    for (name, held) in object_of_field(value, "shelves") {
        let kind: ShelfKind = match str_field(held, "kind") {
            "group" => ShelfKind::Group,
            "entry" => ShelfKind::Entry,
            other => panic!("unknown shelf kind {other}"),
        };
        let _ = shelves.insert(
            name.clone(),
            Shelf {
                kind,
                purpose: str_field(held, "purpose").to_string(),
                children: strings_of(
                    held.get("children").expect("shelf children are present"),
                ),
            },
        );
    }
    let mut libraries: BTreeMap<String, Library> = BTreeMap::new();
    for (name, held) in object_of_field(value, "libraries") {
        let _ = libraries.insert(
            name.clone(),
            Library {
                spelled_as: str_field(held, "spelled_as").to_string(),
                stands: str_field(held, "stands").to_string(),
                holds_target_folders: held
                    .get("holds_target_folders")
                    .and_then(Value::as_bool)
                    .expect("library holds_target_folders is a bool"),
            },
        );
    }
    let mut rows: BTreeMap<String, TargetRow> = BTreeMap::new();
    for (key, held) in object_of_field(value, "rows") {
        let _ = rows.insert(
            key.clone(),
            TargetRow {
                crate_name: str_field(held, "crate").to_string(),
                folder: str_field(held, "folder").to_string(),
                stands_under: str_field(held, "stands_under").to_string(),
                why: str_field(held, "why").to_string(),
                what_it_holds: optional_str(held, "what_it_holds"),
            },
        );
    }
    return TheGroupOfEachTargetFolder {
        shelves,
        libraries,
        rows,
    };
}

fn mover_data_of(value: &Value) -> MoverData {
    let mut folder_placement: BTreeMap<String, Vec<FolderTarget>> = BTreeMap::new();
    for (folder, held) in object_of_field(value, "folderPlacement") {
        let targets: Vec<FolderTarget> = held
            .as_array()
            .expect("folder targets are an array")
            .iter()
            .map(|target| {
                return FolderTarget {
                    target: str_field(target, "target").to_string(),
                    files: target
                        .get("files")
                        .and_then(Value::as_u64)
                        .expect("folder target files is a number")
                        as usize,
                };
            })
            .collect();
        let _ = folder_placement.insert(folder.clone(), targets);
    }
    return MoverData {
        placements: mover_rows_of(
            value.get("placements").expect("mover placements are present"),
        ),
        folder_placement,
        new_target_folders: string_map_of(
            value
                .get("newTargetFolders")
                .expect("new target folders are present"),
        ),
        rows_whose_file_is_gone: strings_of(
            value
                .get("rowsWhoseFileIsGone")
                .expect("gone rows are present"),
        ),
        item_placements: string_map_of(
            value
                .get("itemPlacements")
                .expect("item placements are present"),
        ),
    };
}

pub(super) fn mover_of(value: &Value) -> TheMoversReading {
    let group: Option<TheGroupOfEachTargetFolder> = match value.get("group") {
        Some(held) if !held.is_null() => Some(group_of(held)),
        _ => None,
    };
    return TheMoversReading {
        data: mover_data_of(value.get("data").expect("mover data is present")),
        decided: mover_rows_of(
            value
                .get("decided")
                .expect("mover decided rows are present"),
        ),
        group,
        program_crate: str_field(value, "programCrate").to_string(),
        source_folder: str_field(value, "sourceFolder").to_string(),
    };
}
