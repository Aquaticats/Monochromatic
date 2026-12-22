//! Shared JSON readers for the split file placement fixture cases.

use git_policy_cli_container_tests::crate_loop_reading_steps::PlacementRow as SplitRow;
use git_policy_cli_container_tests::source_placement::PlacementRow as MoverRow;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{
    Path,
    PathBuf,
};

pub(super) fn fixture_cases_path() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/split-file-placement/cases.json");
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

pub(super) fn optional_str(
    value: &Value,
    field: &str,
) -> Option<String> {
    return value
        .get(field)
        .and_then(Value::as_str)
        .map(str::to_string);
}

pub(super) fn bool_field(
    value: &Value,
    field: &str,
) -> bool {
    return value
        .get(field)
        .and_then(Value::as_bool)
        .expect("fixture bool field is present");
}

pub(super) fn object_of_field<'a>(
    value: &'a Value,
    field: &str,
) -> &'a serde_json::Map<String, Value> {
    return value
        .get(field)
        .and_then(Value::as_object)
        .expect("fixture object field is present");
}

pub(super) fn strings_of(value: &Value) -> Vec<String> {
    return value
        .as_array()
        .expect("fixture strings are an array")
        .iter()
        .map(|entry| {
            return entry
                .as_str()
                .expect("fixture string entry is text")
                .to_string();
        })
        .collect();
}

pub(super) fn string_map_of(value: &Value) -> BTreeMap<String, String> {
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    for (key, held) in
        value.as_object().expect("fixture string map is an object")
    {
        let _ = out.insert(
            key.clone(),
            held.as_str()
                .expect("fixture string map value is text")
                .to_string(),
        );
    }
    return out;
}

pub(super) fn string_lists_of(value: &Value) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (key, held) in
        value.as_object().expect("fixture list map is an object")
    {
        let _ = out.insert(key.clone(), strings_of(held));
    }
    return out;
}

pub(super) fn split_row_of(value: &Value) -> SplitRow {
    return SplitRow {
        crate_name: str_field(value, "crate").to_string(),
        folder: str_field(value, "folder").to_string(),
        file: str_field(value, "file").to_string(),
    };
}

pub(super) fn split_rows_of(value: &Value) -> BTreeMap<String, SplitRow> {
    let mut out: BTreeMap<String, SplitRow> = BTreeMap::new();
    for (key, held) in value.as_object().expect("fixture rows are an object") {
        let _ = out.insert(key.clone(), split_row_of(held));
    }
    return out;
}

pub(super) fn mover_row_of(value: &Value) -> MoverRow {
    return MoverRow {
        crate_name: str_field(value, "crate").to_string(),
        folder: str_field(value, "folder").to_string(),
        file: str_field(value, "file").to_string(),
    };
}

pub(super) fn mover_rows_of(value: &Value) -> BTreeMap<String, MoverRow> {
    let mut out: BTreeMap<String, MoverRow> = BTreeMap::new();
    for (key, held) in value.as_object().expect("mover rows are an object") {
        let _ = out.insert(key.clone(), mover_row_of(held));
    }
    return out;
}

pub(super) fn str_of<'a>(
    value: &'a Value,
    field: &str,
) -> &'a str {
    return str_field(value, field);
}

pub(super) fn strings_of_field(value: &Value) -> Vec<String> {
    return strings_of(value);
}

pub(super) fn data_field<'a>(
    value: &'a Value,
    field: &str,
) -> &'a Value {
    return value.get(field).expect("fixture data field is present");
}
