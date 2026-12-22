//! What:
//!  Reading the committed mutation-launcher fixtures and expanding their root tokens.
//! Why:
//!  Every launcher replay test reads the captured corpus and substitutes its disposable root
//!  without depending on the host working directory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.parse(fs.readFileSync(path, 'utf8'));
//! ```

/// Import JSON values for fixture reading and comparison.
use serde_json::Value;
/// Import sorted maps for fixture environments.
use std::collections::BTreeMap;
/// Import filesystem reading for committed fixtures.
use std::fs;
/// Import path construction for fixture folders.
use std::path::Path;

/// What:
///  Read one committed mutation-launcher fixture file by name.
/// Why:
///  Tests name the captured corpus directly and never rebuild expected values.
pub fn load_launcher_fixture(name: &str) -> Value {
    // What: Build the path below the mutation-launcher fixture folder.
    // Why: Cargo runs integration tests from the package root.
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join("mutation-launcher")
        .join(name);
    // What: Read the committed fixture text.
    // Why: Every fixture file is a committed JSON document.
    let text: String = fs::read_to_string(path).expect("committed fixture is readable");
    // What: Parse the fixture JSON.
    // Why: Rows and expected objects are read as typed JSON values.
    return serde_json::from_str(text.as_str()).expect("committed fixture is valid JSON");
}

/// What:
///  Read a required string member of a JSON object.
/// Why:
///  Fixture rows name every input and expected field explicitly.
pub fn text_field<'value>(
    object: &'value Value,
    key: &str,
) -> &'value str {
    // What: Borrow the string member or panic on a malformed fixture.
    // Why: Every row field this helper reads is committed text.
    return object
        .get(key)
        .and_then(Value::as_str)
        .expect("fixture text field exists");
}

/// What:
///  Read a JSON array of strings into owned text.
/// Why:
///  Argument lists and path names keep their captured order.
pub fn string_list(value: &Value) -> Vec<String> {
    // What: Borrow the array or panic on a malformed fixture.
    // Why: Captured string lists are always arrays.
    let items = value.as_array().expect("fixture value is an array");
    // What: Convert each item into owned text in order.
    // Why: Command arguments and expected lists preserve order.
    let mut result: Vec<String> = Vec::<String>::new();
    for item in items {
        result.push(String::from(
            item.as_str().expect("fixture list item is text"),
        ));
    }
    return result;
}

/// What:
///  Read a JSON object of string values into a sorted map.
/// Why:
///  Launcher environments and expected path kinds are string maps.
pub fn string_map(value: &Value) -> BTreeMap<String, String> {
    // What: Borrow the object or panic on a malformed fixture.
    // Why: Captured environments are always JSON objects.
    let entries = value.as_object().expect("fixture value is an object");
    // What: Create the sorted map of string values.
    // Why: Passing a BTreeMap to a child environment keeps deterministic order.
    let mut result: BTreeMap<String, String> = BTreeMap::<String, String>::new();
    for (key, entry) in entries {
        result.insert(
            String::from(key.as_str()),
            String::from(entry.as_str().expect("fixture map value is text")),
        );
    }
    return result;
}

/// What:
///  Replace every `<root>` token in one text with the disposable root path.
/// Why:
///  Committed rows use a placeholder instead of a machine-specific path.
pub fn expand_text(
    text: &str,
    root: &Path,
) -> String {
    // What: Convert the root path to display text once.
    // Why: Every placeholder in the fixture uses this one spelling.
    let root_text: String = root.to_string_lossy().into_owned();
    return text.replace("<root>", root_text.as_str());
}

/// What:
///  Replace the disposable root path in one text with `<root>`.
/// Why:
///  Actual launcher output and recorded calls compare against the normalized oracle.
pub fn normalize_text(
    text: &str,
    root: &Path,
) -> String {
    // What: Convert the root path to display text once.
    // Why: Every occurrence of the root is replaced by one placeholder.
    let root_text: String = root.to_string_lossy().into_owned();
    return text.replace(root_text.as_str(), "<root>");
}

/// What:
///  Recursively normalize every string inside a JSON value.
/// Why:
///  Recorded call arguments and environments contain the disposable root path.
pub fn normalize_value(
    value: &Value,
    root: &Path,
) -> Value {
    // What: Normalize strings and descend through arrays and objects.
    // Why: Call records nest environments and argument lists.
    return match value {
        Value::String(text_value) => Value::String(normalize_text(text_value.as_str(), root)),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| return normalize_value(item, root))
                .collect(),
        ),
        Value::Object(entries) => {
            // What: Build a new object with each nested value normalized.
            // Why: JSON object key order does not matter to field comparison.
            let mut normalized = serde_json::Map::new();
            for (key, entry) in entries {
                normalized.insert(key.clone(), normalize_value(entry, root));
            }
            Value::Object(normalized)
        }
        other => other.clone(),
    };
}
