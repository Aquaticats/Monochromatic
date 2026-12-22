//! Shared fixture replay helpers for the split placement destination corpus.

mod split_placement_destinations_fixture_values;
mod split_placement_destinations_outcomes;

use self::split_placement_destinations_fixture_values::fixture_cases_path;
use self::split_placement_destinations_outcomes::outcome_of;
use serde_json::Value;
use std::fs;

/// Replay one captured case from the committed corpus.
pub fn run_case(case_name: &str) {
    let text: String = fs::read_to_string(fixture_cases_path())
        .expect("split placement destinations cases file is readable");
    let document: Value =
        serde_json::from_str(&text).expect("cases file is valid JSON");
    let case_list = document
        .get("cases")
        .and_then(Value::as_array)
        .expect("cases file holds a cases array");
    let case = case_list
        .iter()
        .find(|entry| {
            return entry.get("name").and_then(Value::as_str) == Some(case_name);
        })
        .expect("named fixture case is present");
    let actual: Value = outcome_of(case);
    let expected: &Value = case.get("expected").expect("case expected is present");
    assert_eq!(
        &actual,
        expected,
        "case {case_name} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&actual).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
}
