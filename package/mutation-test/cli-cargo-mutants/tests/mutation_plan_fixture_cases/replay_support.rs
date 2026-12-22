//! Fixture parsing,
//! disposable roots and JSON comparison helpers for the mutation plan corpus.

use serde_json::{
    Map,
    Value,
};
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// A fixture document with its captured cases.
pub fn cases_of(fixture_text: &str) -> Vec<Value> {
    let root: Value = serde_json::from_str(fixture_text).expect("fixture is JSON");
    return root
        .get("cases")
        .and_then(Value::as_array)
        .expect("fixture holds cases")
        .clone();
}

/// A required string field.
pub fn text<'a>(
    object: &'a Value,
    key: &str,
) -> &'a str {
    return object
        .get(key)
        .and_then(Value::as_str)
        .expect("fixture text field exists");
}

/// A required string array field.
pub fn strings(value: &Value) -> Vec<String> {
    let array = value.as_array().expect("fixture string array exists");
    let mut result: Vec<String> = Vec::new();
    for item in array {
        result.push(String::from(
            item.as_str().expect("fixture array item is text"),
        ));
    }
    return result;
}

/// A required string-map field.
pub fn string_map(value: &Value) -> Vec<(String, String)> {
    let map = value.as_object().expect("fixture map exists");
    let mut result: Vec<(String, String)> = Vec::new();
    for (key, item) in map {
        result.push((
            key.clone(),
            String::from(item.as_str().expect("map value is text")),
        ));
    }
    return result;
}

/// Build a JSON object value without the implicit-unwrap JSON macro.
pub fn object(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        map.insert(String::from(key), value);
    }
    return Value::Object(map);
}

/// Replace every occurrence of one root path text with `<root>`.
pub fn normalize_text(
    text: &str,
    root: &Path,
) -> String {
    let root_text = root.to_string_lossy();
    return text.replace(root_text.as_ref(), "<root>");
}

/// Recursively replace the disposable root path in every JSON string.
pub fn normalize_value(
    value: &Value,
    root: &Path,
) -> Value {
    return match value {
        Value::String(text_value) => Value::String(normalize_text(text_value, root)),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| return normalize_value(item, root))
                .collect(),
        ),
        Value::Object(map) => {
            let mut normalized: Map<String, Value> = Map::new();
            for (key, item) in map {
                normalized.insert(key.clone(), normalize_value(item, root));
            }
            Value::Object(normalized)
        }
        other => other.clone(),
    };
}

/// Create the disposable root under Cargo's target temporary directory.
pub fn disposable_root() -> tempfile::TempDir {
    let base: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(&base).expect("target temporary directory exists");
    return tempfile::tempdir_in(base).expect("disposable root is created");
}

/// Materialize a case's setup files below the disposable root.
pub fn setup_case(
    root: &Path,
    case: &Value,
) {
    let Some(files) = case
        .get("setup")
        .and_then(|setup| return setup.get("files"))
        .and_then(Value::as_object)
    else {
        return;
    };
    for (relative, content) in files {
        let path = root.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("setup parent exists");
        }
        let text_value = content.as_str().expect("setup file text");
        fs::write(path, text_value).expect("setup file written");
    }
}

/// Assert one error object against the expected fixture error.
pub fn assert_error(
    case_id: &str,
    actual_name: &str,
    actual_code: Option<&str>,
    actual_message: &str,
    expected: &Value,
    root: Option<&Path>,
) {
    let expected_error = expected.get("error").expect("expected error object");
    assert_eq!(
        actual_name,
        text(expected_error, "name"),
        "error name in {case_id}"
    );
    assert_eq!(
        actual_code,
        expected_error.get("code").and_then(Value::as_str),
        "error code in {case_id}"
    );
    let expected_message = text(expected_error, "message");
    let normalized = match root {
        Some(root_path) => normalize_text(actual_message, root_path),
        None => String::from(actual_message),
    };
    assert_eq!(normalized, expected_message, "error message in {case_id}");
}

/// Assert one accepted JSON value against the expected fixture value.
pub fn assert_value(
    case_id: &str,
    actual: Value,
    expected: &Value,
) {
    assert_eq!(actual, expected["value"], "value differs in {case_id}");
}
