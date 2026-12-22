//! What:
//!  Outcome builders matching the normalized split round five corpus.
//! Why:
//!  The captured oracle replaces the disposable root,
//!  parser detail and operating-system error detail,
//!  keeping Node error names,
//!  codes and paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // normalizeOutcome(actual, root)
//! ```

/// Import the typed round five refusal.
use git_policy_cli_container_tests::split_round_five::RoundFiveError;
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
///  Replace the root and parser detail in one captured success string.
/// Why:
///  The broken lifted libraries list reason carries Node's or serde's parser
///  detail after a stable marker,
///  and only that detail differs between implementations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const at = text.indexOf('is not valid JSON: ');
/// return at === -1 ? text : `${text.slice(0, at + marker.length)}<json-error>`;
/// ```
pub fn normalize_success_string(
    text: &str,
    root: &str,
) -> String {
    // The string after the disposable root is replaced.
    let replaced: String = replace_root(text, root);
    // The stable marker before a JSON parser detail.
    let marker: &str = "is not valid JSON: ";
    let at: Option<usize> = replaced.find(marker);
    return match at {
        Some(index) => {
            let prefix: &str = &replaced[..index + marker.len()];
            format!("{prefix}<json-error>")
        }
        None => replaced,
    };
}

/// What:
///  Normalize every string of one JSON value.
/// Why:
///  One recursive pass normalizes every path and message the outcome carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizeRootValue(value: unknown, root: string): unknown
/// ```
pub fn normalize_root_value(
    value: &Value,
    root: &str,
) -> Value {
    return match value {
        Value::String(text) => {
            Value::String(normalize_success_string(text.as_str(), root))
        }
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| return normalize_root_value(item, root))
                .collect(),
        ),
        Value::Object(members) => {
            // The normalized object found so far.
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
    // The envelope's members.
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
    error: &RoundFiveError,
    root: &str,
) -> Value {
    // The inner error record.
    let mut record: Map<String, Value> = Map::new();
    let _ = record.insert("name".to_string(), Value::String(error.name().to_string()));
    if error.name() == "SyntaxError" {
        let _ = record.insert(
            "message".to_string(),
            Value::String("<json-parse-error>".to_string()),
        );
    } else if error.code().is_some() || error.path().is_some() {
        let _ = record.insert(
            "message".to_string(),
            Value::String("<os-error>".to_string()),
        );
        if let Some(code) = error.code() {
            let _ = record.insert("code".to_string(), Value::String(code.to_string()));
        }
        if let Some(path) = error.path() {
            let _ = record.insert(
                "path".to_string(),
                Value::String(replace_root(path.to_string_lossy().as_ref(), root)),
            );
        }
    } else {
        let _ = record.insert(
            "message".to_string(),
            Value::String(normalize_success_string(error.message().as_str(), root)),
        );
    }
    // The envelope around that record.
    let mut envelope: Map<String, Value> = Map::new();
    let _ = envelope.insert("ok".to_string(), Value::Bool(false));
    let _ = envelope.insert("error".to_string(), Value::Object(record));
    return Value::Object(envelope);
}
