//! What:
//!  Outcome builders and normalization for the split placement tree corpus.
//! Why:
//!  Captured rejections keep the Node error name,
//!  code and path while the disposable root,
//!  operating system detail and JSON parser detail are normalized.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! normalizeOutcome(actual, root)
//! ```

/// Import the placement tree reading refusal.
use git_policy_cli_container_tests::split_placement_tree::SplitPlacementTreeError;
/// Import JSON maps for building envelopes without `json!`.
use serde_json::Map;
/// Import JSON values for compared envelopes.
use serde_json::Value;

/// What:
///  Build a JSON object from key and value pairs without an unwrapping macro.
/// Why:
///  The outcome builders only need deterministic object construction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(pairs);
/// ```
pub(super) fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    // The object being built.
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
///  while the committed oracle uses the placeholder `<root>`.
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

// Whether one text carries an operating system error detail.
fn has_os_error(text: &str) -> bool {
    return text.contains("(os error ");
}

// Whether one text is a JSON parser detail from the Rust parser.
fn looks_like_json_parser_detail(text: &str) -> bool {
    return text.contains(" at line ") && text.contains(" column ");
}

// Normalize one string field of an outcome.
pub(super) fn normalize_string(
    text: &str,
    root: &str,
) -> String {
    // The text with the disposable root replaced.
    let mut out: String = replace_root(text, root);
    for marker in ["is not valid JSON: ", "could not be read: "] {
        if let Some(at) = out.find(marker) {
            let head_end: usize = at + marker.len();
            let head: String = out[..head_end].to_string();
            let replacement: &str = if marker == "could not be read: " {
                "<os-error>"
            } else {
                "<json-parse-error>"
            };
            out = format!("{head}{replacement}");
            return out;
        }
    }
    if looks_like_json_parser_detail(out.as_str()) {
        return "<json-parse-error>".to_string();
    }
    if has_os_error(out.as_str()) {
        return "<os-error>".to_string();
    }
    return out;
}

// Normalize every string and string key inside one JSON value.
pub(super) fn normalize_value(
    value: &Value,
    root: &str,
) -> Value {
    return match value {
        Value::String(text) => Value::String(normalize_string(text.as_str(), root)),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| return normalize_value(item, root))
                .collect(),
        ),
        Value::Object(members) => {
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
///  Build a success envelope with the disposable root normalized.
/// Why:
///  Every captured success compares one `{ ok: true, value }` shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: true, value: normalizeRootValue(value, root) }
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
///  Build a normalized rejection envelope from one typed reading refusal.
/// Why:
///  The captured oracle records the Node error name,
///  normalized message,
///  code and path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: false, error: { name, message, code?, path? } }
/// ```
pub(super) fn error_envelope(
    error: &SplitPlacementTreeError,
    root: &str,
) -> Value {
    // The error's normalized sentence.
    let message: String = match error {
        SplitPlacementTreeError::Inputs(inner) => {
            if inner.name() == "SyntaxError" {
                "<json-parse-error>".to_string()
            } else if inner.io_kind().is_some() {
                "<os-error>".to_string()
            } else {
                normalize_string(inner.message().as_str(), root)
            }
        }
        SplitPlacementTreeError::TestTargets(_) | SplitPlacementTreeError::Shape(_) => {
            normalize_string(error.message().as_str(), root)
        }
    };
    // The inner error record.
    let mut record: Map<String, Value> = Map::new();
    let _ = record.insert("name".to_string(), Value::String(error.name().to_string()));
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

/// What:
///  Compare one actual envelope against its captured expected envelope.
/// Why:
///  Node omits `path` or `code` on some errors while Rust knows them;
///  every field the oracle records is compared exactly.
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
    let mut compared: Value = actual;
    if let (Some(Value::Object(actual_error)), Some(expected_error)) =
        (compared.get_mut("error"), expected.get("error"))
    {
        if expected_error.get("path").is_none() {
            let _ = actual_error.remove("path");
        }
        if expected_error.get("code").is_none() {
            let _ = actual_error.remove("code");
        }
    }
    assert_eq!(&compared, expected, "{label}");
}
