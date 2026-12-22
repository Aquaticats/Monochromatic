//! What:
//!  JSON value conversion,
//!  deep comparison,
//!  normalization and input field readers for the fixture driver.
//! Why:
//!  Handlers stay typed while committed fixtures store plain JSON values.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // JSON.parse(JSON.stringify(value)); assert.deepEqual(actual, expected);
//! ```

/// Import the case context that normalizes process and root tokens.
use super::fixture_context_and_tree::CaseContext;
/// Import the ordered JSON tree compared and returned by handlers.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};
/// Import serde JSON values for fixture input access.
use serde_json::Value;

/// What:
///  `convert_serde_json(value)` converts fixture JSON into the ordered production JSON tree.
/// Why:
///  Expected values compare against production `JsValue` results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(JSON.stringify(value));
/// ```
pub fn convert_serde_json(value: &Value) -> JsValue {
    return match value {
        Value::Null => JsValue::Null,
        Value::Bool(flag) => JsValue::Bool(*flag),
        Value::Number(number) => {
            if let Some(integer) = number.as_i64() {
                JsValue::number_from_integer(integer)
            } else if let Some(float) = number.as_f64() {
                JsValue::number_from_f64(float)
            } else {
                JsValue::Null
            }
        }
        Value::String(text) => JsValue::string(text.as_str()),
        Value::Array(items) => {
            let mut converted: Vec<JsValue> = Vec::new();
            for item in items {
                converted.push(convert_serde_json(item));
            }
            JsValue::array(converted)
        }
        Value::Object(entries) => {
            let mut object = JsObject::new();
            for (key, item) in entries {
                object.set(key.clone(), convert_serde_json(item));
            }
            JsValue::object(object)
        }
    };
}

/// What:
///  `js_values_equal(left, right)` compares JSON values deeply without object member order.
/// Why:
///  Fixture JSON maps may sort keys while production objects keep insertion order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(actual, expected);
/// ```
pub fn js_values_equal(
    left: &JsValue,
    right: &JsValue,
) -> bool {
    return match (left, right) {
        (JsValue::Null, JsValue::Null) => true,
        (JsValue::Bool(left_flag), JsValue::Bool(right_flag)) => left_flag == right_flag,
        (JsValue::String(left_text), JsValue::String(right_text)) => left_text == right_text,
        (JsValue::Number(left_number), JsValue::Number(right_number)) => {
            left_number.as_f64() == right_number.as_f64()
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
            true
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
                    None => return false,
                }
            }
            true
        }
        _other => false,
    };
}

/// What:
///  `normalize_js_value(context, value)` replaces root and process identity tokens in JSON strings and numbers.
/// Why:
///  Actual returned values compare with the committed expected tokens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalize(value);
/// ```
pub fn normalize_js_value(
    context: &CaseContext,
    value: &JsValue,
) -> JsValue {
    return match value {
        JsValue::String(text) => JsValue::string(context.normalize_text(text.as_str()).as_str()),
        JsValue::Number(number) => {
            let numeric: f64 = number.as_f64();
            if numeric == context.self_pid as f64 {
                JsValue::string("<self-pid>")
            } else if numeric == context.unused_pid as f64 {
                JsValue::string("<unused-pid>")
            } else {
                JsValue::Number(number.clone())
            }
        }
        JsValue::Array(items) => {
            let mut normalized: Vec<JsValue> = Vec::new();
            for item in items {
                normalized.push(normalize_js_value(context, item));
            }
            JsValue::array(normalized)
        }
        JsValue::Object(object) => {
            let mut normalized = JsObject::new();
            for (key, item) in object.entries() {
                normalized.set(
                    context.normalize_text(key.as_str()),
                    normalize_js_value(context, item),
                );
            }
            JsValue::object(normalized)
        }
        JsValue::Null => JsValue::Null,
        JsValue::Bool(flag) => JsValue::Bool(*flag),
    };
}

/// What:
///  `input_string(input, key)` reads one already-expanded string input field.
/// Why:
///  Most operations take a directory,
///  path,
///  text or filterset by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// input[key];
/// ```
pub fn input_string(
    input: &Value,
    key: &str,
) -> String {
    let text: &str = input
        .get(key)
        .and_then(Value::as_str)
        .expect("input string field exists");
    return text.to_owned();
}

/// What:
///  `optional_string(input, key)` reads a string field that may be absent.
/// Why:
///  Optional hook names and condition fields are omitted in some cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// input[key] ?? undefined;
/// ```
pub fn optional_string(
    input: &Value,
    key: &str,
) -> Option<String> {
    return input.get(key).and_then(Value::as_str).map(str::to_owned);
}

/// What:
///  `input_string_array(input, key)` reads one string list input field.
/// Why:
///  Commands,
///  tails and condition lists are string arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// input[key];
/// ```
pub fn input_string_array(
    input: &Value,
    key: &str,
) -> Vec<String> {
    let values = input
        .get(key)
        .and_then(Value::as_array)
        .expect("input array field exists");
    let mut strings: Vec<String> = Vec::new();
    for value in values {
        strings.push(
            value
                .as_str()
                .expect("input array item is a string")
                .to_owned(),
        );
    }
    return strings;
}

/// What:
///  `optional_string_array(input, key)` reads a string list that may be absent.
/// Why:
///  Campaign key condition lists are optional.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// input[key] ?? [];
/// ```
pub fn optional_string_array(
    input: &Value,
    key: &str,
) -> Vec<String> {
    return match input.get(key) {
        Some(_found) => input_string_array(input, key),
        None => Vec::new(),
    };
}

/// What:
///  `input_u64(input, key)` reads one unsigned integer input field.
/// Why:
///  Timeouts,
///  counts,
///  attempt numbers and deadline overrides are whole numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// input[key];
/// ```
pub fn input_u64(
    input: &Value,
    key: &str,
) -> u64 {
    return input
        .get(key)
        .and_then(Value::as_u64)
        .expect("input number field exists");
}

/// What:
///  `optional_u64(input, key)` reads an unsigned integer that may be absent.
/// Why:
///  Optional attempt and skipped counts are omitted when not given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// input[key] ?? undefined;
/// ```
pub fn optional_u64(
    input: &Value,
    key: &str,
) -> Option<u64> {
    return input.get(key).and_then(Value::as_u64);
}

/// What:
///  `input_i64(input, key)` reads one signed integer input field.
/// Why:
///  Exit statuses and probe results may be signed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// input[key];
/// ```
pub fn input_i64(
    input: &Value,
    key: &str,
) -> i64 {
    return input
        .get(key)
        .and_then(Value::as_i64)
        .expect("input integer field exists");
}

/// What:
///  `input_bool(input, key)` reads one boolean input field.
/// Why:
///  `reportCopied` and `useProjectConfig` are booleans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// input[key];
/// ```
pub fn input_bool(
    input: &Value,
    key: &str,
) -> bool {
    return input
        .get(key)
        .and_then(Value::as_bool)
        .expect("input boolean field exists");
}

/// What:
///  `input_has(input, key)` reports whether an optional field is present and not null.
/// Why:
///  `exitRecord` distinguishes an absent field from an explicit null one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// key in input && input[key] !== undefined;
/// ```
pub fn input_has(
    input: &Value,
    key: &str,
) -> bool {
    return input.get(key).is_some();
}
