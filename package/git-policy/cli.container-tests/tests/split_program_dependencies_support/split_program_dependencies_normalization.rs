//! What:
//!  Outcome builders and normalization matching the captured split program
//!  dependencies corpus.
//! Why:
//!  The captured oracle replaces the disposable root with `<root>`,
//!  operating-system read detail with `<os-error>`,
//!  and parser detail with `<json-parse-error>` or `<json-error>`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // normalizeOutcome(actual, root)
//! ```

/// Import JSON maps for building envelopes without a macro.
use serde_json::Map;
/// Import JSON values for compared envelopes.
use serde_json::Value;

// The marker before the lifted-libraries parser or operating-system detail.
const INVALID_JSON_MARKER: &str = "package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json is not valid JSON: ";

/// What:
///  Build a JSON object from key and value pairs.
/// Why:
///  Outcome builders construct records without implicit unwrap macros.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(pairs);
/// ```
pub fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    // The object being built.
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        let _ = map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

// Whether a text carries an operating-system read failure detail.
fn has_os_error(text: &str) -> bool {
    return text.contains("(os error ")
        || text.contains("EACCES:")
        || text.contains("ENOENT:")
        || text.contains("EISDIR:")
        || text.contains("Permission denied");
}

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
///  Normalize one string field of an outcome.
/// Why:
///  The disposable root and the documented parser or operating-system detail
///  vary between runs and implementations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // normalizeString(text, root)
/// ```
pub fn normalize_string(
    text: &str,
    root: &str,
) -> String {
    // The sentence with its disposable root replaced.
    let mut out: String = replace_root(text, root);
    if let Some(at) = out.find(INVALID_JSON_MARKER) {
        let head_end: usize = at + INVALID_JSON_MARKER.len();
        let head: String = out[..head_end].to_string();
        let tail: String = out[head_end..].to_string();
        let kept: &str = if has_os_error(tail.as_str()) {
            "<os-error>"
        } else {
            "<json-error>"
        };
        out = format!("{head}{kept}");
    }
    if has_os_error(out.as_str()) {
        return "<os-error>".to_string();
    }
    return out;
}

/// What:
///  Normalize every string inside one JSON value.
/// Why:
///  One pass normalizes paths,
///  reasons and error messages in a compared outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizeValue(value: unknown, root: string): unknown
/// ```
pub fn normalize_value(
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
                let _ = out.insert(key.clone(), normalize_value(inner, root));
            }
            Value::Object(out)
        }
        other => other.clone(),
    };
}

/// What:
///  Compare one actual envelope against its captured expected envelope.
/// Why:
///  Fields the TypeScript oracle omits on an error are not demanded here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(actual, expected);
/// ```
pub fn compare_envelope(
    actual: &Value,
    expected: &Value,
    label: &str,
) {
    // The actual envelope with fields the oracle omits removed.
    let mut compared: Value = actual.clone();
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
    assert_eq!(
        &compared,
        expected,
        "case {label} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&compared).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
}
