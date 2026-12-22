//! Fixture readers,
//! disposable roots and normalizers for the planted units corpus.
//!
//! What:
//!  Loads the committed fixture files,
//!  materializes file inputs below the package target directory,
//!  and applies only the documented normalizations.
//! Why:
//!  Every replay test compares the Rust answer with the captured TypeScript behavior.

use serde_json::{
    Map,
    Value,
};
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use tempfile::{
    Builder,
    TempDir,
};

/// Load one committed fixture file from `fixtures/planted-units`.
pub fn load_fixture(name: &str) -> Value {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("planted-units")
        .join(format!("{name}.json"));
    let text: String = fs::read_to_string(path.as_path()).expect("fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is JSON");
}

/// Borrow the fixture's `cases` array.
pub fn fixture_cases(fixture: &Value) -> &Vec<Value> {
    return fixture["cases"]
        .as_array()
        .expect("fixture holds a cases array");
}

/// Create one disposable root below the package target directory.
pub fn scratch(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("planted-units-fixture-tests");
    fs::create_dir_all(base.as_path()).expect("fixture scratch base exists");
    let safe_prefix: String = prefix.replace('/', "-");
    return Builder::new()
        .prefix(safe_prefix.as_str())
        .tempdir_in(base.as_path())
        .expect("fixture scratch directory is made under the package target");
}

/// Read a required string field from a fixture object.
pub fn string_field(
    value: &Value,
    key: &str,
) -> String {
    return value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("field {key} is a string"))
        .to_string();
}

/// Read an optional string field from a fixture object.
pub fn optional_string(
    value: &Value,
    key: &str,
) -> Option<String> {
    return value
        .get(key)
        .and_then(Value::as_str)
        .map(String::from);
}

/// Read a required boolean field from a fixture object.
pub fn bool_field(
    value: &Value,
    key: &str,
) -> bool {
    return value
        .get(key)
        .and_then(Value::as_bool)
        .unwrap_or_else(|| panic!("field {key} is a bool"));
}

/// Read a string list from one fixture array value.
pub fn string_list(value: &Value) -> Vec<String> {
    let entries: &Vec<Value> = value.as_array().expect("expected string array");
    let mut texts: Vec<String> = Vec::new();
    for entry in entries.iter() {
        texts.push(
            entry
                .as_str()
                .expect("entry is a string")
                .to_string(),
        );
    }
    return texts;
}

/// Replace the `<root>` placeholder with one concrete root in a string.
pub fn expand_root(
    text: &str,
    root: &str,
) -> String {
    return text.replace("<root>", root);
}

/// Replace every `<root>` placeholder in a JSON value with one concrete root.
pub fn expand_value(
    value: &Value,
    root: &str,
) -> Value {
    match value {
        Value::String(text) => return Value::String(expand_root(text.as_str(), root)),
        Value::Array(items) => {
            let mut out: Vec<Value> = Vec::new();
            for item in items.iter() {
                out.push(expand_value(item, root));
            }
            return Value::Array(out);
        }
        Value::Object(entries) => {
            let mut out: Map<String, Value> = Map::new();
            for (key, item) in entries.iter() {
                out.insert(key.clone(), expand_value(item, root));
            }
            return Value::Object(out);
        }
        _other => return value.clone(),
    }
}

/// Replace a filesystem error detail after its Node code with `<runtime-error>`.
fn normalize_filesystem_detail(text: &str) -> String {
    let codes: [&str; 6] = ["ENOENT", "ENOTDIR", "EISDIR", "EEXIST", "EACCES", "EPERM"];
    let mut earliest: Option<(usize, usize)> = None;
    for code in codes.iter() {
        let marker: String = format!("{code}: ");
        if let Some(position) = text.find(marker.as_str()) {
            let end: usize = position + marker.len();
            earliest = match earliest {
                Some(current) if current.0 <= position => Some(current),
                _other => Some((position, end)),
            };
        }
    }
    return match earliest {
        Some((_position, end)) => format!("{}<runtime-error>", &text[..end]),
        None => text.to_string(),
    };
}

/// Apply the documented root and filesystem normalizations to one string.
pub fn normalize_string(
    root: &str,
    text: &str,
) -> String {
    let with_root: String = text.replace(root, "<root>");
    return normalize_filesystem_detail(with_root.as_str());
}

/// Replace the JSON parser runtime detail after the planted units refusal prefix.
pub fn normalize_parse_detail(text: &str) -> String {
    let marker: &str = "is not JSON, so no controls unit is used: ";
    let position: usize = match text.find(marker) {
        Some(found) => found + marker.len(),
        None => return text.to_string(),
    };
    return format!("{}<runtime-error>", &text[..position]);
}

/// Apply the documented normalizations to every string in one JSON value.
pub fn normalize_value(
    root: &str,
    value: &Value,
) -> Value {
    match value {
        Value::String(text) => return Value::String(normalize_string(root, text.as_str())),
        Value::Array(items) => {
            let mut out: Vec<Value> = Vec::new();
            for item in items.iter() {
                out.push(normalize_value(root, item));
            }
            return Value::Array(out);
        }
        Value::Object(entries) => {
            let mut out: Map<String, Value> = Map::new();
            for (key, item) in entries.iter() {
                out.insert(key.clone(), normalize_value(root, item));
            }
            return Value::Object(out);
        }
        _other => return value.clone(),
    }
}

/// Replace one exact token text in every string of a JSON value.
pub fn replace_token(
    value: &Value,
    token: &str,
    placeholder: &str,
) -> Value {
    match value {
        Value::String(text) => {
            return Value::String(text.replace(token, placeholder));
        }
        Value::Array(items) => {
            let mut out: Vec<Value> = Vec::new();
            for item in items.iter() {
                out.push(replace_token(item, token, placeholder));
            }
            return Value::Array(out);
        }
        Value::Object(entries) => {
            let mut out: Map<String, Value> = Map::new();
            for (key, item) in entries.iter() {
                out.insert(key.clone(), replace_token(item, token, placeholder));
            }
            return Value::Object(out);
        }
        _other => return value.clone(),
    }
}

/// Assert two JSON values match after normalizing the actual strings.
pub fn assert_json_matches(
    name: &str,
    root: &str,
    actual: &Value,
    expected: &Value,
) {
    assert_eq!(
        normalize_value(root, actual),
        expected.clone(),
        "case {name}: JSON value differs"
    );
}

/// Materialize one fixture `files` object below a root.
pub fn materialize(
    root: &Path,
    files: &Value,
) {
    let entries = match files.as_object() {
        Some(found) => found,
        None => return,
    };
    for (relative, text_value) in entries.iter() {
        let text: &str = text_value.as_str().expect("input file text is text");
        let path: PathBuf = root.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("input file parent exists");
        }
        fs::write(path.as_path(), text).expect("input file is written");
    }
}
