//! Operation outcomes for the split file placement fixture cases.

use super::object_of;
use super::split_file_placement_fixture_facts::{
    files_option_of,
    tree_option_of,
};
use super::split_file_placement_fixture_json::{
    data_field,
    str_of,
    strings_of_field,
};
use super::split_file_placement_fixture_values::data_of;
use git_policy_cli_container_tests::split_file_placement::{
    PlacementError,
    PlacementOfFile,
    PlacementsInput,
    WhereEachTargetFolderStands,
    key_of_standing_path,
    level_of_data_paths,
    placements_in,
    standing_twice_under,
};
use serde_json::Value;
use std::collections::BTreeSet;

fn placement_row_value(
    row: &git_policy_cli_container_tests::split_file_placement::PlacementRow,
) -> Value {
    return object_of(vec![
        ("crate", Value::String(row.crate_name.clone())),
        ("folder", Value::String(row.folder.clone())),
        ("file", Value::String(row.file.clone())),
    ]);
}

fn placement_answer_value(answer: &PlacementOfFile) -> Value {
    let mut pairs: Vec<(&str, Value)> = vec![("ok", Value::Bool(true))];
    if let Some(row) = &answer.row {
        pairs.push(("row", placement_row_value(row)));
    }
    if let Some(rule) = &answer.rule {
        pairs.push(("rule", Value::String(rule.text())));
    }
    return object_of(pairs);
}

fn placement_error_value(error: &PlacementError) -> Value {
    return object_of(vec![
        ("ok", Value::Bool(false)),
        (
            "error",
            object_of(vec![
                ("name", Value::String(error.name().to_string())),
                ("message", Value::String(error.message())),
            ]),
        ),
    ]);
}

fn stands_value(stands: &WhereEachTargetFolderStands) -> Value {
    let mut shelf_of: serde_json::Map<String, Value> = serde_json::Map::new();
    for (key, shelf) in &stands.stands.shelf_of {
        let _ = shelf_of.insert(key.clone(), Value::String(shelf.clone()));
    }
    let mut spelled: serde_json::Map<String, Value> = serde_json::Map::new();
    for (folder, crate_name) in &stands.stands.crate_of_spelled_folder {
        let _ = spelled.insert(
            folder.clone(),
            Value::String(crate_name.clone()),
        );
    }
    let lifted: Vec<Value> = stands
        .stands
        .lifted_crates
        .iter()
        .map(|crate_name| return Value::String(crate_name.clone()))
        .collect();
    return object_of(vec![
        ("shelfOf", Value::Object(shelf_of)),
        ("crateOfSpelledFolder", Value::Object(spelled)),
        ("liftedCrates", Value::Array(lifted)),
        ("rows", Value::Number(stands.rows.into())),
    ]);
}

fn placements_outcome(input: &Value) -> Value {
    let data = data_of(data_field(input, "data"));
    let tree = tree_option_of(input);
    // Compare the folder lists to the capture separately. Production callers pass the tree alone.
    if let Some(expected) = files_option_of(input) {
        let facts = tree.as_ref().or(data.tree.as_ref()).expect("folder lists need tree facts");
        let targets = data.test_targets.clone().unwrap_or_default();
        let actual = git_policy_cli_container_tests::split_placement_tree::files_of_each_folder_of(
            facts,
            &targets,
        );
        assert_eq!(actual.own, expected.own, "files in each source folder");
        assert_eq!(actual.below, expected.below, "files in the subtree of each folder");
    }
    let placements = match placements_in(PlacementsInput {
        data: &data,
        tree: tree.as_ref(),
        files: None,
    }) {
        Ok(found) => found,
        Err(error) => {
            return object_of(vec![
                ("ok", Value::Bool(false)),
                (
                    "error",
                    object_of(vec![
                        ("name", Value::String(error.name().to_string())),
                        ("message", Value::String(error.message())),
                    ]),
                ),
            ]);
        }
    };
    let queries = input
        .get("queries")
        .and_then(Value::as_array)
        .expect("placement queries are an array");
    let mut answers: Vec<Value> = Vec::new();
    for query in queries {
        let kind: &str = str_of(query, "kind");
        let path: &str = str_of(query, "pathUnderSource");
        let answer: Value = if kind == "rowOf" {
            match placements.row_of(path) {
                Ok(found) => placement_answer_value(&found),
                Err(error) => placement_error_value(&error),
            }
        } else {
            placement_answer_value(&placements.row_of_the_file_standing_here(path))
        };
        answers.push(answer);
    }
    let mut pairs: Vec<(&str, Value)> = vec![("answers", Value::Array(answers))];
    if let Some(stands) = placements.stands() {
        pairs.push(("stands", stands_value(stands)));
    }
    return object_of(vec![
        ("ok", Value::Bool(true)),
        ("value", object_of(pairs)),
    ]);
}

pub(super) fn outcome_of(case: &Value) -> Value {
    let operation: &str = str_of(case, "operation");
    let input: &Value = case.get("input").expect("case input is present");
    if operation == "levelOfDataPaths" {
        let data = data_of(data_field(input, "data"));
        return object_of(vec![
            ("ok", Value::Bool(true)),
            (
                "value",
                object_of(vec![(
                    "value",
                    Value::String(level_of_data_paths(&data)),
                )]),
            ),
        ]);
    }
    if operation == "keyOfStandingPath" {
        return object_of(vec![
            ("ok", Value::Bool(true)),
            (
                "value",
                object_of(vec![(
                    "value",
                    Value::String(key_of_standing_path(
                        str_of(input, "pathUnderSource"),
                        str_of(input, "level"),
                    )),
                )]),
            ),
        ]);
    }
    if operation == "standingTwiceUnder" {
        let paths: BTreeSet<String> = strings_of_field(
            input.get("paths").expect("paths are present"),
        )
        .into_iter()
        .collect();
        let answer = standing_twice_under(
            str_of(input, "pathUnderSource"),
            str_of(input, "level"),
            &paths,
        );
        let value: Value = match answer {
            Some(under_the_level) => object_of(vec![(
                "underTheLevel",
                Value::String(under_the_level),
            )]),
            None => object_of(Vec::new()),
        };
        return object_of(vec![
            ("ok", Value::Bool(true)),
            ("value", value),
        ]);
    }
    if operation == "placementsIn" {
        return placements_outcome(input);
    }
    panic!("unknown fixture operation {operation}");
}
