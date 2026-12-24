//! Fixture value parsing and JSON building for the split placement destination cases.

use git_policy_cli_container_tests::crate_loop_placement_data::{
    PlacementData,
    TargetStands,
};
use git_policy_cli_container_tests::crate_loop_reading_steps::PlacementRow;
use serde_json::{
    Map,
    Value,
};
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::path::{
    Path,
    PathBuf,
};

pub(super) fn fixture_cases_path() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/split-placement-destinations/cases.json");
}

pub(super) fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        let _ = map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

pub(super) fn str_field<'a>(
    value: &'a Value,
    field: &str,
) -> &'a str {
    return value
        .get(field)
        .and_then(Value::as_str)
        .expect("fixture string field is present");
}

pub(super) fn row_from_value(value: &Value) -> PlacementRow {
    return PlacementRow {
        crate_name: str_field(value, "crate").to_string(),
        folder: str_field(value, "folder").to_string(),
        file: str_field(value, "file").to_string(),
    };
}

pub(super) fn row_value(row: &PlacementRow) -> Value {
    return object_of(vec![
        ("crate", Value::String(row.crate_name.clone())),
        ("folder", Value::String(row.folder.clone())),
        ("file", Value::String(row.file.clone())),
    ]);
}

fn rows_from_value(value: &Value) -> BTreeMap<String, PlacementRow> {
    let mut rows: BTreeMap<String, PlacementRow> = BTreeMap::new();
    let object = value.as_object().expect("fixture rows are an object");
    for (key, row) in object {
        let _ = rows.insert(key.clone(), row_from_value(row));
    }
    return rows;
}

pub(super) fn rows_value(rows: &BTreeMap<String, PlacementRow>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, row) in rows {
        let _ = map.insert(key.clone(), row_value(row));
    }
    return Value::Object(map);
}

pub(super) fn lists_value(lists: &BTreeMap<String, Vec<String>>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, entries) in lists {
        let values: Vec<Value> = entries
            .iter()
            .map(|entry| return Value::String(entry.clone()))
            .collect();
        let _ = map.insert(key.clone(), Value::Array(values));
    }
    return Value::Object(map);
}

pub(super) fn stands_from_value(value: &Value) -> Option<TargetStands> {
    if value.is_null() {
        return None;
    }
    let mut stands: TargetStands = TargetStands::default();
    let shelves = value
        .get("shelfOf")
        .and_then(Value::as_object)
        .expect("shelfOf is an object");
    for (key, shelf) in shelves {
        let text = shelf.as_str().expect("shelf is a string");
        let _ = stands.shelf_of.insert(key.clone(), text.to_string());
    }
    let crates = value
        .get("crateOfSpelledFolder")
        .and_then(Value::as_object)
        .expect("crateOfSpelledFolder is an object");
    for (spelled, crate_name) in crates {
        let text = crate_name.as_str().expect("crate name is a string");
        let _ = stands
            .crate_of_spelled_folder
            .insert(spelled.clone(), text.to_string());
    }
    let lifted = value
        .get("liftedCrates")
        .and_then(Value::as_array)
        .expect("liftedCrates is an array");
    for entry in lifted {
        let text = entry.as_str().expect("lifted crate is a string");
        let _ = stands.lifted_crates.insert(text.to_string());
    }
    return Some(stands);
}

pub(super) fn strings_from_value(value: &Value) -> Vec<String> {
    return value
        .as_array()
        .expect("fixture strings are an array")
        .iter()
        .map(|entry| return entry.as_str().expect("entry is a string").to_string())
        .collect();
}

pub(super) fn data_from_value(value: &Value) -> PlacementData {
    let placements: BTreeMap<String, PlacementRow> =
        rows_from_value(value.get("placements").expect("placements is present"));
    let mut folder_targets: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let folder_object = value
        .get("folderTargets")
        .and_then(Value::as_object)
        .expect("folderTargets is an object");
    for (folder, targets) in folder_object {
        let _ = folder_targets.insert(folder.clone(), strings_from_value(targets));
    }
    let decided: BTreeMap<String, PlacementRow> =
        rows_from_value(value.get("decided").expect("decided is present"));
    let stands: Option<TargetStands> =
        stands_from_value(value.get("stands").expect("stands is present"));
    let level: String = str_field(value, "level").to_string();
    return PlacementData {
        placements,
        folder_targets,
        decided,
        stands,
        level,
    };
}

pub(super) fn optional_value(
    key: &'static str,
    value: Option<String>,
) -> Vec<(&'static str, Value)> {
    return match value {
        Some(found) => vec![(key, Value::String(found))],
        None => Vec::new(),
    };
}

pub(super) fn standing_from_input(input: &Value) -> Vec<String> {
    return match input.get("standing") {
        Some(value) => strings_from_value(value),
        None => Vec::new(),
    };
}

pub(super) fn has_standing(input: &Value) -> bool {
    return input.get("standing").is_some();
}

pub(super) fn folded_from_value(value: &Value) -> BTreeSet<String> {
    return strings_from_value(value).into_iter().collect();
}
