//! String field and string list readers for JSON fixture values.

use serde_json::Value;

/// Read one string field of a JSON object.
pub fn text<'a>(
    value: &'a Value,
    key: &str,
) -> &'a str {
    return value[key]
        .as_str()
        .unwrap_or_else(|| panic!("field {key} is a string"));
}

/// Read a JSON array of strings.
pub fn strings(value: &Value) -> Vec<String> {
    let items: &Vec<Value> = value.as_array().expect("string list");
    return items
        .iter()
        .map(|item| return item.as_str().expect("string item").to_owned())
        .collect();
}
