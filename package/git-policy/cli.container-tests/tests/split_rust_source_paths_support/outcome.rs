//! Operation dispatch for the committed split source path fixture cases.

use super::error_outcome;
use super::object_of;
use super::success_outcome;
use git_policy_cli_container_tests::crate_loop_reading_steps::PlacementRow;
use git_policy_cli_container_tests::split_rust_source_paths::{
    CrateSources,
    Declaration,
    WhereEachTargetFolderStandsReading,
    crate_and_path_of,
    declared_files_of,
    folder_of,
    is_old_index_file,
    is_placed_by_its_own_row,
    is_sidecar,
    module_chain_of,
    module_of,
    modules_standing_in_each_folder_of,
    subjects_of_sidecars,
    test_targets_of,
    where_each_target_folder_stands_of,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

// The strings of one JSON array field.
fn strings_of(value: &Value) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if let Some(items) = value.as_array() {
        for item in items {
            out.push(item.as_str().expect("item is a string").to_string());
        }
    }
    return out;
}

// Build one source walk record with relative entries under a root.
fn sources_in(
    child: &Value,
    root: &Path,
) -> CrateSources {
    let source_root = root.join(
        child["sourceRootRelative"]
            .as_str()
            .expect("sourceRootRelative is a string"),
    );
    let entries = child["sources"].as_array().expect("sources are a list");
    let mut sources: Vec<String> = Vec::new();
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    for entry in entries {
        let path = source_root.join(entry["path"].as_str().expect("path is a string"));
        let path_text: String = path.to_string_lossy().into_owned();
        let text: String = entry["text"]
            .as_str()
            .expect("text is a string")
            .to_string();
        sources.push(path_text.clone());
        let _ = texts.insert(path_text, text);
    }
    return CrateSources {
        files: sources.clone(),
        sources,
        texts,
    };
}

// Build one source walk from absolute synthetic paths in a case.
fn absolute_sources_of(child: &Value) -> CrateSources {
    let entries = child["sources"].as_array().expect("sources are a list");
    let mut sources: Vec<String> = Vec::new();
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    for entry in entries {
        let path: String = entry["path"]
            .as_str()
            .expect("path is a string")
            .to_string();
        let text: String = entry["text"]
            .as_str()
            .expect("text is a string")
            .to_string();
        sources.push(path.clone());
        let _ = texts.insert(path, text);
    }
    return CrateSources {
        files: sources.clone(),
        sources,
        texts,
    };
}

// Read one placement row from a case row object.
fn placement_row_of(value: &Value) -> PlacementRow {
    return PlacementRow {
        crate_name: value["crate"]
            .as_str()
            .expect("crate is a string")
            .to_string(),
        folder: value["folder"]
            .as_str()
            .expect("folder is a string")
            .to_string(),
        file: value["file"]
            .as_str()
            .expect("file is a string")
            .to_string(),
    };
}

// Run one operation's request and return its unnormalized outcome.
pub(super) fn outcome_of(
    operation: &str,
    child: &Value,
    root: &Path,
) -> Value {
    if operation == "sourcePathNames" {
        let paths: Vec<String> = strings_of(&child["paths"]);
        let module_names: Vec<Value> = paths
            .iter()
            .map(|path| return Value::String(module_of(path.as_str())))
            .collect();
        let old_indexes: Vec<Value> = paths
            .iter()
            .map(|path| return Value::Bool(is_old_index_file(path.as_str())))
            .collect();
        let sidecars: Vec<Value> = paths
            .iter()
            .map(|path| return Value::Bool(is_sidecar(path.as_str())))
            .collect();
        let folders: Vec<Value> = paths
            .iter()
            .map(|path| return Value::String(folder_of(path.as_str())))
            .collect();
        let placed: Vec<Value> = paths
            .iter()
            .map(|path| return Value::Bool(is_placed_by_its_own_row(path.as_str())))
            .collect();
        return success_outcome(object_of(vec![
            ("moduleOf", Value::Array(module_names)),
            ("isOldIndexFile", Value::Array(old_indexes)),
            ("isSidecar", Value::Array(sidecars)),
            ("folderOf", Value::Array(folders)),
            ("isPlacedByItsOwnRow", Value::Array(placed)),
        ]));
    }
    if operation == "crateAndPathOf" {
        let cases = child["cases"].as_array().expect("cases are a list");
        let mut values: Vec<Value> = Vec::new();
        for one in cases {
            let mut spelled: BTreeMap<String, String> = BTreeMap::new();
            for pair in one["crateOfSpelledFolder"]
                .as_array()
                .expect("pairs are a list")
            {
                let pair_values = pair.as_array().expect("pair is a list");
                let _ = spelled.insert(
                    pair_values[0].as_str().expect("folder is text").to_string(),
                    pair_values[1].as_str().expect("crate is text").to_string(),
                );
            }
            let answer = crate_and_path_of(
                one["pathUnderSource"].as_str().expect("path is a string"),
                &spelled,
            );
            values.push(serde_json::to_value(&answer).expect("crate and path serialize"));
        }
        return success_outcome(Value::Array(values));
    }
    if operation == "moduleChainOf" {
        let cases = child["cases"].as_array().expect("cases are a list");
        let mut values: Vec<Value> = Vec::new();
        for one in cases {
            let mut subjects: BTreeMap<String, Declaration> = BTreeMap::new();
            for pair in one["subjects"].as_array().expect("subjects are a list") {
                let pair_values = pair.as_array().expect("subject pair is a list");
                let declaration: Declaration =
                    serde_json::from_value(pair_values[1].clone()).expect("declaration parses");
                let _ = subjects.insert(
                    pair_values[0]
                        .as_str()
                        .expect("subject path is text")
                        .to_string(),
                    declaration,
                );
            }
            let chain: Vec<String> = module_chain_of(
                one["pathUnderSource"].as_str().expect("path is a string"),
                &subjects,
            );
            values.push(Value::Array(
                chain
                    .into_iter()
                    .map(|segment| return Value::String(segment))
                    .collect(),
            ));
        }
        return success_outcome(Value::Array(values));
    }
    if operation == "modulesStanding" {
        let sources: CrateSources = sources_in(child, root);
        let source_root = root.join(
            child["sourceRootRelative"]
                .as_str()
                .expect("sourceRootRelative is a string"),
        );
        let standing = modules_standing_in_each_folder_of(&sources, source_root.as_path());
        return success_outcome(serde_json::to_value(&standing).expect("standing serializes"));
    }
    if operation == "declaredFilesOf" {
        let sources: CrateSources = absolute_sources_of(child);
        let declared = declared_files_of(&sources);
        return success_outcome(serde_json::to_value(&declared).expect("declarations serialize"));
    }
    if operation == "subjectsOfSidecars" {
        let sources: CrateSources = absolute_sources_of(child);
        let mut under_of: BTreeMap<String, String> = BTreeMap::new();
        for pair in child["underOf"].as_array().expect("underOf is a list") {
            let pair_values = pair.as_array().expect("under pair is a list");
            let _ = under_of.insert(
                pair_values[0].as_str().expect("path is text").to_string(),
                pair_values[1]
                    .as_str()
                    .expect("under path is text")
                    .to_string(),
            );
        }
        let subjects = subjects_of_sidecars(&sources, &under_of);
        return success_outcome(serde_json::to_value(&subjects).expect("subjects serialize"));
    }
    if operation == "testTargetsOf" {
        return match test_targets_of(root) {
            Ok(targets) => {
                let values: Vec<Value> = targets
                    .into_iter()
                    .map(|target| return Value::String(target))
                    .collect();
                success_outcome(Value::Array(values))
            }
            Err(error) => error_outcome(error.name(), error.message()),
        };
    }
    if operation == "whereEachTargetFolderStandsOf" {
        return match where_each_target_folder_stands_of(root) {
            WhereEachTargetFolderStandsReading::Problem {
                problem,
            } => object_of(vec![
                ("ok", Value::Bool(false)),
                ("problem", Value::String(problem)),
            ]),
            WhereEachTargetFolderStandsReading::Stands {
                stands,
            } => {
                let mut standings: Vec<Value> = Vec::new();
                for row in child["rows"].as_array().expect("rows are a list") {
                    let standing = stands.standing_of(&placement_row_of(row));
                    standings.push(serde_json::to_value(&standing).expect("standing serializes"));
                }
                let spelled: Value = serde_json::to_value(stands.crate_of_spelled_folder())
                    .expect("spelled folders serialize");
                success_outcome(object_of(vec![
                    ("rows", Value::Number(serde_json::Number::from(stands.rows))),
                    ("crateOfSpelledFolder", spelled),
                    ("standings", Value::Array(standings)),
                ]))
            }
        };
    }
    if operation == "theMoversReadingOf" {
        return super::outcome_movers::movers_reading_outcome(child, root);
    }
    // What: a new case operation is a harness fault rather than an empty answer.
    panic!("unknown fixture operation {operation}");
}
