//! Small JSON readers and builders for the committed fixture cases.

use std::fs;

use serde_json::{
    Map,
    Value,
};

use crate::support::paths::fixture_directory;

/// Read and parse the committed cases document.
pub fn load_cases() -> Value {
    let path = fixture_directory().join("cases.json");
    let text: String = fs::read_to_string(path.as_path()).expect("fixture cases are readable");
    return serde_json::from_str(text.as_str()).expect("fixture cases are valid JSON");
}

/// Read one object member as a string.
pub fn text<'value>(
    value: &'value Value,
    key: &str,
) -> &'value str {
    return value[key]
        .as_str()
        .expect("expected string member");
}

/// Read one JSON string array as owned strings.
pub fn string_list(value: &Value) -> Vec<String> {
    let mut strings: Vec<String> = Vec::new();
    for item in value.as_array().expect("expected array") {
        strings.push(
            item.as_str()
                .expect("array item is string")
                .to_string(),
        );
    }
    return strings;
}

/// Build one JSON array from borrowed string words.
pub fn string_array(words: &[&str]) -> Value {
    let mut items: Vec<Value> = Vec::new();
    for word in words {
        items.push(Value::String((*word).to_owned()));
    }
    return Value::Array(items);
}

/// Build one JSON object from named values.
pub fn object_value(entries: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in entries {
        map.insert(key.to_owned(), value);
    }
    return Value::Object(map);
}
