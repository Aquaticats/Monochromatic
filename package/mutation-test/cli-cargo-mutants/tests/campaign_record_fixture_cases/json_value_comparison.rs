//! What:
//!  Value conversion and deep comparison for the fixture replay helpers.
//! Why:
//!  Fixture inputs and expected values convert between serde_json and the ordered JSON tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // assert.deepEqual(actual, expected)
//! ```

/// What:
///  `JsObject` and `JsValue` are the ordered JSON tree converted to and from fixture JSON.
/// Why:
///  The comparison keeps JSON kinds and object member order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(JSON.stringify(value))
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};
/// What:
///  `Path` names the disposable root whose path the comparison normalizes.
/// Why:
///  Actual paths differ only by the temporary root directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const rootText = root;
/// ```
use std::path::Path;

/// What:
///  `convert_serde_json` converts a fixture JSON value into the ordered JSON tree for comparison.
///       `&serde_json::Value` borrows the parsed fixture and `JsValue` owns the converted tree.
/// Why:
///  The replay helper looks up case fields with serde_json while production returns ordered values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(JSON.stringify(value))
/// ```
pub fn convert_serde_json(value: &serde_json::Value) -> JsValue {
    // What: Match the fixture JSON kind before converting it.
    // Why:  Every JSON kind maps to one ordered-tree variant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (value === null) return null;
    // ```
    match value {
        serde_json::Value::Null => {
            return JsValue::Null;
        }
        serde_json::Value::Bool(flag) => {
            return JsValue::Bool(*flag);
        }
        serde_json::Value::Number(number) => {
            // What: Check whether the fixture wrote a whole integer.
            // Why:  Counts stay in the integer form while fractions use doubles.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (Number.isInteger(value)) return value;
            // ```
            match number.as_i64() {
                Some(integer) => {
                    return JsValue::number_from_integer(integer);
                }
                None => {
                    // What: `number.as_f64()` reads the fixture's double when it was not an integer.
                    // Why:  Fixture fractions and exponents convert to JavaScript doubles.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return Number(value);
                    // ```
                    match number.as_f64() {
                        Some(double) => {
                            return JsValue::number_from_f64(double);
                        }
                        None => {
                            return JsValue::Null;
                        }
                    }
                }
            }
        }
        serde_json::Value::String(text) => {
            return JsValue::string(text);
        }
        serde_json::Value::Array(items) => {
            let mut converted: Vec<JsValue> = Vec::new();
            for item in items {
                converted.push(convert_serde_json(item));
            }
            return JsValue::array(converted);
        }
        serde_json::Value::Object(map) => {
            let mut object = JsObject::new();
            for (key, item) in map {
                object.set(key.clone(), convert_serde_json(item));
            }
            return JsValue::object(object);
        }
    }
}

/// What:
///  `js_values_equal` compares two ordered JSON values with JavaScript deep-equality behavior.
/// Why:
///  Fixtures compare returned values semantically while files compare byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // assert.deepEqual(actual, expected)
/// ```
pub fn js_values_equal(
    left: &JsValue,
    right: &JsValue,
) -> bool {
    match (left, right) {
        (JsValue::Null, JsValue::Null) => {
            return true;
        }
        (JsValue::Bool(left_flag), JsValue::Bool(right_flag)) => {
            return left_flag == right_flag;
        }
        (JsValue::Number(left_number), JsValue::Number(right_number)) => {
            return left_number.as_f64() == right_number.as_f64();
        }
        (JsValue::String(left_text), JsValue::String(right_text)) => {
            return left_text == right_text;
        }
        (JsValue::Array(left_items), JsValue::Array(right_items)) => {
            if left_items.len() != right_items.len() {
                return false;
            }
            let mut index: usize = 0;
            while index < left_items.len() {
                if !js_values_equal(&left_items[index], &right_items[index]) {
                    return false;
                }
                index += 1;
            }
            return true;
        }
        (JsValue::Object(left_object), JsValue::Object(right_object)) => {
            let left_entries = left_object.entries();
            let right_entries = right_object.entries();
            if left_entries.len() != right_entries.len() {
                return false;
            }
            for (key, value) in left_entries {
                match right_object.get(key) {
                    Some(right_value) => {
                        if !js_values_equal(value, right_value) {
                            return false;
                        }
                    }
                    None => {
                        return false;
                    }
                }
            }
            return true;
        }
        _other => {
            return false;
        }
    }
}

/// What:
///  `root_text(root: &Path) -> String` borrows a disposable path as the root token text.
/// Why:
///  Fixture inputs use `<root>` and actual paths replace it for comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const rootText = root;
/// ```
pub fn root_text(root: &Path) -> String {
    return root.to_string_lossy().into_owned();
}

/// What:
///  `substitute_value(value: &JsValue, root: &str) -> JsValue` replaces the root token in every string leaf.
/// Why:
///  The captured input keeps `<root>` so it replays in any disposable directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replace '<root>' with root in strings
/// ```
pub fn substitute_value(
    value: &JsValue,
    root: &str,
) -> JsValue {
    match value {
        JsValue::String(text) => {
            return JsValue::String(text.replace("<root>", root));
        }
        JsValue::Array(items) => {
            let mut replaced: Vec<JsValue> = Vec::new();
            for item in items {
                replaced.push(substitute_value(item, root));
            }
            return JsValue::array(replaced);
        }
        JsValue::Object(object) => {
            let mut replaced = JsObject::new();
            for (key, item) in object.entries() {
                replaced.set(key.clone(), substitute_value(item, root));
            }
            return JsValue::object(replaced);
        }
        _other => {
            return value.clone();
        }
    }
}

/// What:
///  `normalize_root(value: &JsValue, root: &str) -> JsValue` replaces every root path with `<root>` in a result.
/// Why:
///  Returned paths such as attempt directories differ only by the disposable root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replace root with '<root>' in strings
/// ```
pub fn normalize_root(
    value: &JsValue,
    root: &str,
) -> JsValue {
    match value {
        JsValue::String(text) => {
            return JsValue::String(text.replace(root, "<root>"));
        }
        JsValue::Array(items) => {
            let mut normalized: Vec<JsValue> = Vec::new();
            for item in items {
                normalized.push(normalize_root(item, root));
            }
            return JsValue::array(normalized);
        }
        JsValue::Object(object) => {
            let mut normalized = JsObject::new();
            for (key, item) in object.entries() {
                normalized.set(key.clone(), normalize_root(item, root));
            }
            return JsValue::object(normalized);
        }
        _other => {
            return value.clone();
        }
    }
}
