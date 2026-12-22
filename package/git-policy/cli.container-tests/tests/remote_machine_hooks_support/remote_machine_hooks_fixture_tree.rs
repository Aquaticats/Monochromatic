//! Disposable fixture folders,
//! normalization and JSON value helpers.

use super::remote_machine_hooks_fixture_runner::{
    FixtureRunner,
    RecordedCall,
};
use serde_json::{
    Map,
    Value,
};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use tempfile::TempDir;

pub fn fixture_document() -> Value {
    let text: &str = include_str!("../../fixtures/remote-machine-hooks/cases.json");
    return serde_json::from_str(text).expect("remote-machine-hooks fixture is JSON");
}

pub fn object_value(entries: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in entries {
        map.insert(String::from(key), value);
    }
    return Value::Object(map);
}

pub fn input_text<'a>(
    input: &'a Value,
    key: &str,
) -> &'a str {
    return input
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("input text field {key}"));
}

pub fn input_string_list(
    input: &Value,
    key: &str,
) -> Vec<String> {
    let items: &Vec<Value> = input
        .get(key)
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("input string list {key}"));
    return items
        .iter()
        .map(|item| {
            return item.as_str().expect("input list item is text").to_owned();
        })
        .collect();
}

pub fn string_list(value: &Value) -> Vec<String> {
    let items: &Vec<Value> = value.as_array().expect("a JSON string list");
    return items
        .iter()
        .map(|item| {
            return item.as_str().expect("a JSON string").to_owned();
        })
        .collect();
}

pub fn repository_root() -> PathBuf {
    let manifest: PathBuf =
        fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR"))).expect("manifest folder exists");
    let root: &Path = manifest
        .ancestors()
        .nth(3)
        .expect("repository root is three parents above the sidecar");
    return root.to_path_buf();
}

pub fn path_text(path: &Path) -> String {
    return path.to_string_lossy().replace('\\', "/");
}

pub fn normalize_text(
    text: &str,
    case_dir_text: &str,
    repo_root_text: &str,
) -> String {
    return text
        .replace(case_dir_text, "<case>")
        .replace(repo_root_text, "<repo>");
}

pub fn scratch_case(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("remote-machine-hooks-fixtures");
    fs::create_dir_all(base.as_path()).expect("fixture base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("scratch case folder");
}

pub fn write_fixture_lock(
    case_dir: &Path,
    lock_text: &str,
) -> String {
    let lock_path: PathBuf = case_dir.join("chromapm.lock.json");
    fs::write(lock_path.as_path(), lock_text).expect("fixture lock is written");
    return path_text(lock_path.as_path());
}

pub fn files_value(
    directory: &Path,
    case_dir_text: &str,
    repo_root_text: &str,
) -> Value {
    let mut entries: Vec<String> = Vec::new();
    collect_relative_names(directory, directory, &mut entries);
    entries.sort();
    let mut values: Vec<Value> = Vec::new();
    for relative_name in entries {
        let path: PathBuf = directory.join(relative_name.as_str());
        let metadata = fs::metadata(path.as_path()).expect("written file metadata");
        let text: String = fs::read_to_string(path.as_path()).expect("written file is UTF-8 text");
        values.push(object_value(vec![
            ("name", Value::String(relative_name)),
            ("mode", Value::from(metadata.permissions().mode() & 0o777)),
            (
                "text",
                Value::String(normalize_text(text.as_str(), case_dir_text, repo_root_text)),
            ),
        ]));
    }
    return Value::Array(values);
}

fn collect_relative_names(
    root: &Path,
    current: &Path,
    names: &mut Vec<String>,
) {
    let read = fs::read_dir(current).expect("fixture folder is readable");
    for entry_result in read {
        let entry = entry_result.expect("fixture entry");
        let path: PathBuf = entry.path();
        let metadata = fs::symlink_metadata(path.as_path()).expect("entry metadata");
        if metadata.is_dir() {
            collect_relative_names(root, path.as_path(), names);
            continue;
        }
        if metadata.is_file() {
            let relative: &Path = path.strip_prefix(root).expect("entry sits below root");
            names.push(path_text(relative));
        }
    }
}

pub fn calls_value(
    calls: &[RecordedCall],
    case_dir_text: &str,
    repo_root_text: &str,
) -> Value {
    let items: Vec<Value> = calls
        .iter()
        .map(|call| {
            let args: Vec<Value> = call
                .args
                .iter()
                .map(|arg| {
                    return Value::String(normalize_text(
                        arg.as_str(),
                        case_dir_text,
                        repo_root_text,
                    ));
                })
                .collect();
            return object_value(vec![
                ("program", Value::String(call.program.clone())),
                ("args", Value::Array(args)),
            ]);
        })
        .collect();
    return Value::Array(items);
}

pub fn runner_calls_value(
    runner: &FixtureRunner,
    case_dir_text: &str,
    repo_root_text: &str,
) -> Value {
    return calls_value(runner.calls.as_slice(), case_dir_text, repo_root_text);
}
