//! What:
//!  Reading a JSON string array into owned Rust strings.
//! Why:
//!  Captured argument lists and unit names are string arrays in order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! value as string[]
//! ```

/// Import JSON values for fixture parsing.
use serde_json::Value;

/// What:
///  Read a JSON array of strings in order.
/// Why:
///  Rust request records own their argument texts.
pub fn string_list(value: &Value) -> Vec<String> {
    // What: Borrow the JSON array or panic on a malformed fixture.
    // Why: Every fixture string list is an array.
    let items = value.as_array().expect("fixture value is an array");
    // What: Convert each item to an owned string in order.
    // Why: The captured order is part of every contract.
    let mut result: Vec<String> = Vec::<String>::new();
    for item in items {
        result.push(String::from(
            item.as_str().expect("fixture list item is text"),
        ));
    }
    return result;
}
