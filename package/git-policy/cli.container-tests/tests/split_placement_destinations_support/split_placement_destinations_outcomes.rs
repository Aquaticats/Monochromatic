//! Operation outcomes for the split placement destination fixture cases.

use super::split_placement_destinations_fixture_values::{
    data_from_value,
    folded_from_value,
    has_standing,
    lists_value,
    object_of,
    optional_value,
    row_from_value,
    row_value,
    rows_value,
    standing_from_input,
    stands_from_value,
    str_field,
    strings_from_value,
};
use git_policy_cli_container_tests::crate_loop_placement_data::PlacementData;
use git_policy_cli_container_tests::crate_loop_reading_steps::PlacementRow;
use git_policy_cli_container_tests::split_placement_destinations::{
    PlacementFaults,
    PlacementIndex,
    RowKind,
    crate_of_row,
    faults_of,
    folder_name_of,
    last_name_of,
    one_target_of,
    place_of,
    placement_in,
    placement_index_in,
    spelled_folder_of,
    split_from,
    standing_key,
    target_folder_under_source,
    target_path_of,
    whole_folder_at_of,
};
use serde_json::Value;

fn index_value(index: &PlacementIndex) -> Value {
    return object_of(vec![
        ("plannedAt", rows_value(&index.planned_at)),
        ("decidedAt", rows_value(&index.decided_at)),
        ("plannedInFolder", lists_value(&index.planned_in_folder)),
        ("wholeFolderAt", rows_value(&index.whole_folder_at)),
        ("level", Value::String(index.level.clone())),
    ]);
}

fn faults_value(faults: &PlacementFaults) -> Value {
    let rows: Vec<Value> = faults
        .rows_at_neither_end
        .iter()
        .map(|entry| {
            let kind: &'static str = match entry.kind {
                RowKind::Planning => RowKind::Planning.text(),
                RowKind::Decided => RowKind::Decided.text(),
            };
            return object_of(vec![
                ("kind", Value::String(kind.to_string())),
                ("key", Value::String(entry.key.clone())),
                ("row", row_value(&entry.row)),
            ]);
        })
        .collect();
    let places: Vec<Value> = faults
        .places_two_rows_name
        .iter()
        .map(|entry| {
            let keys: Vec<Value> = entry
                .rows
                .iter()
                .map(|key| return Value::String(key.clone()))
                .collect();
            return object_of(vec![
                ("place", Value::String(entry.place.clone())),
                ("rows", Value::Array(keys)),
            ]);
        })
        .collect();
    return object_of(vec![
        ("rowsAtNeitherEnd", Value::Array(rows)),
        ("placesTwoRowsName", Value::Array(places)),
    ]);
}

fn standing_slice_from_input<'a>(
    input: &'a Value,
    standing: &'a [String],
) -> Option<&'a [String]> {
    if has_standing(input) {
        return Some(standing);
    }
    return None;
}

fn split_value(
    data: &PlacementData,
    input: &Value,
) -> Value {
    let index: PlacementIndex = placement_index_in(data);
    let module: &str = str_field(input, "module");
    let folder: &str = str_field(input, "folder");
    let standing: Vec<String> = standing_from_input(input);
    let standing_slice: Option<&[String]> = standing_slice_from_input(input, &standing);
    let answer = split_from(data, &index, module, folder, standing_slice);
    return match answer {
        Some(found) => object_of(vec![
            ("name", Value::String(found.name)),
            ("row", row_value(&found.row)),
        ]),
        None => object_of(Vec::new()),
    };
}

fn placement_value(
    data: &PlacementData,
    input: &Value,
) -> Value {
    let index: PlacementIndex = placement_index_in(data);
    let path_under_source: &str = str_field(input, "pathUnderSource");
    let standing: Vec<String> = standing_from_input(input);
    let standing_slice: Option<&[String]> = standing_slice_from_input(input, &standing);
    let answer = placement_in(data, &index, path_under_source, standing_slice);
    return match answer {
        Some(found) => object_of(vec![
            ("row", row_value(&found.row)),
            ("rule", Value::String(found.rule.text())),
        ]),
        None => object_of(Vec::new()),
    };
}

pub(super) fn outcome_of(case: &Value) -> Value {
    let operation: &str = str_field(case, "operation");
    let input: &Value = case.get("input").expect("case input is present");
    return match operation {
        "folderNameOf" => object_of(vec![(
            "value",
            Value::String(folder_name_of(str_field(input, "folder"))),
        )]),
        "standingKeyOf" => object_of(vec![(
            "value",
            Value::String(standing_key(
                str_field(input, "folder"),
                str_field(input, "file"),
            )),
        )]),
        "spelledFolderOf" => {
            let stands = stands_from_value(input.get("stands").expect("stands is present"))
                .expect("stands are present");
            let answer = spelled_folder_of(str_field(input, "crate"), &stands);
            return object_of(optional_value("spelled", answer));
        }
        "targetFolderUnderSource" => {
            let row: PlacementRow = row_from_value(input.get("row").expect("row is present"));
            let stands = stands_from_value(input.get("stands").expect("stands is present"))
                .expect("stands are present");
            let answer = target_folder_under_source(&row, &stands);
            return object_of(optional_value("path", answer));
        }
        "wholeFolderAtOf" => {
            let data: PlacementData =
                data_from_value(input.get("data").expect("data is present"));
            let found = whole_folder_at_of(&data);
            return object_of(vec![("value", rows_value(&found))]);
        }
        "placementIndexIn" => {
            let data: PlacementData =
                data_from_value(input.get("data").expect("data is present"));
            let index: PlacementIndex = placement_index_in(&data);
            return object_of(vec![("value", index_value(&index))]);
        }
        "splitFrom" => {
            let data: PlacementData =
                data_from_value(input.get("data").expect("data is present"));
            return split_value(&data, input);
        }
        "oneTargetOf" => {
            let data: PlacementData =
                data_from_value(input.get("data").expect("data is present"));
            let answer = one_target_of(
                &data,
                str_field(input, "folder"),
                str_field(input, "level"),
            );
            return match answer {
                Some(row) => object_of(vec![("row", row_value(&row))]),
                None => object_of(Vec::new()),
            };
        }
        "placeOf" => {
            let place = place_of(str_field(input, "pathUnderSource"));
            return object_of(vec![(
                "value",
                object_of(vec![
                    ("folder", Value::String(place.folder)),
                    ("file", Value::String(place.file)),
                ]),
            )]);
        }
        "placementIn" => {
            let data: PlacementData =
                data_from_value(input.get("data").expect("data is present"));
            return placement_value(&data, input);
        }
        "targetPathOf" => {
            let row: PlacementRow = row_from_value(input.get("row").expect("row is present"));
            let stands = stands_from_value(input.get("stands").expect("stands is present"))
                .expect("stands are present");
            let target = target_path_of(&row, &stands);
            let mut pairs: Vec<(&str, Value)> = vec![
                ("folder", Value::String(target.folder)),
                ("file", Value::String(target.file)),
            ];
            pairs.extend(optional_value("missing", target.missing));
            return object_of(pairs);
        }
        "crateOfRow" => {
            let row: PlacementRow = row_from_value(input.get("row").expect("row is present"));
            let folded = folded_from_value(input.get("folded").expect("folded is present"));
            return object_of(vec![(
                "value",
                Value::String(crate_of_row(&row, &folded)),
            )]);
        }
        "lastNameOf" => object_of(vec![(
            "value",
            Value::String(last_name_of(str_field(input, "path"))),
        )]),
        "faultsOf" => {
            let data: PlacementData =
                data_from_value(input.get("data").expect("data is present"));
            let paths: Vec<String> = strings_from_value(
                input.get("pathsUnderSource").expect("paths are present"),
            );
            let faults = faults_of(&data, paths.as_slice());
            return object_of(vec![("value", faults_value(&faults))]);
        }
        other => panic!("unknown fixture operation {other}"),
    };
}
