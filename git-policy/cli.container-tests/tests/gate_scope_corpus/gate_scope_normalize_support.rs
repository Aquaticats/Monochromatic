//! Placeholder and error normalization for the gate scope corpus tests.

use std::path::Path;

use serde_json::Value;

/// Placeholders and error normalizations for one captured comparison.
pub struct NormalizeContext {
    /// The disposable scratch root.
    pub root: Option<String>,
    /// The captured main commit short hash.
    pub main_sha: Option<String>,
    /// The captured gate commit short hash.
    pub gate_sha: Option<String>,
    /// Whether to replace dynamic basic ISO stamps.
    pub stamp: bool,
    /// Whether to truncate after the path unknown marker.
    pub runtime_error: bool,
    /// Whether to truncate after the command start refusal marker.
    pub start_error: bool,
}

impl NormalizeContext {
    /// A context replacing one scratch root and dynamic stamps.
    pub fn root(root: &Path) -> Self {
        return Self {
            root: Some(root.to_string_lossy().into_owned()),
            main_sha: None,
            gate_sha: None,
            stamp: true,
            runtime_error: false,
            start_error: false,
        };
    }
}

/// Replace dynamic basic ISO stamps with `<stamp>`.
fn replace_stamps(text: &str) -> String {
    let bytes: &[u8] = text.as_bytes();
    let mut result: String = String::new();
    let mut index: usize = 0;
    while index + 20 <= bytes.len() {
        let candidate: &[u8] = &bytes[index..index + 20];
        let shape: bool = candidate[8] == b'T'
            && (candidate[15] == b'+' || candidate[15] == b'-')
            && candidate
                .iter()
                .enumerate()
                .all(|(place, byte)| return place == 8 || place == 15 || byte.is_ascii_digit());
        if shape && text.is_char_boundary(index) && text.is_char_boundary(index + 20) {
            result.push_str("<stamp>");
            index += 20;
            continue;
        }
        let character: char = match text[index..].chars().next() {
            Some(found) => found,
            None => break,
        };
        result.push(character);
        index += character.len_utf8();
    }
    result.push_str(&text[index..]);
    return result;
}

/// Normalize one text for comparison with a captured expected value.
pub fn normalize_text(
    text: &str,
    context: &NormalizeContext,
) -> String {
    let mut result: String = text.to_string();
    if let Some(root) = &context.root {
        result = result.replace(root.as_str(), "<root>");
    }
    if let Some(main_sha) = &context.main_sha {
        result = result.replace(main_sha.as_str(), "<main-sha>");
    }
    if let Some(gate_sha) = &context.gate_sha {
        result = result.replace(gate_sha.as_str(), "<gate-sha>");
    }
    if context.stamp {
        result = replace_stamps(result.as_str());
    }
    if context.runtime_error
        && let Some((prefix, _rest)) =
            result.split_once("could not be looked at, so what it is stays unknown: ")
    {
        result =
            format!("{prefix}could not be looked at, so what it is stays unknown: <runtime-error>");
    }
    if context.start_error
        && let Some((prefix, _rest)) = result.split_once("could not be run: ")
    {
        result = format!("{prefix}could not be run: <start-error>");
    }
    return result;
}

/// Normalize every string in a JSON value.
pub fn normalize_value(
    value: &Value,
    context: &NormalizeContext,
) -> Value {
    return match value {
        Value::String(text) => Value::String(normalize_text(text.as_str(), context)),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| return normalize_value(item, context))
                .collect(),
        ),
        Value::Object(fields) => {
            let mut result = serde_json::Map::new();
            for (name, entry) in fields {
                result.insert(name.clone(), normalize_value(entry, context));
            }
            Value::Object(result)
        }
        other => other.clone(),
    };
}
