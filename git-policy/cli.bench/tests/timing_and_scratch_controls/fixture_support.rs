//! What:
//!  Shared reading of the complete measurement control fixture JSON documents.
//! Why:
//!  The baseline replay,
//!  derived judge cases and judge-to-line chain select cases and typed expectations
//!  through one reader so a missing or renamed case fails every caller.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function loadFixture(text: string): Fixture { return JSON.parse(text); }
//! ```

/// The JSON value tree and deserialization traits typed cases need.
use serde::{
    Deserialize,
    de::DeserializeOwned,
};
/// The parsed JSON document type.
use serde_json::Value;

/// The byte-identical copy of the checked-in native latency baseline.
pub const BASELINE_FIXTURE: &str =
    include_str!("../../fixtures/complete-measurement-controls/native-latency-2026-10-20.json");

/// One scenario of the recorded baseline,
/// as `perf/native-latency-*.json` stores it.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordedScenario {
    /// Scenario name the report describes.
    pub scenario: String,
    /// Direct elapsed milliseconds in recorded order.
    pub raw_direct: Vec<f64>,
    /// Wrapped elapsed milliseconds in recorded order.
    pub raw_wrapped: Vec<f64>,
}

/// The recorded baseline document with its report list.
#[derive(Debug, Deserialize)]
pub struct RecordedBaseline {
    /// Every scenario the baseline run recorded.
    pub report: Vec<RecordedScenario>,
}

/// Read the recorded baseline copy into its typed scenario list.
pub fn load_baseline() -> RecordedBaseline {
    return serde_json::from_str::<RecordedBaseline>(BASELINE_FIXTURE)
        .expect("the recorded baseline fixture parses");
}

/// Read the fixture text into one JSON value.
pub fn load_fixture(source: &str) -> Value {
    return serde_json::from_str(source).expect("the committed fixture is valid JSON");
}

/// What:
///  Return the fixture's `cases` array.
/// Why:
///  Every captured fixture stores one case per captured input and expected result.
pub fn cases(fixture: &Value) -> &[Value] {
    let Some(array) = fixture.get("cases").and_then(Value::as_array) else {
        panic!("fixture holds a cases array");
    };
    return array.as_slice();
}

/// What:
///  Return one case's operation name.
/// Why:
///  Tests select only the captured cases belonging to the operation they exercise.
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
///  Return one case selected by its stable identifier.
/// Why:
///  A missing case must fail instead of silently skipping a proof.
pub fn case_by_id<'a>(
    fixture: &'a Value,
    wanted: &str,
) -> &'a Value {
    for case in cases(fixture) {
        if case_id(case) == wanted {
            return case;
        }
    }
    panic!("fixture holds case {wanted}");
}

/// What:
///  Deserialize one case's input into a typed Rust value.
/// Why:
///  Tests call the production functions with the same shape the corpus recorded.
pub fn input_as<T: DeserializeOwned>(case: &Value) -> T {
    let Some(value) = case.get("input") else {
        panic!("fixture case {} holds an input", case_id(case));
    };
    return serde_json::from_value(value.clone())
        .expect("fixture input matches the operation type");
}

/// What:
///  Deserialize one case's expected `value` into a typed Rust value.
/// Why:
///  A successful result is compared against the recorded output through its own type.
pub fn expected_value<T: DeserializeOwned>(case: &Value) -> T {
    let Some(expected) = case.get("expected").and_then(|value| {
        return value.get("value");
    }) else {
        panic!("fixture case {} expects a value", case_id(case));
    };
    return serde_json::from_value(expected.clone())
        .expect("fixture expected value matches the operation type");
}
