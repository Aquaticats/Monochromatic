//! What:
//!  Outcome comparison and JSON value helpers for fixture replay.
//! Why:
//!  Every replay test compares normalized values and exact rejection sentences through one path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of fixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

/// Import the prepared case and token expansion helpers.
use crate::support::{
    PreparedCase,
    expand_value_tokens,
    load_fixture,
};
/// Import the shared failure type.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_errors::ClaimIdentityError;
/// Import JSON values for fixture comparison.
use serde_json::Value;
/// Import ordered maps for canonical object keys.
use std::collections::BTreeMap;

/// What:
///  Normalizes JSON numbers so whole floats compare with integers.
/// Why:
///  JavaScript writes whole numbers without a fraction while Rust floating values may serialize with one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(value);
/// ```
pub fn canonical(value: &Value) -> Value {
    match value {
        Value::Number(number) => {
            if let Some(whole) = number.as_i64() {
                return Value::Number(serde_json::Number::from(whole));
            }
            if let Some(whole) = number.as_u64() {
                return Value::Number(serde_json::Number::from(whole));
            }
            let float: f64 = number.as_f64().expect("JSON number is finite");
            if float.fract() == 0.0 && float >= i64::MIN as f64 && float <= i64::MAX as f64 {
                return Value::Number(serde_json::Number::from(float as i64));
            }
            let normalized: serde_json::Number =
                serde_json::Number::from_f64(float).expect("JSON float is finite");
            return Value::Number(normalized);
        }
        Value::Array(items) => {
            return Value::Array(items.iter().map(|item| return canonical(item)).collect());
        }
        Value::Object(entries) => {
            let mut sorted: BTreeMap<String, Value> = BTreeMap::<String, Value>::new();
            for (key, item) in entries {
                sorted.insert(key.clone(), canonical(item));
            }
            let mut object: serde_json::Map<String, Value> = serde_json::Map::new();
            for (key, item) in sorted {
                object.insert(key, item);
            }
            return Value::Object(object);
        }
        _ => return value.clone(),
    }
}

/// What:
///  Renders a list of entries as a JSON object.
/// Why:
///  Replay builds actual values without the `json!` macro.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(entries);
/// ```
pub fn json_object(entries: Vec<(&str, Value)>) -> Value {
    let mut object: serde_json::Map<String, Value> = serde_json::Map::new();
    for (key, value) in entries {
        object.insert(key.to_string(), value);
    }
    return Value::Object(object);
}

/// Renders a text as a JSON string.
pub fn json_string(value: &str) -> Value {
    return Value::String(value.to_string());
}

/// Renders an unsigned count as a JSON number.
pub fn json_u64(value: u64) -> Value {
    return Value::Number(serde_json::Number::from(value));
}

/// Renders a finite floating number as a JSON number.
pub fn json_f64(value: f64) -> Value {
    return Value::Number(serde_json::Number::from_f64(value).expect("finite result"));
}

/// Renders one sentinel symbol marker.
pub fn symbol_value(name: &str) -> Value {
    return json_object(vec![("symbol", json_string(name))]);
}

/// What:
///  Compares one actual successful result with its expected JSON value.
/// Why:
///  Numbers compare by value and object keys by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(actual, expected);
/// ```
pub fn assert_json_equal(
    actual: &Value,
    expected: &Value,
    context: &str,
) {
    assert_eq!(
        canonical(actual),
        canonical(expected),
        "case failed: {context}"
    );
}

/// What:
///  Compares one actual result with a captured outcome.
/// Why:
///  Successful cases compare values and rejected cases compare name,
///  code and either the exact sentence or a non-empty system message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const actual = outcomeOf(() => run(input));
/// assert.deepEqual(actual, expected);
/// ```
pub fn assert_outcome(
    actual: Result<Value, ClaimIdentityError>,
    expected: &Value,
    context: &str,
) {
    let expected_ok: bool = expected
        .get("ok")
        .and_then(Value::as_bool)
        .expect("fixture outcome holds ok");
    match actual {
        Ok(value) => {
            assert!(expected_ok, "case {context} was expected to reject");
            let expected_value: &Value = expected
                .get("value")
                .expect("successful fixture outcome holds a value");
            assert_json_equal(&value, expected_value, context);
        }
        Err(error) => {
            assert!(
                expected_ok == false,
                "case {context} was expected to succeed"
            );
            let expected_error: &Value = expected
                .get("error")
                .expect("rejected fixture outcome holds an error");
            let expected_name: &str = expected_error
                .get("name")
                .and_then(Value::as_str)
                .expect("rejected fixture holds a name");
            assert_eq!(error.name(), expected_name, "case name failed: {context}");
            let actual_code: &str = error.code();
            if let Some(expected_code) = expected_error.get("code") {
                let code_text: &str = expected_code.as_str().expect("fixture error code is text");
                assert_eq!(actual_code, code_text, "case code failed: {context}");
            } else {
                assert_eq!(actual_code, "", "unexpected code: {context}");
            }
            let expected_message: &str = expected_error
                .get("message")
                .and_then(Value::as_str)
                .expect("rejected fixture holds a message");
            let actual_message: String = error.to_string();
            if expected_message == "<system error message>" {
                assert!(
                    !actual_message.is_empty(),
                    "empty system message: {context}"
                );
            } else {
                assert_eq!(
                    actual_message, expected_message,
                    "case message failed: {context}"
                );
            }
        }
    }
}

/// What:
///  Runs every case of one fixture file through one evaluator.
/// Why:
///  Each module's replay checks every captured normal and rejected case and counts them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of fixture.cases) run(testCase);
/// ```
pub fn replay_fixture(
    file_name: &str,
    evaluate: fn(&PreparedCase, &str, &Value) -> Result<Value, ClaimIdentityError>,
) {
    let fixture: Value = load_fixture(file_name);
    let cases: &Vec<Value> = fixture
        .get("cases")
        .and_then(Value::as_array)
        .expect("fixture holds a case list");
    let mut executed: usize = 0;
    for test_case in cases {
        let id: &str = test_case
            .get("id")
            .and_then(Value::as_str)
            .expect("case holds an id");
        let operation: &str = test_case
            .get("operation")
            .and_then(Value::as_str)
            .expect("case holds an operation");
        let input_value: &Value = test_case.get("input").expect("case holds input");
        let expected_value: &Value = test_case.get("expected").expect("case holds expected");
        let prepared: PreparedCase = PreparedCase::new(test_case);
        let input: Value = expand_value_tokens(input_value, prepared.root());
        let expected: Value = expand_value_tokens(expected_value, prepared.root());
        let actual: Result<Value, ClaimIdentityError> = evaluate(&prepared, operation, &input);
        assert_outcome(actual, &expected, &format!("{file_name}:{id}"));
        executed += 1;
    }
    assert!(executed > 0, "fixture {file_name} must execute cases");
}
