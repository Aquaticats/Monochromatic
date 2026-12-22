//! What:
//!  Shared reading of the committed latency fixture JSON documents.
//! Why:
//!  Every fixture has the same source,
//!  cases and expected shape,
//!  including error names and messages that tests compare through one path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function loadFixture(text: string): Fixture { return JSON.parse(text); }
//! ```

/// The JSON value tree and the deserialization trait typed cases need.
use serde::de::DeserializeOwned;
/// The parsed JSON document type.
use serde_json::Value;

/// Read the fixture text into one JSON value.
pub fn load_fixture(source: &str) -> Value {
    return serde_json::from_str(source).expect("the committed fixture is valid JSON");
}

/// What:
///  Return the fixture's `cases` array.
/// Why:
///  Every fixture stores one case per captured input and expected result.
pub fn cases(fixture: &Value) -> &[Value] {
    let Some(array) = fixture.get("cases").and_then(Value::as_array) else {
        panic!("fixture holds a cases array");
    };
    return array.as_slice();
}

/// What:
///  Return one case's operation name.
/// Why:
///  Tests select only the captured cases belonging to the function they exercise.
pub fn operation(case: &Value) -> &str {
    let Some(text) = case.get("operation").and_then(Value::as_str) else {
        panic!("fixture case holds an operation string");
    };
    return text;
}

/// What:
///  Return one case's stable identifier.
/// Why:
///  Assertion messages name the case that failed.
pub fn case_id(case: &Value) -> &str {
    let Some(text) = case.get("id").and_then(Value::as_str) else {
        panic!("fixture case holds an id string");
    };
    return text;
}

/// What:
///  Select all cases with one operation name,
///  failing when none match.
/// Why:
///  A filter that matches nothing would make a replay test pass without proving anything.
pub fn cases_with_operation<'a>(
    fixture: &'a Value,
    wanted: &str,
) -> Vec<&'a Value> {
    let mut selected: Vec<&'a Value> = Vec::<&'a Value>::new();
    for case in cases(fixture) {
        if operation(case) == wanted {
            selected.push(case);
        }
    }
    assert!(
        !selected.is_empty(),
        "fixture must hold at least one {wanted} case"
    );
    return selected;
}

/// What:
///  Borrow one case's `input` member.
/// Why:
///  Operation inputs vary by function and are deserialized into the type that function takes.
pub fn input(case: &Value) -> &Value {
    let Some(value) = case.get("input") else {
        panic!("fixture case {} holds an input", case_id(case));
    };
    return value;
}

/// What:
///  Deserialize one case's input into a typed Rust value.
/// Why:
///  Tests call the production functions with the same shape the corpus recorded.
pub fn input_as<T: DeserializeOwned>(case: &Value) -> T {
    return serde_json::from_value(input(case).clone())
        .expect("fixture input matches the operation type");
}

/// What:
///  Deserialize one case's expected `value` into a typed Rust value.
/// Why:
///  A successful result is compared against the recorded output through its own type.
pub fn expected_value<T: DeserializeOwned>(case: &Value) -> T {
    let Some(expected_object) = case.get("expected") else {
        panic!("fixture case {} holds an expected object", case_id(case));
    };
    let Some(expected) = expected_object.get("value") else {
        panic!("fixture case {} expects a value", case_id(case));
    };
    return serde_json::from_value(expected.clone())
        .expect("fixture expected value matches the operation type");
}

/// What:
///  Read one case's expected error name and message.
/// Why:
///  Rejected inputs must match the TypeScript error class and exact message.
pub fn expected_error<'a>(case: &'a Value) -> (&'a str, &'a str) {
    let Some(expected_object) = case.get("expected") else {
        panic!("fixture case {} holds an expected object", case_id(case));
    };
    let Some(error_object) = expected_object.get("error") else {
        panic!("fixture case {} expects an error", case_id(case));
    };
    let Some(name) = error_object.get("name").and_then(Value::as_str) else {
        panic!("fixture case {} names its expected error", case_id(case));
    };
    let Some(message) = error_object.get("message").and_then(Value::as_str) else {
        panic!(
            "fixture case {} records its expected error message",
            case_id(case)
        );
    };
    return (name, message);
}
