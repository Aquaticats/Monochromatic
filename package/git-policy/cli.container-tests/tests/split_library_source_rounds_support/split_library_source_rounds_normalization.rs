//! What:
//!  Outcome builders matching the normalized split library source corpus.
//! Why:
//!  The captured oracle replaces the disposable root with `<root>` and
//!  operating-system error detail with `<os-error>`,
//!  keeping Node error names,
//!  codes and paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // normalizeOutcome(actual, root)
//! ```

/// Import the typed refusal the readers return.
use git_policy_cli_container_tests::split_placement_inputs_error::SplitPlacementInputsError;
/// Import the JSON map type for building envelopes without a macro.
use serde_json::Map;
/// Import JSON values for compared envelopes.
use serde_json::Value;

/// What:
///  Replace every occurrence of the disposable root in one text.
/// Why:
///  Paths and messages captured from TypeScript name the temporary root,
///  while the committed oracle uses the placeholder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(root).join('<root>');
/// ```
pub fn replace_root(
    text: &str,
    root: &str,
) -> String {
    if root.is_empty() {
        return text.to_string();
    }
    return text.replace(root, "<root>");
}

/// What:
///  Replace the root inside every string of a JSON value.
/// Why:
///  One recursive pass normalizes every path and message the outcome carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizeRoot(value: unknown, root: string): unknown
/// ```
pub fn normalize_root_value(
    value: &Value,
    root: &str,
) -> Value {
    return match value {
        Value::String(text) => Value::String(replace_root(text.as_str(), root)),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| return normalize_root_value(item, root))
                .collect(),
        ),
        Value::Object(members) => {
            let mut out: Map<String, Value> = Map::new();
            for (key, inner) in members {
                let _ = out.insert(key.clone(), normalize_root_value(inner, root));
            }
            Value::Object(out)
        }
        other => other.clone(),
    };
}

/// What:
///  Build a success envelope with the disposable root normalized.
/// Why:
///  Every operation compares one `{ ok: true, value }` shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: true, value: normalizeRootValue(value, root) }
/// ```
pub fn success_envelope(
    value: Value,
    root: &str,
) -> Value {
    let mut envelope: Map<String, Value> = Map::new();
    let _ = envelope.insert("ok".to_string(), Value::Bool(true));
    let _ = envelope.insert("value".to_string(), normalize_root_value(&value, root));
    return Value::Object(envelope);
}

/// What:
///  Build a refusal envelope matching the normalized TypeScript error record.
/// Why:
///  The typed Rust error reports its variant,
///  while the oracle records the Node class name,
///  normalized message and any code or path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: false, error: { name, message, code?, path? } }
/// ```
pub fn error_envelope(
    error: &SplitPlacementInputsError,
    root: &str,
) -> Value {
    // The inner error record.
    let mut record: Map<String, Value> = Map::new();
    let _ = record.insert("name".to_string(), Value::String(error.name().to_string()));
    match error {
        SplitPlacementInputsError::Read {
            path,
            ..
        } => {
            let _ = record.insert(
                "message".to_string(),
                Value::String("<os-error>".to_string()),
            );
            if let Some(code) = error.code() {
                let _ = record.insert("code".to_string(), Value::String(code.to_string()));
            }
            let _ = record.insert(
                "path".to_string(),
                Value::String(replace_root(path.to_string_lossy().as_ref(), root)),
            );
        }
        SplitPlacementInputsError::Parse {
            ..
        } => {
            let _ = record.insert(
                "message".to_string(),
                Value::String("<json-parse-error>".to_string()),
            );
        }
        SplitPlacementInputsError::NotObject {
            ..
        } => {
            let _ = record.insert("message".to_string(), Value::String(error.message()));
        }
    }
    // The envelope around that record.
    let mut envelope: Map<String, Value> = Map::new();
    let _ = envelope.insert("ok".to_string(), Value::Bool(false));
    let _ = envelope.insert("error".to_string(), Value::Object(record));
    return Value::Object(envelope);
}

/// What:
///  Compare one actual envelope against its captured expected envelope.
/// Why:
///  Node omits a path on some errors while Rust always knows the read path;
///  every other field is compared exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(actual, expected);
/// ```
pub fn compare_envelope(
    actual: Value,
    expected: &Value,
    label: &str,
) {
    // The actual envelope with fields the oracle omits removed.
    let mut compared: Value = actual;
    if let (Some(Value::Object(actual_error)), Some(expected_error)) =
        (compared.get_mut("error"), expected.get("error"))
        && expected_error.get("path").is_none()
    {
        let _ = actual_error.remove("path");
    }
    assert_eq!(&compared, expected, "{label}");
}
