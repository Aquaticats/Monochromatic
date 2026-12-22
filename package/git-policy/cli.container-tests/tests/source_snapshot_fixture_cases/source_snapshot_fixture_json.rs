//! What:
//!  Fixture JSON reading and value normalization helpers.
//! Why:
//!  Every snapshot replay reads captured JSON and compares normalized values.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { readFileSync } from 'node:fs';
//! ```

/// What:
///  `Map` and `Value` build and read JSON documents.
/// Why:
///  Fixture documents and invocation records are JSON values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(text)
/// ```
use serde_json::{
    Map,
    Value,
};
/// What:
///  `Path` and `PathBuf` are borrowed and owned filesystem paths.
/// Why:
///  Fixture paths are joined to the package manifest directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Root folder of the committed snapshot fixtures.
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/snapshot-files");
}

/// Read one fixture JSON file.
pub fn read_fixture(name: &str) -> Value {
    let path: PathBuf = fixture_root().join(name);
    let text: String = std::fs::read_to_string(&path).expect("fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is valid JSON");
}

/// Read one required member of a JSON object.
pub fn field<'a>(
    value: &'a Value,
    name: &str,
) -> &'a Value {
    return value
        .get(name)
        .expect("fixture object holds the named member");
}

/// Read one string member.
pub fn string(value: &Value) -> String {
    return value
        .as_str()
        .expect("fixture value is a string")
        .to_string();
}

/// Read one array member.
pub fn array(value: &Value) -> &Vec<Value> {
    return value.as_array().expect("fixture value is an array");
}

/// Read one string array.
pub fn strings(value: &Value) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for item in array(value) {
        words.push(string(item));
    }
    return words;
}

/// Read one boolean member.
pub fn boolean(value: &Value) -> bool {
    return value
        .as_bool()
        .expect("fixture value is a boolean");
}

/// Build one JSON object from ordered members.
pub fn object(entries: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in entries {
        map.insert(String::from(key), value);
    }
    return Value::Object(map);
}

/// Build one JSON string array.
pub fn string_array(words: &[String]) -> Value {
    let mut entries: Vec<Value> = Vec::new();
    for word in words {
        entries.push(Value::String(word.clone()));
    }
    return Value::Array(entries);
}

/// Spell a path with forward slashes.
pub fn path_text(path: &Path) -> String {
    return path.to_string_lossy().replace('\\', "/");
}

/// Replace every occurrence of the disposable root with the captured placeholder.
pub fn normalize_root(
    text: &str,
    root: &Path,
) -> String {
    let root_text: String = path_text(root);
    return text.replace(root_text.as_str(), "<root>");
}

/// Replace the disposable root in every string of a JSON value.
pub fn normalize_value(
    value: &Value,
    root: &Path,
) -> Value {
    // Recurse through arrays and objects and replace strings.
    match value {
        Value::String(text) => return Value::String(normalize_root(text, root)),
        Value::Array(items) => {
            let mut result: Vec<Value> = Vec::new();
            for item in items {
                result.push(normalize_value(item, root));
            }
            return Value::Array(result);
        }
        Value::Object(members) => {
            let mut result: Map<String, Value> = Map::new();
            for (key, item) in members {
                result.insert(key.clone(), normalize_value(item, root));
            }
            return Value::Object(result);
        }
        other => return other.clone(),
    }
}
