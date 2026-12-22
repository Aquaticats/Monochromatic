//! What:
//!  Shared fixture readers and assertions for the rented gate reference cases.
//! Why:
//!  Every group compares typed Rust records against the same captured JSON shapes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import type { Value } from 'serde_json'; helpers expectString, expectNumber, expectStrings;
//! ```

/// What:
///  `Value` is the parsed JSON of one fixture case or field.
/// Why:
///  The captured corpus stores inputs and expected outcomes as JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(text);
/// ```
use serde_json::Value;

/// What:
///  `input_text` borrows a named string field of a case input object.
/// Why:
///  Most operations read one or two inert string inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inputText(input, key) { return input[key]; }
/// ```
pub fn input_text<'value>(
    input: &'value Value,
    key: &str,
) -> &'value str {
    return input
        .get(key)
        .and_then(Value::as_str)
        .expect("input text field");
}

/// What:
///  `input_number` reads a named numeric field of a case input object.
/// Why:
///  The rounding case passes one JavaScript number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inputNumber(input, key) { return input[key]; }
/// ```
pub fn input_number(
    input: &Value,
    key: &str,
) -> f64 {
    return input
        .get(key)
        .and_then(Value::as_f64)
        .expect("input number field");
}

/// What:
///  `input_string_list` reads a named string-array field of a case input object.
/// Why:
///  Option command lines and raw summary lines arrive as string lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inputStrings(input, key) { return input[key] as string[]; }
/// ```
pub fn input_string_list(
    input: &Value,
    key: &str,
) -> Vec<String> {
    return value_strings(input.get(key).expect("input list field"));
}

/// What:
///  `value_strings` converts a JSON array of strings into owned Rust strings.
/// Why:
///  Options and expected line lists need owned argument lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.map((item) => item as string);
/// ```
pub fn value_strings(value: &Value) -> Vec<String> {
    let items = value.as_array().expect("a JSON string list");
    let mut output: Vec<String> = Vec::new();
    for item in items {
        output.push(
            item.as_str()
                .expect("a JSON string item")
                .to_string(),
        );
    }
    return output;
}

/// What:
///  `expected_text` reads the expected result as string text.
/// Why:
///  String-returning operations record their result under `expected.value`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(result).toBe(expected.value);
/// ```
pub fn expected_text<'value>(
    expected: &'value Value,
    id: &str,
) -> &'value str {
    return expected
        .get("value")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("{id}: expected a string value"));
}

/// What:
///  `assert_text` compares a Rust string result with the fixture's string value.
/// Why:
///  Every line and verdict sentence must be byte-equal to the TypeScript output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(actual).toBe(expected.value);
/// ```
pub fn assert_text(
    actual: &str,
    expected: &Value,
    id: &str,
) {
    assert_eq!(
        actual,
        expected_text(expected, id),
        "case {id}"
    );
}

/// What:
///  `assert_strings` compares a Rust string list with a fixture's string list.
/// Why:
///  Lines and word lists compare in order and text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(actual).toEqual(expected.value);
/// ```
pub fn assert_strings(
    actual: &[String],
    expected: &Value,
    id: &str,
) {
    assert_eq!(
        actual,
        expected
            .get("value")
            .map(value_strings)
            .unwrap_or_else(|| panic!("{id}: expected a string list")),
        "case {id}"
    );
}

/// What:
///  `assert_strings_direct` compares a Rust string list with a fixture field that is itself the array.
/// Why:
///  the PID-namespace summary case stores its lines directly beside its boolean answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(actual).toEqual(expected);
/// ```
pub fn assert_strings_direct(
    actual: &[String],
    expected: &Value,
    id: &str,
) {
    assert_eq!(actual, value_strings(expected), "case {id}");
}

/// What:
///  `assert_number` compares a Rust number with a fixture number as binary64.
/// Why:
///  JavaScript numbers are binary64 and serde JSON distinguishes integer and float spellings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(actual).toBe(expected);
/// ```
pub fn assert_number(
    actual: f64,
    expected: &Value,
    id: &str,
) {
    let wanted: f64 = expected
        .as_f64()
        .unwrap_or_else(|| panic!("{id}: expected a number, got {expected}"));
    assert_eq!(actual, wanted, "case {id}");
}

/// What:
///  `assert_optional_number` compares an optional Rust clock with an optional fixture field.
/// Why:
///  Absent stages and clocks must stay absent rather than become zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(actual).toEqual(expected[key]);
/// ```
pub fn assert_optional_number(
    actual: Option<f64>,
    expected: &Value,
    key: &str,
    id: &str,
) {
    match (actual, expected.get(key)) {
        (Some(actual_number), Some(expected_value)) => {
            assert_number(actual_number, expected_value, id);
        }
        (None, None) => {}
        (found, wanted) => {
            panic!("case {id}: field {key} was {found:?}, expected {wanted:?}");
        }
    }
}
