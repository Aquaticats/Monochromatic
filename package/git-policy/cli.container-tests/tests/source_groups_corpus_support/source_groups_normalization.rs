//! What:
//!  The documented normalizations of captured source-group-map outcomes.
//! Why:
//!  Disposable roots and operating-system or JSON-parser error wording differ between
//!  the captured TypeScript run and the Rust run;
//!  every other sentence is compared byte for byte.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! normalizeDeep(outcome, root)
//! ```

/// Import JSON values for outcome records.
use serde_json::Value;

/// The operating-system error spellings Rust prints that the corpus writes as `<os-error>`.
const RUST_OS_ERRORS: &[&str] = &[
    "No such file or directory (os error 2)",
    "Not a directory (os error 20)",
    "Permission denied (os error 13)",
    "Is a directory (os error 21)",
    "File exists (os error 17)",
];

/// The configuration reader's marker before a parser detail.
const JSONC_MARKER: &str = "The configuration cannot be read as JSON with comments: ";

/// The one parser detail the corpus keeps.
const NOT_AN_ARRAY_DETAIL: &str = "the configuration is not an array of blocks";

/// Normalize one message's disposable root and error detail.
pub fn normalize_text(
    text: &str,
    root: &str,
) -> String {
    let mut out: String = if root.is_empty() {
        text.to_string()
    } else {
        text.replace(root, "<root>")
    };
    for spelling in RUST_OS_ERRORS {
        out = out.replace(spelling, "<os-error>");
    }
    if let Some(at) = out.find(JSONC_MARKER) {
        let detail_start: usize = at + JSONC_MARKER.len();
        let detail: &str = &out[detail_start..];
        if detail != NOT_AN_ARRAY_DETAIL {
            out = format!("{}<json-parse-error>", &out[..detail_start]);
        }
    }
    return out;
}

/// Normalize every string inside one outcome record.
pub fn normalize_value(
    value: &Value,
    root: &str,
) -> Value {
    return match value {
        Value::String(text) => Value::String(normalize_text(text, root)),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| return normalize_value(item, root))
                .collect(),
        ),
        Value::Object(members) => {
            let mut out = serde_json::Map::new();
            for (key, inner) in members {
                let _ = out.insert(key.clone(), normalize_value(inner, root));
            }
            if out.get("name").and_then(Value::as_str) == Some("SyntaxError") {
                let _ = out.insert(
                    "message".to_string(),
                    Value::String("<json-parse-error>".to_string()),
                );
            }
            Value::Object(out)
        }
        other => other.clone(),
    };
}

/// Build one captured success outcome.
pub fn success_outcome(value: Value) -> Value {
    let mut out = serde_json::Map::new();
    let _ = out.insert("ok".to_string(), Value::Bool(true));
    let _ = out.insert("value".to_string(), value);
    return Value::Object(out);
}

/// Build one captured refusal outcome.
pub fn error_outcome(
    name: &str,
    message: String,
    findings: Option<Vec<String>>,
    root: &str,
) -> Value {
    let mut error = serde_json::Map::new();
    let _ = error.insert("name".to_string(), Value::String(name.to_string()));
    let _ = error.insert(
        "message".to_string(),
        Value::String(normalize_text(&message, root)),
    );
    if let Some(entries) = findings {
        let items: Vec<Value> = entries
            .into_iter()
            .map(|entry| return Value::String(entry))
            .collect();
        let _ = error.insert("findings".to_string(), Value::Array(items));
    }
    let mut out = serde_json::Map::new();
    let _ = out.insert("ok".to_string(), Value::Bool(false));
    let _ = out.insert("error".to_string(), Value::Object(error));
    return normalize_value(&Value::Object(out), root);
}
