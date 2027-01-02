#![allow(dead_code)]
//! What:
//!     Builds the JSON answers of the Compute Engine stand-in.
//! Why:
//!     These helpers stood as copies in the tests of this package and are kept here once.

/// Import a type the helpers in this module use.
use serde_json::Value;

/// Build an items answer from a list.
pub(crate) fn items_body(items: Vec<Value>) -> String {
    let mut root = serde_json::Map::new();
    root.insert("items".to_owned(), Value::Array(items));
    return Value::Object(root).to_string();
}

/// Build a JSON error body with one message.
pub(crate) fn error_body(message: &str) -> String {
    let mut error = serde_json::Map::new();
    error.insert("message".to_owned(), Value::from(message));
    let mut root = serde_json::Map::new();
    root.insert("error".to_owned(), Value::Object(error));
    return Value::Object(root).to_string();
}

/// Read the zone named in a Compute Engine resource path.
pub(crate) fn zone_of_path(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').collect();
    for (index, part) in parts.iter().enumerate() {
        if *part == "zones"
            && let Some(zone) = parts.get(index + 1)
        {
            return (*zone).to_owned();
        }
    }
    return String::new();
}
