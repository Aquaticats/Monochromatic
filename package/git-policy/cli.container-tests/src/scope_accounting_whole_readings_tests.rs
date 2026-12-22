//! Sidecar tests for the whole-reading rule captured from TypeScript.

use super::*;
use crate::scope_accounting_file_error_codes::{
    error_code_name,
    is_a_directory,
    is_not_a_directory,
    is_removed,
};
use serde_json::Value;
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::io;
use std::path::{
    Path,
    PathBuf,
};

/// Read the captured whole-readings fixture as JSON.
fn fixture_json() -> Value {
    let fixture_path: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/scope-accounting/whole-readings.json");
    let bytes: Vec<u8> = std::fs::read(&fixture_path).expect("whole-readings fixture is readable");
    return serde_json::from_slice(&bytes).expect("whole-readings fixture is valid JSON");
}

/// Convert one explicit record into the named figures and counters this rule compares,
/// or no reading for the captured sentinel string.
fn reading_from_record(value: &Value) -> Option<CgroupReading> {
    if value.as_str() == Some("symbol") {
        return None;
    }
    let object = value.as_object().expect("reading record is an object");
    let mut figures: BTreeMap<String, u64> = BTreeMap::new();
    let mut counters: BTreeMap<String, BTreeMap<String, u64>> = BTreeMap::new();
    for (field_name, field_value) in object {
        if let Some(number) = field_value.as_u64() {
            figures.insert(field_name.clone(), number);
            continue;
        }
        if let Some(counter_object) = field_value.as_object() {
            let mut counters_of_file: BTreeMap<String, u64> = BTreeMap::new();
            for (counter_name, counter_value) in counter_object {
                let parsed: u64 = counter_value.as_u64().expect("counter value is a number");
                counters_of_file.insert(counter_name.clone(), parsed);
            }
            counters.insert(field_name.clone(), counters_of_file);
        }
    }
    return Some(CgroupReading {
        figures,
        counters,
    });
}

#[test]
fn parts_of_names_each_figure_and_counter_the_captured_records_hold() {
    let fixture: Value = fixture_json();
    let cases: &Vec<Value> = fixture["cases"]["partsOf"]
        .as_array()
        .expect("partsOf cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let reading: CgroupReading =
            reading_from_record(&test_case["input"]).expect("partsOf input is a record");
        let actual: Vec<String> = parts_of(&reading).into_iter().collect();
        let expected_values: &Vec<Value> = test_case["output"]
            .as_array()
            .expect("partsOf output is a list");
        let mut expected: Vec<String> = Vec::new();
        for value in expected_values {
            expected.push(value.as_str().expect("part is a string").to_string());
        }
        assert_eq!(actual, expected, "{name}");
    }
}

#[test]
fn answers_every_part_of_matches_the_captured_records() {
    let fixture: Value = fixture_json();
    let cases: &Vec<Value> = fixture["cases"]["answersEveryPartOf"]
        .as_array()
        .expect("answersEveryPartOf cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let read: Option<CgroupReading> = reading_from_record(&test_case["input"]["read"]);
        let kept: Option<CgroupReading> = reading_from_record(&test_case["input"]["kept"]);
        let expected: bool = test_case["output"].as_bool().expect("answer is a boolean");
        assert_eq!(
            answers_every_part_of(read.as_ref(), kept.as_ref()),
            expected,
            "{name}"
        );
    }
}

#[test]
fn is_removed_takes_the_kernel_removing_a_file_and_no_other_answer() {
    let fixture: Value = fixture_json();
    let cases: &Vec<Value> = fixture["cases"]["isRemoved"]
        .as_array()
        .expect("isRemoved cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let input: &Value = &test_case["input"];
        let non_error_object: bool = input["error"].as_bool() == Some(false);
        let error: io::Error = if non_error_object {
            io::Error::other("ENODEV")
        } else {
            match input["code"].as_str() {
                Some("ENODEV") => io::Error::from_raw_os_error(19),
                Some("ENOENT") => io::Error::from_raw_os_error(2),
                Some(_) => io::Error::other("unexpected code"),
                None => io::Error::other("ENODEV"),
            }
        };
        let expected: bool = test_case["output"].as_bool().expect("answer is a boolean");
        assert_eq!(is_removed(&error), expected, "{name}");
    }
}

#[test]
fn file_error_codes_name_their_operating_system_answers() {
    let missing: io::Error = io::Error::from_raw_os_error(2);
    assert_eq!(error_code_name(&missing), Some("ENOENT"));
    let not_a_directory: io::Error = io::Error::from_raw_os_error(20);
    assert!(is_not_a_directory(&not_a_directory));
    assert_eq!(error_code_name(&not_a_directory), Some("ENOTDIR"));
    let a_directory: io::Error = io::Error::from_raw_os_error(21);
    assert!(is_a_directory(&a_directory));
    assert_eq!(error_code_name(&a_directory), Some("EISDIR"));
    let removed: io::Error = io::Error::from_raw_os_error(19);
    assert_eq!(error_code_name(&removed), Some("ENODEV"));
    let other: io::Error = io::Error::other("words ENODEV");
    assert_eq!(error_code_name(&other), None);
    assert!(!is_not_a_directory(&other));
    assert!(!is_a_directory(&other));
}

#[test]
fn parts_of_a_reading_with_no_figures_is_empty() {
    let reading: CgroupReading = CgroupReading {
        figures: BTreeMap::new(),
        counters: BTreeMap::from([(String::from("events"), BTreeMap::new())]),
    };
    let parts: BTreeSet<String> = parts_of(&reading);
    assert!(parts.is_empty());
}
