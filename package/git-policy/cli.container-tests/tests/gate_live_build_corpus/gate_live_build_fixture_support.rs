//! Shared readers,
//! disposable folders and value helpers for the gate live build corpus.
//!
//! What:
//!  Loads the committed fixtures,
//!  creates scratch folders under the package target,
//!  installs native stand-ins and normalizes recorded paths.
//! Why:
//!  Every replay test uses the same disposable setup and never touches real Podman or Cargo.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fixture readers and disposable scratch helpers of the capture generator
//! ```

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use tempfile::TempDir;

/// Absolute path of the committed gate live build fixture folder.
pub fn fixture_directory() -> PathBuf {
    return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/gate-live-build");
}

/// Read one committed fixture JSON document.
pub fn read_fixture_json(name: &str) -> Value {
    let path: PathBuf = fixture_directory().join(name);
    let text: String = fs::read_to_string(path).expect("fixture JSON is readable");
    return serde_json::from_str(text.as_str()).expect("fixture text is valid JSON");
}

/// Create one disposable scratch folder under the package target directory.
pub fn scratch_case(prefix: &str) -> TempDir {
    let executable: PathBuf = std::env::current_exe().expect("test executable path reads");
    let target: PathBuf = executable
        .ancestors()
        .nth(3)
        .expect("build directory sits above the test executable")
        .to_path_buf();
    let base: PathBuf = target.join("gate-live-build-fixture-tests");
    fs::create_dir_all(base.as_path()).expect("scratch base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("scratch folder is created under the package target");
}

/// Build one JSON object from already typed values.
pub fn json_object(fields: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (name, value) in fields {
        map.insert(name.to_owned(), value);
    }
    return Value::Object(map);
}

/// Build one JSON string value.
pub fn json_text(text: &str) -> Value {
    return Value::String(text.to_owned());
}

/// Read a JSON array of strings into owned Rust strings.
pub fn string_list(value: &Value) -> Vec<String> {
    let items: &Vec<Value> = value.as_array().expect("value is an array");
    let mut words: Vec<String> = Vec::new();
    for item in items {
        words.push(item.as_str().expect("array item is a string").to_owned());
    }
    return words;
}

/// Read a JSON string object into an ordered string map.
pub fn string_map(value: &Value) -> BTreeMap<String, String> {
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    let object: &Map<String, Value> = value.as_object().expect("value is an object");
    for (name, entry) in object {
        map.insert(
            name.clone(),
            entry.as_str().expect("object value is a string").to_owned(),
        );
    }
    return map;
}

/// Copy the native Cargo or Podman stand-in under one case folder's fake bin.
pub fn install_stand_in(
    case_directory: &Path,
    role: &str,
) -> PathBuf {
    let bin_directory: PathBuf = case_directory.join("fake-bin");
    fs::create_dir_all(bin_directory.as_path()).expect("fake bin directory exists");
    let source: PathBuf =
        PathBuf::from(env!("CARGO_BIN_EXE_gate_live_build_stand_in"));
    let target: PathBuf = bin_directory.join(role);
    fs::copy(source.as_path(), target.as_path()).expect("stand-in binary is copied");
    let mode = fs::metadata(target.as_path())
        .expect("stand-in metadata reads")
        .permissions();
    let mut changed = mode;
    changed.set_mode(0o755);
    fs::set_permissions(target.as_path(), changed).expect("stand-in is executable");
    return target;
}

/// Read each recorded stand-in call line as a JSON value.
pub fn read_calls(case_directory: &Path) -> Vec<Value> {
    let path: PathBuf = case_directory.join("calls.jsonl");
    let text: String = match fs::read_to_string(path.as_path()) {
        Ok(found) => found,
        Err(_error) => return Vec::new(),
    };
    let mut calls: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        calls.push(serde_json::from_str(line).expect("call record line is JSON"));
    }
    return calls;
}

/// Replace every path placeholder in a JSON value's strings.
pub fn normalize_paths(
    value: &Value,
    replacements: &[(String, String)],
) -> Value {
    return match value {
        Value::String(text) => {
            let mut changed: String = text.clone();
            for (needle, replacement) in replacements {
                if !needle.is_empty() {
                    changed = changed.replace(needle.as_str(), replacement.as_str());
                }
            }
            Value::String(changed)
        }
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| return normalize_paths(item, replacements))
                .collect(),
        ),
        Value::Object(fields) => {
            let mut result: Map<String, Value> = Map::new();
            for (name, entry) in fields {
                result.insert(name.clone(), normalize_paths(entry, replacements));
            }
            Value::Object(result)
        }
        other => other.clone(),
    };
}

/// Build the captured error outcome shape.
pub fn error_outcome(
    name: &str,
    message: &str,
) -> Value {
    return json_object(vec![
        ("ok", Value::Bool(false)),
        (
            "error",
            json_object(vec![
                ("name", json_text(name)),
                ("message", json_text(message)),
            ]),
        ),
    ]);
}

/// Build the captured success outcome shape.
pub fn ok_outcome(value: Value) -> Value {
    return json_object(vec![("ok", Value::Bool(true)), ("value", value)]);
}

/// Find the disposable build context path recorded in the first metadata call.
pub fn context_path_from_calls(calls: &[Value]) -> Option<String> {
    for call in calls {
        if call["role"].as_str() != Some("cargo") {
            continue;
        }
        let args: Vec<String> = string_list(&call["args"]);
        if args.first().map(String::as_str) != Some("metadata") {
            continue;
        }
        for (index, argument) in args.iter().enumerate() {
            if argument == "--manifest-path"
                && let Some(manifest) = args.get(index + 1)
                && let Some(split) = manifest.rfind("/package/")
            {
                return Some(manifest[..split].to_owned());
            }
        }
    }
    return None;
}

/// Format printed lines the way the TypeScript capture joined console output.
pub fn printed_text(lines: &[String]) -> String {
    if lines.is_empty() {
        return String::new();
    }
    return format!("{}\n", lines.join("\n"));
}

/// Write one JSON value as the stand-in's responses file.
pub fn write_responses(
    case_directory: &Path,
    responses: &Value,
) {
    let text: String =
        serde_json::to_string(responses).expect("responses serialize as JSON");
    fs::write(case_directory.join("responses.json"), text)
        .expect("responses file is written");
}
