//! JSON object construction without the unwrapping json macro.

use serde_json::{
    Map,
    Value,
};

/// Build a JSON object from named values.
pub fn object_value(entries: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in entries {
        map.insert(key.to_owned(), value);
    }
    return Value::Object(map);
}
