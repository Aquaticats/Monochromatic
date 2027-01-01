//! What:
//!  Input field extraction and result conversion helpers for the fixture case handlers.
//! Why:
//!  Every fixture operation reads named fields from one case input and returns one JSON value.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const input = testCase.input; return runOperation(input);
//! ```

/// What:
///  `JsObject` and `JsValue` are the ordered JSON tree used for inputs and results.
/// Why:
///  Handlers build returned fixture values from typed production results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // return { number, path };
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};
/// What:
///  `ScoredNames` is the typed record handlers pass into production functions.
/// Why:
///  Fixture cases describe the four outcome lists by JSON field name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type ScoredNames
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_scored_names::ScoredNames;
/// What:
///  `Path` names the disposable case root used to fill `<root>` tokens.
/// Why:
///  Input paths are recorded relative to a disposable root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replace '<root>' with root
/// ```
use std::path::Path;

/// What:
///  `replace_root(text: &str, root: &Path) -> String` fills the `<root>` token with the case root.
///       `&str` borrows the text and `String` owns the substituted path.
/// Why:
///  Captured inputs keep `<root>` so they replay in any disposable directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll('<root>', root);
/// ```
pub fn replace_root(
    text: &str,
    root: &Path,
) -> String {
    // What: Borrow the disposable root path as text.
    // Why:  The input replacement needs the path string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rootText = String(root);
    // ```
    let root_string = root.to_string_lossy();
    // What: `text.replace` returns an owned string with every token replaced.
    // Why:  Every path input names files below this case root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.replaceAll('<root>', rootText);
    // ```
    return text.replace("<root>", &root_string);
}

/// What:
///  `input_string(input, key, root) -> String` reads one string input and fills its root token.
/// Why:
///  Operations that take path strings need the disposable root substituted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// input[key].replaceAll('<root>', root);
/// ```
pub fn input_string(
    input: &serde_json::Value,
    key: &str,
    root: &Path,
) -> String {
    let text = input
        .get(key)
        .and_then(serde_json::Value::as_str)
        .expect("input string field exists");
    return replace_root(text, root);
}

/// What:
///  `input_string_array(input, key, root) -> Vec<String>` reads one string-list input and fills root tokens.
/// Why:
///  Commands,
///  condition lists and attempt paths use string arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// input[key].map((item) => item.replaceAll('<root>', root));
/// ```
pub fn input_string_array(
    input: &serde_json::Value,
    key: &str,
    root: &Path,
) -> Vec<String> {
    let values = input
        .get(key)
        .and_then(serde_json::Value::as_array)
        .expect("input string-array field exists");
    let mut strings: Vec<String> = Vec::new();
    for value in values {
        let text = value.as_str().expect("input array item is a string");
        strings.push(replace_root(text, root));
    }
    return strings;
}

/// What:
///  `optional_string_array(input, key, root) -> Option<Vec<String>>` reads an optional string-list input.
/// Why:
///  `keyParts` may be absent when a campaign has no product conditions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// input[key] === undefined ? undefined : input[key].map(...);
/// ```
pub fn optional_string_array(
    input: &serde_json::Value,
    key: &str,
    root: &Path,
) -> Option<Vec<String>> {
    return input
        .get(key)
        .map(|_value| return input_string_array(input, key, root));
}

/// What:
///  `parse_scored_names(value: &serde_json::Value) -> ScoredNames` builds the typed record from one JSON object.
/// Why:
///  Fixture cases describe earlier and later scored names as four JSON arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ caught: [], missed: [], timeout: [], unviable: [], ...value });
/// ```
pub fn parse_scored_names(value: &serde_json::Value) -> ScoredNames {
    return ScoredNames {
        caught: strings_of(value, "caught"),
        missed: strings_of(value, "missed"),
        timeout: strings_of(value, "timeout"),
        unviable: strings_of(value, "unviable"),
    };
}

/// What:
///  `strings_of(value: &serde_json::Value, key: &str) -> Vec<String>` reads one string array field.
/// Why:
///  A scored name record has four string list fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...value[key]];
/// ```
pub fn strings_of(
    value: &serde_json::Value,
    key: &str,
) -> Vec<String> {
    let values = value
        .get(key)
        .and_then(serde_json::Value::as_array)
        .expect("scored-name field is an array");
    let mut strings: Vec<String> = Vec::new();
    for item in values {
        let text = item.as_str().expect("scored-name entry is a string");
        strings.push(text.to_owned());
    }
    return strings;
}

/// What:
///  `input_scored_names(input, key) -> ScoredNames` reads one scored name record from a case input.
/// Why:
///  Count,
///  seed and overlay cases carry scored records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// input[key]
/// ```
pub fn input_scored_names(
    input: &serde_json::Value,
    key: &str,
) -> ScoredNames {
    let value = input.get(key).expect("input scored-name field exists");
    return parse_scored_names(value);
}

/// What:
///  `optional_input_scored_names(input, key) -> Option<ScoredNames>` reads an optional scored record.
/// Why:
///  A resumed attempt may inherit names from pass one or none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// input[key] === undefined ? undefined : input[key]
/// ```
pub fn optional_input_scored_names(
    input: &serde_json::Value,
    key: &str,
) -> Option<ScoredNames> {
    let value = input.get(key)?;
    return Some(parse_scored_names(value));
}

/// What:
///  `scored_names_value(names: &ScoredNames) -> JsValue` converts a typed scored record to a JSON value.
/// Why:
///  Fixture expected values compare the returned outcome lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return { caught: names.caught, missed: names.missed, timeout: names.timeout, unviable: names.unviable };
/// ```
pub fn scored_names_value(names: &ScoredNames) -> JsValue {
    let mut object = JsObject::new();
    object.set("caught".to_string(), string_list_value(&names.caught));
    object.set("missed".to_string(), string_list_value(&names.missed));
    object.set("timeout".to_string(), string_list_value(&names.timeout));
    object.set("unviable".to_string(), string_list_value(&names.unviable));
    return JsValue::object(object);
}

/// What:
///  `string_list_value(items: &[String]) -> JsValue` wraps a borrowed string list as a JSON array.
/// Why:
///  Returned path and name lists compare against fixture arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return [...items];
/// ```
pub fn string_list_value(items: &[String]) -> JsValue {
    return JsValue::strings(items);
}

/// What:
///  `number_list_value(items: &[usize]) -> JsValue` wraps a borrowed number list as a JSON array.
/// Why:
///  `plannedMutantCount` returns zero or one length number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return [...items];
/// ```
pub fn number_list_value(items: &[usize]) -> JsValue {
    let mut values: Vec<JsValue> = Vec::new();
    for item in items {
        values.push(JsValue::number_from_integer(*item as i64));
    }
    return JsValue::array(values);
}
