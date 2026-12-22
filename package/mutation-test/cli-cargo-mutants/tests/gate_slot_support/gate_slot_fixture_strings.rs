//! What:
//!  Reading string arrays from committed slot usage fixtures.
//! Why:
//!  Argument and command rows are JSON string arrays.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! value as string[];
//! ```

use serde_json::Value;

/// Reads an array of strings from a JSON value.
pub fn strings(value: &Value) -> Vec<String> {
    return value
        .as_array()
        .expect("fixture string array exists")
        .iter()
        .map(|item| return String::from(item.as_str().expect("fixture array item is text")))
        .collect();
}
