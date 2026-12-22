//! Operation dispatch for the committed source-layout fixture cases.

use git_policy_cli_container_tests::source_layout::{
    read_source_layout,
    under_source_root,
};
use git_policy_cli_container_tests::source_layout_crate_names::{
    data_crate_names,
    program_crate,
};
use git_policy_cli_container_tests::source_layout_jsonc_configuration::configuration_blocks_of;
use git_policy_cli_container_tests::source_layout_layout_block::{
    allow_list_of,
    block_of,
    crate_glob_of,
    faults_of_block,
    list_stands,
    packages_of,
    rule_of,
};
use git_policy_cli_container_tests::source_layout_layout_blocks::{
    COVERED_PACKAGES,
    layout_blocks_reading_of,
};
use git_policy_cli_container_tests::source_layout_lifted_crates::read_lifted_crates;
use git_policy_cli_container_tests::source_layout_manifest_paths::manifest_paths;
use git_policy_cli_container_tests::source_layout_repair_library_tests::library_test_files_of;
use git_policy_cli_container_tests::source_layout_repair_placings::placings_of_files_named;
use git_policy_cli_container_tests::source_layout_rust_module::rust_source_file_of_module;
use git_policy_cli_container_tests::source_layout_source_folder::source_folder;
use git_policy_cli_container_tests::source_layout_source_tree::source_tree_files;
use serde_json::Map;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;

use super::error_outcome;
use super::success_outcome;

// Resolve one request path against the disposable fixture root.
fn resolved(
    dir: &Path,
    text: &str,
) -> PathBuf {
    let path: PathBuf = PathBuf::from(text);
    if path.is_absolute() {
        return path;
    }
    return dir.join(path);
}

// The strings of one JSON array field.
fn strings_of(value: &Value) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if let Some(items) = value.as_array() {
        for item in items {
            if let Some(text) = item.as_str() {
                out.push(text.to_string());
            }
        }
    }
    return out;
}

// The rule map of one JSON object field.
fn rules_of(value: &Value) -> BTreeMap<String, Value> {
    let mut rules: BTreeMap<String, Value> = BTreeMap::new();
    if let Some(map) = value.as_object() {
        for (key, held) in map {
            let _ = rules.insert(key.clone(), held.clone());
        }
    }
    return rules;
}

// A successful JSON value from a serializable answer.
fn serialized<T: serde::Serialize>(value: &T) -> Value {
    return serde_json::to_value(value).expect("answer serializes");
}

/// Run one captured case's operation and return its normalized outcome.
pub(super) fn outcome_of(
    operation: &str,
    child: &Value,
    dir: &Path,
    repository: &Path,
) -> Value {
    match operation {
        "manifestPaths" => {
            let text: &str = child["text"].as_str().expect("text is a string");
            return success_outcome(serialized(&manifest_paths(text)));
        }
        "sourceFolder" => {
            let paths: Vec<String> = strings_of(&child["paths"]);
            return match source_folder(&paths) {
                Ok(value) => success_outcome(Value::String(value)),
                Err(error) => error_outcome(error.name(), error.message()),
            };
        }
        "programCrate" => {
            let data_crates: Vec<String> = strings_of(&child["dataCrates"]);
            let lifted: Vec<String> = strings_of(&child["lifts"]["lifted"]);
            let folded: Vec<String> = strings_of(&child["lifts"]["folded"]);
            return match program_crate(&data_crates, &lifted, &folded) {
                Ok(value) => success_outcome(Value::String(value)),
                Err(error) => error_outcome(error.name(), error.message()),
            };
        }
        "dataCrateNames" => {
            let mut placement_crates: Vec<&str> = Vec::new();
            if let Some(rows) = child["placements"].as_array() {
                for row in rows {
                    placement_crates.push(
                        row["row"]["crate"]
                            .as_str()
                            .expect("row crate is a string"),
                    );
                }
            }
            let mut folder_targets: Vec<&str> = Vec::new();
            if let Some(folders) = child["folderPlacement"].as_array() {
                for folder in folders {
                    if let Some(targets) = folder["targets"].as_array() {
                        for target in targets {
                            folder_targets.push(
                                target["target"]
                                    .as_str()
                                    .expect("target is a string"),
                            );
                        }
                    }
                }
            }
            return success_outcome(serialized(&data_crate_names(
                &placement_crates,
                &folder_targets,
            )));
        }
        "readLiftedCrates" => {
            let path: PathBuf = resolved(
                dir,
                child["path"].as_str().expect("path is a string"),
            );
            return match read_lifted_crates(&path) {
                Ok(value) => success_outcome(serialized(&value)),
                Err(error) => error_outcome(error.name(), error.message().as_str()),
            };
        }
        "readSourceLayout" => {
            let crate_root: PathBuf = resolved(
                dir,
                child["crateRoot"].as_str().expect("crateRoot is a string"),
            );
            let data_path: PathBuf = resolved(
                dir,
                child["dataPath"].as_str().expect("dataPath is a string"),
            );
            let lifts_path: PathBuf = resolved(
                dir,
                child["liftsPath"].as_str().expect("liftsPath is a string"),
            );
            return match read_source_layout(&crate_root, &data_path, &lifts_path) {
                Ok(value) => success_outcome(serialized(&value)),
                Err(error) => error_outcome(error.name(), error.message().as_str()),
            };
        }
        "underSourceRoot" => {
            let source: &str = child["sourceFolder"]
                .as_str()
                .expect("sourceFolder is a string");
            let path: &str = child["path"].as_str().expect("path is a string");
            return success_outcome(Value::String(under_source_root(source, path)));
        }
        "sourceTreeFiles" => {
            return match source_tree_files(dir) {
                Ok(files) => {
                    let values: Vec<Value> = files
                        .iter()
                        .map(|path| {
                            return Value::String(path.to_string_lossy().into_owned());
                        })
                        .collect();
                    success_outcome(Value::Array(values))
                }
                Err(error) => error_outcome("Error", error.to_string().as_str()),
            };
        }
        "rustSourceFileOfModule" => {
            let module: &str = child["module"].as_str().expect("module is a string");
            return match rust_source_file_of_module(dir, module) {
                Ok(value) => success_outcome(serialized(&value)),
                Err(error) => error_outcome(error.name(), error.message().as_str()),
            };
        }
        "blockOf" => {
            return success_outcome(serialized(&block_of(&child["value"])));
        }
        "ruleOf" => {
            let rules: BTreeMap<String, Value> = rules_of(&child["rules"]);
            let code: &str = child["code"].as_str().expect("code is a string");
            return success_outcome(serialized(&rule_of(&rules, code)));
        }
        "packagesOf" => {
            let files: Vec<String> = strings_of(&child["files"]);
            return success_outcome(serialized(&packages_of(&files)));
        }
        "crateGlobOf" => {
            let job: &str = child["job"].as_str().expect("job is a string");
            return success_outcome(Value::String(crate_glob_of(job)));
        }
        "allowListOf" => {
            let job: &str = child["job"].as_str().expect("job is a string");
            let file: &str = child["file"].as_str().expect("file is a string");
            return success_outcome(Value::String(allow_list_of(job, file)));
        }
        "listStands" => {
            let path: PathBuf = resolved(
                dir,
                child["path"].as_str().expect("path is a string"),
            );
            return success_outcome(serialized(&list_stands(&path)));
        }
        "faultsOfBlock" => {
            let job: &str = child["job"].as_str().expect("job is a string");
            let block: &str = child["block"].as_str().expect("block is a string");
            let files: Vec<String> = strings_of(&child["files"]);
            let rules: BTreeMap<String, Value> = rules_of(&child["rules"]);
            let faults = faults_of_block(job, block, &files, &rules, dir);
            return success_outcome(serialized(&faults));
        }
        "layoutBlocksReadingOf" => {
            let covered: Vec<String> = match child.get("covered") {
                Some(value) => strings_of(value),
                None => COVERED_PACKAGES
                    .iter()
                    .map(|name| return (*name).to_string())
                    .collect(),
            };
            let covered_refs: Vec<&str> = covered.iter().map(|name| return name.as_str()).collect();
            let reading = layout_blocks_reading_of(dir, &covered_refs);
            return success_outcome(serialized(&reading));
        }
        "configurationBlocksOf" => {
            let text: &str = child["text"].as_str().expect("text is a string");
            return match configuration_blocks_of(text) {
                Ok(blocks) => success_outcome(Value::Array(blocks)),
                Err(error) => error_outcome(error.name(), error.message()),
            };
        }
        "repairLibraryTestFiles" => {
            let library: &str = child["library"].as_str().expect("library is a string");
            return repair_outcome(dir, library);
        }
        "repairLiveLibraryTests" => {
            let library: &str = child["library"].as_str().expect("library is a string");
            return repair_outcome(repository, library);
        }
        "placingsOfFilesNamed" => {
            let names: Vec<String> = strings_of(&child["names"]);
            return match placings_of_files_named(repository, &names) {
                Ok(value) => success_outcome(serialized(&value)),
                Err(error) => error_outcome(error.name(), error.message().as_str()),
            };
        }
        _ => panic!("unknown operation {operation}"),
    }
}

// The layout half of a repair library test reading.
fn repair_outcome(
    root: &Path,
    library: &str,
) -> Value {
    return match library_test_files_of(root, library) {
        Ok(files) => {
            let names: Vec<Value> = files
                .names
                .iter()
                .map(|name| return Value::String(name.clone()))
                .collect();
            let mut map: Map<String, Value> = Map::new();
            let _ = map.insert("names".to_string(), Value::Array(names));
            let _ = map.insert(
                "testFiles".to_string(),
                Value::Number(serde_json::Number::from(files.test_files)),
            );
            success_outcome(Value::Object(map))
        }
        Err(error) => error_outcome(error.name(), error.message().as_str()),
    };
}
