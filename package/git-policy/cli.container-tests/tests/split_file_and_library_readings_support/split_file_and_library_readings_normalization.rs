//! What:
//!  Outcome envelopes and root normalization for the split file and library
//!  readings corpus.
//! Why:
//!  Each case compares a normalized `{ ok, value }` or `{ ok, error }` record
//!  while the disposable root and operating system detail stay out of the
//!  committed oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! normalizeOutcome(actual, root)
//! ```

/// Import JSON maps and values.
use serde_json::{
    Map,
    Value,
};
/// Import the typed round refusal.
use git_policy_cli_container_tests::split_file_and_library_readings::SplitFileAndLibraryReadingsError;

/// What:
///  Build a JSON object from key and value pairs without an unwrapping macro.
/// Why:
///  Outcome builders only need deterministic object construction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(pairs);
/// ```
pub(super) fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    // The object members being filled.
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        let _ = map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

/// What:
///  Replace every occurrence of the disposable root in one text.
/// Why:
///  Paths and messages captured from TypeScript name the temporary root,
///  while the oracle uses `<root>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(root).join('<root>');
/// ```
pub(super) fn replace_root(
    text: &str,
    root: &str,
) -> String {
    if root.is_empty() {
        return text.to_string();
    }
    return text.replace(root, "<root>");
}

// Normalize every string inside one JSON value.
fn normalize_value(
    value: &Value,
    root: &str,
) -> Value {
    return match value {
        Value::String(text) => {
            Value::String(replace_root(text.as_str(), root))
        }
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| return normalize_value(item, root))
                .collect(),
        ),
        Value::Object(members) => {
            // The normalized object members.
            let mut out: Map<String, Value> = Map::new();
            for (key, inner) in members {
                let _ = out.insert(
                    replace_root(key.as_str(), root),
                    normalize_value(inner, root),
                );
            }
            Value::Object(out)
        }
        other => other.clone(),
    };
}

/// What:
///  Build a normalized success envelope.
/// Why:
///  Every captured success compares one `{ ok: true, value }` shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: true, value: normalizeValue(value, root) };
/// ```
pub(super) fn success_envelope(
    value: Value,
    root: &str,
) -> Value {
    return object_of(vec![
        ("ok", Value::Bool(true)),
        ("value", normalize_value(&value, root)),
    ]);
}

/// What:
///  Build a normalized refusal envelope from one typed round refusal.
/// Why:
///  The captured oracle records the class name,
///  normalized sentence,
///  code and path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: false, error: { name, message, code?, path? } };
/// ```
pub(super) fn error_envelope(
    error: &SplitFileAndLibraryReadingsError,
    root: &str,
) -> Value {
    // The normalized refusal sentence.
    let message: String = if error.code().is_some() {
        "<os-error>".to_string()
    } else if error.name() == "SyntaxError" {
        "<json-parse-error>".to_string()
    } else {
        replace_root(error.message().as_str(), root)
    };
    // The refusal record members.
    let mut record: Map<String, Value> = Map::new();
    let _ = record.insert(
        "name".to_string(),
        Value::String(error.name().to_string()),
    );
    let _ = record.insert("message".to_string(), Value::String(message));
    if let Some(code) = error.code() {
        let _ = record.insert("code".to_string(), Value::String(code.to_string()));
    }
    if let Some(path) = error.path() {
        let _ = record.insert(
            "path".to_string(),
            Value::String(replace_root(&path.to_string_lossy(), root)),
        );
    }
    return object_of(vec![
        ("ok", Value::Bool(false)),
        ("error", Value::Object(record)),
    ]);
}

// Replace one JSON parser detail after its marker with a stable placeholder.
fn canonicalize_parser_detail(text: &str) -> String {
    // The marker the round sentences write before a parser detail.
    let marker: &str = "is not valid JSON: ";
    if let Some(at) = text.find(marker) {
        let head_end: usize = at + marker.len();
        return format!("{}<json-parse-error>", &text[..head_end]);
    }
    return text.to_string();
}

// Canonicalize embedded parser details in every string of one JSON value.
fn canonicalize_parser_details(value: &Value) -> Value {
    return match value {
        Value::String(text) => {
            Value::String(canonicalize_parser_detail(text.as_str()))
        }
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| return canonicalize_parser_details(item))
                .collect(),
        ),
        Value::Object(members) => {
            // The canonicalized object members.
            let mut out: Map<String, Value> = Map::new();
            for (key, inner) in members {
                let _ = out.insert(
                    key.clone(),
                    canonicalize_parser_details(inner),
                );
            }
            Value::Object(out)
        }
        other => other.clone(),
    };
}

/// What:
///  Compare one actual envelope with its captured expected envelope.
/// Why:
///  TypeScript omits `path` or `code` on some errors while Rust knows them,
///  and each JSON parser states its detail differently,
///  so those fields compare semantically while every other field is exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(actual, expected);
/// ```
pub(super) fn compare_envelope(
    actual: Value,
    expected: &Value,
    label: &str,
) {
    // The actual outcome with parser details canonicalized.
    let mut compared: Value = canonicalize_parser_details(&actual);
    // The expected outcome with parser details canonicalized.
    let target: Value = canonicalize_parser_details(expected);
    if let (Some(Value::Object(actual_error)), Some(expected_error)) =
        (compared.get_mut("error"), target.get("error"))
    {
        if expected_error.get("path").is_none() {
            let _ = actual_error.remove("path");
        }
        if expected_error.get("code").is_none() {
            let _ = actual_error.remove("code");
        }
    }
    assert_eq!(&compared, &target, "{label}");
}
