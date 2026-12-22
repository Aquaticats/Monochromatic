//! Support for running the committed source-placement fixture cases.

use git_policy_cli_container_tests::source_placement::{
    PlacementDataError,
};
use git_policy_cli_container_tests::source_placement_old_index_parse::the_top_doc_without_the_list;
use git_policy_cli_container_tests::source_placement_old_index_parts::DeclaredModulePlacement;
use git_policy_cli_container_tests::source_placement_old_index_writing::one_index_per_target_folder;
use git_policy_cli_container_tests::source_placement_placing_a_folders_files::{
    PlaceSourceFilesInput,
    place_source_files,
};
use git_policy_cli_container_tests::source_placement_reading_the_mod_lines_of_an_index::mod_lines_of_an_index;
use git_policy_cli_container_tests::source_placement_reading_the_decided_rows::{
    read_decided_rows,
    read_every_decided_row,
};
use git_policy_cli_container_tests::source_placement_reading_the_group_record::read_group_record;
use git_policy_cli_container_tests::source_placement_reading_the_planning_data::read_placement_data;
use git_policy_cli_container_tests::source_placement_reading_the_source_tree::{
    path_declarations_in,
    read_source_files,
};
use git_policy_cli_container_tests::source_placement_the_names_of_a_file::{
    is_index,
    is_sidecar,
    module_of_file,
};
use git_policy_cli_container_tests::source_placement_the_path_a_placed_file_takes::target_path;
use serde_json::Map;
use serde_json::Value;
use std::fs;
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

/// Build the captured success outcome object.
fn success_outcome(value: Value) -> Value {
    return object_of(vec![
        ("ok", Value::Bool(true)),
        ("value", value),
    ]);
}

/// Build the captured error outcome object.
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

/// The root holding the committed source-placement fixtures.
fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/source-placement");
}

/// Copy one directory tree into a disposable fixture directory.
fn copy_tree(
    from: &Path,
    to: &Path,
) {
    let entries = fs::read_dir(from).expect("fixture directory is readable");
    for entry_result in entries {
        let entry = entry_result.expect("fixture entry is readable");
        let path: PathBuf = entry.path();
        let target: PathBuf = to.join(entry.file_name());
        let file_type = entry.file_type().expect("fixture entry type is readable");
        if file_type.is_dir() {
            fs::create_dir_all(&target).expect("fixture subdirectory is created");
            copy_tree(&path, &target);
        } else if file_type.is_file() {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).expect("fixture parent directory is created");
            }
            let bytes = fs::read(&path).expect("fixture file is readable");
            fs::write(&target, bytes).expect("fixture file is written");
        }
    }
}

/// The disposable fixture parent under the package build directory.
fn scratch_parent() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&parent).expect("package target directory is created");
    return parent;
}

/// Replace the disposable root in a refusal sentence with the corpus marker.
fn normalize_root(
    message: &str,
    root: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    return message.replace(&root_text, "<crate>");
}

/// Convert one data refusal to its captured outcome.
fn data_error_outcome(
    error: &PlacementDataError,
    root: &Path,
) -> Value {
    return error_outcome(error.name(), &normalize_root(error.message(), root));
}

/// Run one capture case's operation and build its outcome object.
fn outcome_of(
    operation: &str,
    request: &Value,
    dir: &Path,
) -> Value {
    let program_crate: &str = request["programCrate"]
        .as_str()
        .expect("programCrate is a string");
    let source_folder: &str = request["sourceFolder"]
        .as_str()
        .expect("sourceFolder is a string");
    let folder: &str = request["folder"]
        .as_str()
        .expect("folder is a string");
    match operation {
        "placeSourceFiles" => {
            let data = match read_placement_data(&dir.join("data.json")) {
                Ok(found) => found,
                Err(error) => return data_error_outcome(&error, dir),
            };
            let decided_mode: &str = request["decidedMode"]
                .as_str()
                .expect("decidedMode is a string");
            let decided_result = match decided_mode {
                "none" => Ok(std::collections::BTreeMap::new()),
                "all" => read_every_decided_row(&dir.join("decided")),
                _ => {
                    let decided_folder: &str = request["decidedFolder"]
                        .as_str()
                        .expect("decidedFolder is a string");
                    read_decided_rows(&dir.join("decided"), decided_folder)
                }
            };
            let decided = match decided_result {
                Ok(found) => found,
                Err(error) => return data_error_outcome(&error, dir),
            };
            let read = match read_source_files(dir, folder) {
                Ok(found) => found,
                Err(error) => return data_error_outcome(&error, dir),
            };
            let group = match read_group_record(&dir.join("group.json")) {
                Ok(found) => found,
                Err(error) => return error_outcome(error.name(), &error.to_string()),
            };
            let answer = match place_source_files(&PlaceSourceFilesInput {
                program_crate,
                source_folder,
                data: &data,
                decided: &decided,
                folder,
                files: &read.files,
                declarations: &read.declarations,
                group: &group,
            }) {
                Ok(found) => found,
                Err(error) => return data_error_outcome(&error, dir),
            };
            return success_outcome(
                serde_json::to_value(&answer).expect("placement answer serializes"),
            );
        }
        "readPlacementData" => match read_placement_data(&dir.join("data.json")) {
            Ok(data) => {
                return success_outcome(
                    serde_json::to_value(&data).expect("placement data serializes"),
                );
            }
            Err(error) => return data_error_outcome(&error, dir),
        },
        "readDecidedRows" => match read_decided_rows(&dir.join("decided"), folder) {
            Ok(rows) => {
                return success_outcome(
                    serde_json::to_value(&rows).expect("decided rows serialize"),
                );
            }
            Err(error) => return data_error_outcome(&error, dir),
        },
        "readEveryDecidedRow" => {
            let path_name: &str = request["decidedPath"]
                .as_str()
                .expect("decidedPath is a string");
            match read_every_decided_row(&dir.join(path_name)) {
                Ok(rows) => {
                    return success_outcome(
                        serde_json::to_value(&rows).expect("decided rows serialize"),
                    );
                }
                Err(error) => return data_error_outcome(&error, dir),
            }
        }
        "readSourceFiles" => match read_source_files(dir, folder) {
            Ok(answer) => {
                return success_outcome(
                    serde_json::to_value(&answer).expect("source read serializes"),
                );
            }
            Err(error) => return data_error_outcome(&error, dir),
        },
        "pathDeclarationsIn" => {
            let files_value: &Vec<Value> = request["files"]
                .as_array()
                .expect("files are a list");
            let mut files: Vec<(String, String)> = Vec::new();
            for entry in files_value {
                files.push((
                    entry["path"].as_str().expect("path is a string").to_string(),
                    entry["text"].as_str().expect("text is a string").to_string(),
                ));
            }
            let declarations = path_declarations_in(&files);
            return success_outcome(
                serde_json::to_value(&declarations).expect("declarations serialize"),
            );
        }
        "pure-names" => {
            let inner: &Value = &request["request"];
            let files: &Vec<Value> = inner["files"]
                .as_array()
                .expect("files are a list");
            let modules: &Vec<Value> = inner["modules"]
                .as_array()
                .expect("modules are a list");
            let paths: &Vec<Value> = inner["paths"]
                .as_array()
                .expect("paths are a list");
            let mut module_names: Vec<Value> = Vec::new();
            let mut sidecars: Vec<Value> = Vec::new();
            for file in files {
                let text: &str = file.as_str().expect("file is a string");
                module_names.push(Value::String(module_of_file(text)));
                sidecars.push(Value::Bool(is_sidecar(text)));
            }
            let mut indexes: Vec<Value> = Vec::new();
            for module in modules {
                indexes.push(Value::Bool(is_index(
                    module.as_str().expect("module is a string"),
                )));
            }
            let mut target_paths: Vec<Value> = Vec::new();
            for path in paths {
                let path_source_folder: &str = path
                    .get("sourceFolder")
                    .and_then(Value::as_str)
                    .unwrap_or(source_folder);
                target_paths.push(Value::String(target_path(
                    path_source_folder,
                    path["shelf"].as_str(),
                    path["folder"].as_str().expect("folder is a string"),
                    path["file"].as_str().expect("file is a string"),
                )));
            }
            return success_outcome(object_of(vec![
                ("moduleOfFile", Value::Array(module_names)),
                ("isSidecar", Value::Array(sidecars)),
                ("isIndex", Value::Array(indexes)),
                ("targetPath", Value::Array(target_paths)),
            ]));
        }
        "oneIndexPerTargetFolder" => {
            let inner: &Value = &request["request"];
            let text: &str = inner["text"].as_str().expect("text is a string");
            let old_folder: &str = inner["folder"].as_str().expect("folder is a string");
            let mut placements: std::collections::BTreeMap<String, DeclaredModulePlacement> =
                std::collections::BTreeMap::new();
            if let Some(object) = inner["placements"].as_object() {
                for (module, entry) in object {
                    placements.insert(
                        module.clone(),
                        DeclaredModulePlacement {
                            target_folder: entry["targetFolder"]
                                .as_str()
                                .expect("targetFolder is a string")
                                .to_string(),
                            target_module: entry["targetModule"]
                                .as_str()
                                .expect("targetModule is a string")
                                .to_string(),
                            module_path: entry["modulePath"].as_str().map(str::to_string),
                            a_folder_of_its_own: entry["aFolderOfItsOwn"]
                                .as_bool()
                                .unwrap_or(false),
                        },
                    );
                }
            }
            let mut preambles: std::collections::BTreeMap<String, Vec<String>> =
                std::collections::BTreeMap::new();
            if let Some(object) = inner["preambles"].as_object() {
                for (target, lines) in object {
                    let mut kept: Vec<String> = Vec::new();
                    if let Some(entries) = lines.as_array() {
                        for line in entries {
                            kept.push(
                                line.as_str()
                                    .expect("preamble line is a string")
                                    .to_string(),
                            );
                        }
                    }
                    preambles.insert(target.clone(), kept);
                }
            }
            let answer = one_index_per_target_folder(text, old_folder, &placements, &preambles);
            return success_outcome(
                serde_json::to_value(&answer).expect("split answer serializes"),
            );
        }
        "topDocWithoutList" => {
            let inner: &Value = &request["request"];
            let text: &str = inner["text"].as_str().expect("text is a string");
            return success_outcome(Value::String(the_top_doc_without_the_list(text)));
        }
        "modLines" => {
            let inner: &Value = &request["request"];
            let text: &str = inner["text"].as_str().expect("text is a string");
            let (declared, inside_body) = mod_lines_of_an_index(text);
            let declared_values: Vec<Value> = declared
                .into_iter()
                .map(Value::String)
                .collect();
            let body_values: Vec<Value> = inside_body
                .into_iter()
                .map(Value::String)
                .collect();
            return success_outcome(object_of(vec![
                ("declared", Value::Array(declared_values)),
                ("insideABody", Value::Array(body_values)),
            ]));
        }
        _ => panic!("unknown operation {operation}"),
    }
}

/// Run one capture case from the committed corpus.
pub fn run_case(case_name: &str) {
    let case_root: PathBuf = fixture_root().join("cases").join(case_name);
    let case_text: String = fs::read_to_string(case_root.join("case.json"))
        .expect("case file is readable");
    let case: Value = serde_json::from_str(&case_text).expect("case file is valid JSON");
    let request: &Value = &case["request"];
    let base: &str = request["base"].as_str().expect("base is a string");
    let operation: &str = request["operation"]
        .as_str()
        .expect("operation is a string");
    let temp = tempfile::tempdir_in(scratch_parent())
        .expect("disposable fixture directory is created");
    copy_tree(&fixture_root().join("bases").join(base), temp.path());
    let overlay: PathBuf = case_root.join("files");
    if overlay.is_dir() {
        copy_tree(&overlay, temp.path());
    }
    let actual: Value = outcome_of(operation, request, temp.path());
    let expected: &Value = &case["expected"];
    assert_eq!(
        &actual,
        expected,
        "case {case_name} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&actual).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
}
