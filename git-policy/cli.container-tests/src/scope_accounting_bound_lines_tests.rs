//! Sidecar tests for captured bound-line sentences.

use super::*;
use crate::scope_accounting_cgroup_reader::ScopeAccountingSample;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{
    Path,
    PathBuf,
};

/// Read the captured bound-line fixture.
fn fixture_json() -> Value {
    let fixture_path: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/scope-accounting/bound-lines.json");
    let bytes: Vec<u8> = std::fs::read(&fixture_path).expect("bound-lines fixture is readable");
    return serde_json::from_slice(&bytes).expect("bound-lines fixture is valid JSON");
}

/// Read one optional whole-number field from a captured sample record.
fn optional_u64(
    value: &Value,
    field_name: &str,
) -> Option<u64> {
    return value.get(field_name).and_then(Value::as_u64);
}

/// Read one captured counter map from a sample record.
fn counters_from_record(
    value: &Value,
    field_name: &str,
) -> BTreeMap<String, u64> {
    let mut counters: BTreeMap<String, u64> = BTreeMap::new();
    let object = match value.get(field_name).and_then(Value::as_object) {
        Some(found) => found,
        None => return counters,
    };
    for (name, counter_value) in object {
        if let Some(number) = counter_value.as_u64() {
            counters.insert(name.clone(), number);
        }
    }
    return counters;
}

/// Convert one captured sample record into the sample type.
fn sample_from_record(value: &Value) -> ScopeAccountingSample {
    return ScopeAccountingSample {
        cgroup_path: PathBuf::from("<cgroup-path>"),
        read_at: String::from("<read-at>"),
        pids_current: optional_u64(value, "pidsCurrent"),
        pids_peak: optional_u64(value, "pidsPeak"),
        pids_max: optional_u64(value, "pidsMax"),
        pids_events: counters_from_record(value, "pidsEvents"),
        memory_current_bytes: optional_u64(value, "memoryCurrentBytes"),
        memory_peak_bytes: optional_u64(value, "memoryPeakBytes"),
        memory_max_bytes: optional_u64(value, "memoryMaxBytes"),
        memory_events: counters_from_record(value, "memoryEvents"),
        cpu_quota_microseconds: optional_u64(value, "cpuQuotaMicroseconds"),
        cpu_period_microseconds: optional_u64(value, "cpuPeriodMicroseconds"),
        cpu_stat: counters_from_record(value, "cpuStat"),
    };
}

/// Convert a captured outcome object into the typed optional-bound result.
fn outcome_line(value: &Value) -> BoundLine {
    let kind: &str = value["kind"].as_str().expect("outcome kind is a string");
    if kind == "no-bound" {
        return BoundLine::NoBound;
    }
    let line: &str = value["line"].as_str().expect("line outcome holds text");
    return BoundLine::Line(line.to_string());
}

#[test]
fn counted_text_matches_the_captured_cases() {
    let fixture: Value = fixture_json();
    let cases: &Vec<Value> = fixture["cases"]["countedText"]
        .as_array()
        .expect("countedText cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let input: &Value = &test_case["input"];
        let count: i64 = input["count"].as_i64().expect("count is an integer");
        let singular: &str = input["singular"]
            .as_str()
            .expect("singular words are a string");
        let plural: &str = input["plural"].as_str().expect("plural words are a string");
        let expected: &str = test_case["output"].as_str().expect("output is a string");
        assert_eq!(counted_text(count, singular, plural), expected, "{name}");
    }
}

#[test]
fn refused_fork_line_matches_every_captured_case() {
    let fixture: Value = fixture_json();
    let cases: &Vec<Value> = fixture["cases"]["refusedForkLine"]
        .as_array()
        .expect("refusedForkLine cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let input: &Value = &test_case["input"];
        let task: &str = input["task"].as_str().expect("task is a string");
        let sample: ScopeAccountingSample = sample_from_record(&input["sample"]);
        assert_eq!(
            refused_fork_line(task, &sample),
            outcome_line(&test_case["outcome"]),
            "{name}"
        );
    }
}

#[test]
fn memory_kill_line_matches_every_captured_case() {
    let fixture: Value = fixture_json();
    let cases: &Vec<Value> = fixture["cases"]["memoryKillLine"]
        .as_array()
        .expect("memoryKillLine cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let input: &Value = &test_case["input"];
        let task: &str = input["task"].as_str().expect("task is a string");
        let sample: ScopeAccountingSample = sample_from_record(&input["sample"]);
        assert_eq!(
            memory_kill_line(task, &sample),
            outcome_line(&test_case["outcome"]),
            "{name}"
        );
    }
}

#[test]
fn throttled_line_matches_every_captured_case() {
    let fixture: Value = fixture_json();
    let cases: &Vec<Value> = fixture["cases"]["throttledLine"]
        .as_array()
        .expect("throttledLine cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let input: &Value = &test_case["input"];
        let task: &str = input["task"].as_str().expect("task is a string");
        let sample: ScopeAccountingSample = sample_from_record(&input["sample"]);
        let passed: bool = input["passed"].as_bool().expect("passed is a boolean");
        assert_eq!(
            throttled_line(task, &sample, passed),
            outcome_line(&test_case["outcome"]),
            "{name}"
        );
    }
}

#[test]
fn bound_lines_of_matches_every_captured_case() {
    let fixture: Value = fixture_json();
    let cases: &Vec<Value> = fixture["cases"]["boundLinesOf"]
        .as_array()
        .expect("boundLinesOf cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let input: &Value = &test_case["input"];
        let task: &str = input["task"].as_str().expect("task is a string");
        let accounting: ScopeAccountingRead = match input["accounting"].as_str() {
            Some("not-read") => ScopeAccountingRead::NotRead,
            _ => ScopeAccountingRead::Sample(Box::new(sample_from_record(&input["accounting"]))),
        };
        let passed: bool = input["passed"].as_bool().expect("passed is a boolean");
        let expected_values: &Vec<Value> = test_case["output"]
            .as_array()
            .expect("boundLinesOf output is a list");
        let mut expected: Vec<String> = Vec::new();
        for value in expected_values {
            expected.push(value.as_str().expect("line is a string").to_string());
        }
        assert_eq!(
            bound_lines_of(task, &accounting, passed),
            expected,
            "{name}"
        );
    }
}
