//! Placement tree and folder file parsing for the split file placement cases.

use super::split_file_placement_fixture_json::{
    bool_field,
    object_of_field,
    optional_str,
    str_field,
    string_lists_of,
    string_map_of,
    strings_of,
};
use git_policy_cli_container_tests::crate_loop_placement_data::TargetStands;
use git_policy_cli_container_tests::source_placement::SourceFile;
use git_policy_cli_container_tests::split_file_placement::{
    PlacementFolderFiles,
    PlacementTree,
    WhereEachTargetFolderStands,
};
use git_policy_cli_container_tests::split_rust_source_paths::{
    CrateSources,
    Declaration,
};
use serde_json::Value;
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::path::PathBuf;

pub(super) fn stands_of(value: &Value) -> WhereEachTargetFolderStands {
    let mut shelf_of: BTreeMap<String, String> = BTreeMap::new();
    for (key, shelf) in object_of_field(value, "shelfOf") {
        let _ = shelf_of.insert(
            key.clone(),
            shelf.as_str().expect("shelf is text").to_string(),
        );
    }
    let mut crate_of_spelled_folder: BTreeMap<String, String> = BTreeMap::new();
    for (spelled, crate_name) in object_of_field(value, "crateOfSpelledFolder") {
        let _ = crate_of_spelled_folder.insert(
            spelled.clone(),
            crate_name.as_str().expect("crate name is text").to_string(),
        );
    }
    let mut lifted_crates: BTreeSet<String> = BTreeSet::new();
    for entry in value
        .get("liftedCrates")
        .and_then(Value::as_array)
        .expect("lifted crates are an array")
    {
        let _ = lifted_crates.insert(
            entry.as_str().expect("lifted crate is text").to_string(),
        );
    }
    let rows: usize = value
        .get("rows")
        .and_then(Value::as_u64)
        .expect("stands rows is a number") as usize;
    return WhereEachTargetFolderStands {
        stands: TargetStands {
            shelf_of,
            crate_of_spelled_folder,
            lifted_crates,
        },
        rows,
    };
}

fn declaration_of(value: &Value) -> Declaration {
    return Declaration {
        declaring_file: str_field(value, "declaringFile").to_string(),
        module: optional_str(value, "module"),
    };
}

fn tree_of(value: &Value) -> PlacementTree {
    let mut subjects: BTreeMap<String, Declaration> = BTreeMap::new();
    for (under, held) in object_of_field(value, "subjects") {
        let _ = subjects.insert(under.clone(), declaration_of(held));
    }
    let paths: BTreeSet<String> =
        strings_of(value.get("paths").expect("tree paths are present"))
            .into_iter()
            .collect();
    let sources_value = value.get("sources").expect("tree sources are present");
    let sources = CrateSources {
        files: strings_of(
            sources_value
                .get("files")
                .expect("source files are present"),
        ),
        sources: strings_of(
            sources_value
                .get("sources")
                .expect("source list is present"),
        ),
        texts: string_map_of(
            sources_value
                .get("texts")
                .expect("source texts are present"),
        ),
    };
    let mut declarers: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (name, held) in object_of_field(value, "declarers") {
        let _ = declarers.insert(name.clone(), strings_of(held));
    }
    return PlacementTree {
        standing: string_lists_of(
            value.get("standing").expect("tree standing is present"),
        ),
        subjects,
        paths,
        sources,
        source_root: PathBuf::from(str_field(value, "sourceRoot")),
        declarers,
    };
}

fn source_file_of(value: &Value) -> SourceFile {
    return SourceFile {
        path: str_field(value, "path").to_string(),
        module: str_field(value, "module").to_string(),
        text: str_field(value, "text").to_string(),
        sidecar: bool_field(value, "sidecar"),
        test_target: bool_field(value, "testTarget"),
        declared_by: strings_of(
            value
                .get("declaredBy")
                .expect("declaredBy is present"),
        ),
    };
}

fn files_of(value: &Value) -> PlacementFolderFiles {
    let mut own: BTreeMap<String, Vec<SourceFile>> = BTreeMap::new();
    for (folder, held) in object_of_field(value, "own") {
        let list: Vec<SourceFile> = held
            .as_array()
            .expect("own files are an array")
            .iter()
            .map(source_file_of)
            .collect();
        let _ = own.insert(folder.clone(), list);
    }
    let mut below: BTreeMap<String, Vec<SourceFile>> = BTreeMap::new();
    for (folder, held) in object_of_field(value, "below") {
        let list: Vec<SourceFile> = held
            .as_array()
            .expect("below files are an array")
            .iter()
            .map(source_file_of)
            .collect();
        let _ = below.insert(folder.clone(), list);
    }
    return PlacementFolderFiles {
        own,
        below,
    };
}

pub(super) fn tree_option_of(value: &Value) -> Option<PlacementTree> {
    return match value.get("tree") {
        Some(held) if !held.is_null() => Some(tree_of(held)),
        _ => None,
    };
}

pub(super) fn files_option_of(value: &Value) -> Option<PlacementFolderFiles> {
    return match value.get("files") {
        Some(held) if !held.is_null() => Some(files_of(held)),
        _ => None,
    };
}
