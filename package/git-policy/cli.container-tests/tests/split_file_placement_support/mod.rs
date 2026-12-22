//! Shared fixture replay helpers for the split file placement corpus.

mod split_file_placement_fixture_facts;
mod split_file_placement_fixture_json;
mod split_file_placement_fixture_mover;
mod split_file_placement_fixture_values;
mod split_file_placement_outcomes;

use self::split_file_placement_fixture_json::fixture_cases_path;
use self::split_file_placement_outcomes::outcome_of;
use serde_json::{
    Map,
    Value,
};
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// Build a JSON object from key and value pairs without an unwrapping macro.
pub fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        let _ = map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

/// The directory holding the committed split file placement fixtures.
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/split-file-placement");
}

/// Replay one captured case from the committed corpus.
pub fn run_case(case_name: &str) {
    let text: String = fs::read_to_string(fixture_cases_path())
        .expect("split file placement cases file is readable");
    let document: Value =
        serde_json::from_str(text.as_str()).expect("cases file is valid JSON");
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

/// Check that the fixture index names every captured case and its byte count.
pub fn check_fixture_index() {
    let cases_text: String = fs::read_to_string(fixture_cases_path())
        .expect("split file placement cases file is readable");
    let cases: Value =
        serde_json::from_str(cases_text.as_str()).expect("cases file is valid JSON");
    let case_list = cases
        .get("cases")
        .and_then(Value::as_array)
        .expect("cases file holds a cases array");
    let names: Vec<&str> = case_list
        .iter()
        .map(|entry| {
            return entry
                .get("name")
                .and_then(Value::as_str)
                .expect("case name is a string");
        })
        .collect();
    let index_text: String = fs::read_to_string(fixture_root().join("index.json"))
        .expect("split file placement index is readable");
    let index: Value =
        serde_json::from_str(index_text.as_str()).expect("index is valid JSON");
    assert_eq!(
        index.get("caseCount").and_then(Value::as_u64),
        Some(case_list.len() as u64),
        "index case count matches the cases file"
    );
    let indexed_names: Vec<&str> = index
        .get("caseNames")
        .and_then(Value::as_array)
        .expect("index holds case names")
        .iter()
        .map(|entry| {
            return entry.as_str().expect("indexed case name is a string");
        })
        .collect();
    assert_eq!(indexed_names, names, "index names match the cases file");
    assert_eq!(
        index.get("captureRevision").and_then(Value::as_str),
        cases.get("captureRevision").and_then(Value::as_str),
        "index and cases record the same capture revision"
    );
    let fixture_bytes: u64 = index
        .get("fixtures")
        .and_then(Value::as_array)
        .and_then(|entries| return entries.first())
        .and_then(|entry| return entry.get("bytes"))
        .and_then(Value::as_u64)
        .expect("index records the cases byte count");
    assert_eq!(
        fixture_bytes,
        cases_text.len() as u64,
        "index records the cases byte count"
    );
}
