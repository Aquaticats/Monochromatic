//! The committed TypeScript capture this suite compares the Rust port with.

use serde_json::Value;

/// The whole captured fixture document.
pub fn fixture_document() -> Value {
    let text: &str = include_str!("../../fixtures/assert-machine-commands-and-logs/cases.json");
    return serde_json::from_str(text).expect("assert machine commands fixture is JSON");
}

/// One text field the fixture holds at a path of object keys.
pub fn fixture_text<'a>(
    value: &'a Value,
    keys: &[&str],
) -> &'a str {
    let mut current: &Value = value;
    for key in keys {
        current = current
            .get(*key)
            .unwrap_or_else(|| panic!("fixture key {key}"));
    }
    return current
        .as_str()
        .unwrap_or_else(|| panic!("fixture key {keys:?} is text"));
}

/// One numeric field the fixture holds at a path of object keys.
pub fn fixture_u64(
    value: &Value,
    keys: &[&str],
) -> u64 {
    let mut current: &Value = value;
    for key in keys {
        current = current
            .get(*key)
            .unwrap_or_else(|| panic!("fixture key {key}"));
    }
    return current
        .as_u64()
        .unwrap_or_else(|| panic!("fixture key {keys:?} is a number"));
}

/// One string list the fixture holds at a path of object keys.
pub fn fixture_strings(
    value: &Value,
    keys: &[&str],
) -> Vec<String> {
    let mut current: &Value = value;
    for key in keys {
        current = current
            .get(*key)
            .unwrap_or_else(|| panic!("fixture key {key}"));
    }
    return current
        .as_array()
        .unwrap_or_else(|| panic!("fixture key {keys:?} is a list"))
        .iter()
        .map(|item| return item.as_str().expect("fixture list item is text").to_owned())
        .collect();
}
