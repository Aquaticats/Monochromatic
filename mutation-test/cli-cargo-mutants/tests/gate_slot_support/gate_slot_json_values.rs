//! What:
//!  Small JSON value builders for fixture comparisons without the `json!` macro.
//! Why:
//!  Test rows compare captured object shapes through ordinary constructors.

use serde_json::Value;

/// Builds one JSON object from key and value pairs.
pub fn object(pairs: Vec<(&str, Value)>) -> Value {
    let mut map = serde_json::Map::new();
    for (key, value) in pairs {
        map.insert(String::from(key), value);
    }
    return Value::Object(map);
}

/// Builds one JSON string value.
pub fn text(value: &str) -> Value {
    return Value::String(String::from(value));
}

/// Builds one JSON number value.
pub fn number(value: u64) -> Value {
    return Value::Number(serde_json::Number::from(value));
}

/// Builds one JSON array value.
pub fn array(values: Vec<Value>) -> Value {
    return Value::Array(values);
}
