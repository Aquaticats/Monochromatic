//! What:
//!  Outcome envelopes and normalization for the split sidecar positions
//!  corpus.
//! Why:
//!  Captured outcomes replace the disposable root and parser or operating
//!  system detail while keeping names,
//!  codes and paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! normalizeOutcome(actual, root);
//! ```

/// Import the tree refusal type for path extraction.
use git_policy_cli_container_tests::split_placement_tree::SplitPlacementTreeError;
/// Import the input read refusal type for path extraction.
use git_policy_cli_container_tests::split_placement_inputs::SplitPlacementInputsError;
/// Import JSON values and maps for envelopes without a macro.
use serde_json::{
    Map,
    Value,
};

// Build a JSON object from key and value pairs without an unwrapping macro.
pub(super) fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        let _ = map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

// Replace the disposable root and parser or operating system detail in a text.
pub(super) fn normalize_text(
    text: &str,
    root: &str,
) -> String {
    let out: String = if root.is_empty() {
        text.to_string()
    } else {
        text.replace(root, "<root>")
    };
    for marker in ["is not valid JSON: ", "could not be read: "] {
        if let Some(at) = out.find(marker) {
            let head_end: usize = at + marker.len();
            let replacement: &str = if marker == "could not be read: " {
                "<os-error>"
            } else {
                "<json-parse-error>"
            };
            return format!("{}{}", &out[..head_end], replacement);
        }
    }
    if out.contains("(os error ") {
        return "<os-error>".to_string();
    }
    return out;
}

// Normalize every string inside one JSON value.
fn normalize_value(
    value: &Value,
    root: &str,
) -> Value {
    return match value {
        Value::String(text) => Value::String(normalize_text(text.as_str(), root)),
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

// Build a success envelope with the disposable root normalized.
pub(super) fn success_envelope(
    value: &Value,
    root: &str,
) -> Value {
    return object_of(vec![
        ("ok", Value::Bool(true)),
        ("value", normalize_value(value, root)),
    ]);
}

// Build a normalized rejection envelope from a name and sentence.
pub(super) fn error_envelope(
    name: &str,
    message: &str,
    code: Option<&str>,
    path: Option<String>,
    root: &str,
) -> Value {
    let mut record: Map<String, Value> = Map::new();
    let _ = record.insert("name".to_string(), Value::String(name.to_string()));
    let normalized_message: String = if name == "SyntaxError" {
        "<json-parse-error>".to_string()
    } else {
        normalize_text(message, root)
    };
    let _ = record.insert(
        "message".to_string(),
        Value::String(normalized_message),
    );
    if let Some(code_text) = code {
        let _ = record.insert("code".to_string(), Value::String(code_text.to_string()));
    }
    if let Some(path_text) = path {
        let _ = record.insert(
            "path".to_string(),
            Value::String(normalize_text(path_text.as_str(), root)),
        );
    }
    return object_of(vec![
        ("ok", Value::Bool(false)),
        ("error", Value::Object(record)),
    ]);
}

// Convert a tree error path to text for the envelope.
pub(super) fn tree_error_path(error: &SplitPlacementTreeError) -> Option<String> {
    return error
        .path()
        .map(|path| return path.to_string_lossy().into_owned());
}

// Convert an input read error path to text for the envelope.
pub(super) fn input_error_path(error: &SplitPlacementInputsError) -> Option<String> {
    return error
        .path()
        .map(|path| return path.to_string_lossy().into_owned());
}
