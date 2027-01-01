//! What:
//!  Normalization of disposable paths,
//!  process ids and Node-style system error wording in fixture comparisons.
//! Why:
//!  Captured rows replace only fields that vary between runs and machines.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! value.replaceAll(root, '<root>').replaceAll(String(process.pid), '<pid>');
//! ```

use serde_json::Value;

/// Normalizes a JSON value's strings.
pub fn normalize(
    value: &Value,
    root: &str,
    pid: &str,
) -> Value {
    return match value {
        Value::String(text) => {
            let mut replaced: String = text.replace(root, "<root>");
            if !pid.is_empty() {
                replaced = replaced.replace(pid, "<pid>");
            }
            return Value::String(replace_system_error(replaced.as_str()));
        }
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| return normalize(item, root, pid))
                .collect(),
        ),
        Value::Object(entries) => {
            let mut mapped = serde_json::Map::new();
            for (key, item) in entries {
                mapped.insert(key.clone(), normalize(item, root, pid));
            }
            return Value::Object(mapped);
        }
        other => other.clone(),
    };
}

/// Replaces a parenthesized Node-style system error with one token.
pub fn replace_system_error(text: &str) -> String {
    let mut result: String = String::new();
    let mut rest: &str = text;
    loop {
        let found: Option<usize> = rest.find("(Error: ");
        let start: usize = match found {
            Some(index) => index,
            None => {
                result.push_str(rest);
                return result;
            }
        };
        let after_start: &str = &rest[start..];
        let mut depth: usize = 0;
        let mut close: Option<usize> = None;
        for (index, character) in after_start.chars().enumerate() {
            if character == '(' {
                depth += 1;
            }
            if character == ')' {
                depth -= 1;
                if depth == 0 {
                    close = Some(index);
                    break;
                }
            }
        }
        let end: usize = match close {
            Some(index) => index,
            None => {
                result.push_str(rest);
                return result;
            }
        };
        result.push_str(&rest[..start]);
        result.push_str("(<system error>)");
        rest = &after_start[end + 1..];
    }
}
