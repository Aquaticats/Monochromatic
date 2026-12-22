//! Sidecar tests for the captured lock package sorting,
//! malformed metadata and stale comparison cases.

use super::*;
use crate::sidecar_locks_types::{
    LockedPackage,
    StaleDependency,
};
use serde_json::Value;
use std::path::Path;
use std::path::PathBuf;

fn fixture_path(name: &str) -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/sidecar-lock-checks")
        .join(name);
}

fn read_fixture_json(name: &str) -> Value {
    let bytes: Vec<u8> = std::fs::read(fixture_path(name)).expect("fixture file is readable");
    return serde_json::from_slice(&bytes).expect("fixture file is valid JSON");
}

fn cases_with_operation<'fixture>(
    fixture: &'fixture Value,
    operation: &str,
) -> Vec<&'fixture Value> {
    let Some(cases) = fixture.get("cases").and_then(Value::as_array) else {
        panic!("fixture holds a cases array");
    };
    let mut selected: Vec<&Value> = Vec::new();
    for case in cases {
        if case.get("operation").and_then(Value::as_str) == Some(operation) {
            selected.push(case);
        }
    }
    assert!(
        !selected.is_empty(),
        "fixture holds at least one {operation} case"
    );
    return selected;
}

fn case_id(case: &Value) -> &str {
    let Some(id) = case.get("id").and_then(Value::as_str) else {
        panic!("fixture case holds an id");
    };
    return id;
}

fn expected_error(case: &Value) -> (&str, &str) {
    let Some(error) = case.get("expected").and_then(|expected| -> Option<&Value> {
        return expected.get("error");
    }) else {
        panic!("fixture case {} expects an error", case_id(case));
    };
    let name: &str = error
        .get("name")
        .and_then(Value::as_str)
        .expect("error name");
    let message: &str = error
        .get("message")
        .and_then(Value::as_str)
        .expect("error message");
    return (name, message);
}

fn assert_expected_value(
    case: &Value,
    actual: &Value,
) {
    let Some(expected) = case.get("expected").and_then(|value| -> Option<&Value> {
        return value.get("value");
    }) else {
        panic!("fixture case {} expects a value", case_id(case));
    };
    assert_eq!(actual, expected, "{}", case_id(case));
}

fn document_of(case: &Value) -> &Value {
    return case
        .get("input")
        .and_then(|input| -> Option<&Value> {
            return input.get("document");
        })
        .expect("lockedPackages case holds document");
}

#[test]
fn locked_packages_sorts_packages_by_name_and_version_and_counts_a_repeated_pair_once() {
    let fixture: Value = read_fixture_json("pure-cases.json");
    for case in cases_with_operation(&fixture, "lockedPackages") {
        if case_id(case) != "ts-sorts-and-deduplicates" {
            continue;
        }
        let actual: Vec<LockedPackage> =
            locked_packages(document_of(case)).expect("recorded document is readable");
        assert_expected_value(
            case,
            &serde_json::to_value(&actual).expect("packages serialize"),
        );
    }
}

#[test]
fn locked_packages_matches_ordering_and_malformed_metadata_cases() {
    let fixture: Value = read_fixture_json("pure-cases.json");
    let mut seen_order: bool = false;
    let mut seen_collision: bool = false;
    let mut seen_rejections: usize = 0;
    for case in cases_with_operation(&fixture, "lockedPackages") {
        match case_id(case) {
            "sorts-ascii-by-locale-compare" => {
                seen_order = true;
            }
            "deduplicates-map-key-collision" => {
                seen_collision = true;
            }
            _ => {}
        }
        match locked_packages(document_of(case)) {
            Ok(actual) => {
                assert_expected_value(
                    case,
                    &serde_json::to_value(&actual).expect("packages serialize"),
                );
            }
            Err(error) => {
                let (expected_name, expected_message) = expected_error(case);
                assert_eq!(error.name(), expected_name, "{}", case_id(case));
                assert_eq!(error.to_string(), expected_message, "{}", case_id(case));
                seen_rejections += 1;
            }
        }
    }
    assert!(seen_order, "captured locale ordering case ran");
    assert!(seen_collision, "captured map-key collision case ran");
    assert!(seen_rejections > 0, "captured malformed metadata cases ran");
}

#[test]
fn stale_dependencies_matches_captured_missing_older_and_second_version_cases() {
    let fixture: Value = read_fixture_json("pure-cases.json");
    let mut seen_cases: usize = 0;
    for case in cases_with_operation(&fixture, "staleDependencies") {
        seen_cases += 1;
        let input = case.get("input").expect("stale input");
        let subject: Vec<LockedPackage> =
            serde_json::from_value(input.get("subject").cloned().expect("subject package list"))
                .expect("subject packages are typed");
        let sidecar: Vec<LockedPackage> =
            serde_json::from_value(input.get("sidecar").cloned().expect("sidecar package list"))
                .expect("sidecar packages are typed");
        let actual: Vec<StaleDependency> = stale_dependencies(&subject, &sidecar);
        assert_expected_value(
            case,
            &serde_json::to_value(&actual).expect("stale dependencies serialize"),
        );
    }
    assert!(seen_cases > 0, "stale dependency cases ran");
}

#[test]
fn collation_order_matches_captured_ascii_order() {
    let fixture: Value = read_fixture_json("collation-order.json");
    let input: Vec<String> =
        serde_json::from_value(fixture.get("input").cloned().expect("collation input list"))
            .expect("collation input strings");
    let expected: Vec<String> = serde_json::from_value(
        fixture
            .get("expected")
            .cloned()
            .expect("collation expected list"),
    )
    .expect("collation expected strings");
    let mut actual: Vec<String> = input;
    actual.sort_by(|left, right| -> std::cmp::Ordering {
        return crate::sidecar_locks_collation::compare_collated(left.as_str(), right.as_str());
    });
    assert_eq!(actual, expected);
}

#[test]
fn dependency_tree_labels_ignore_paths_markers_and_invalid_lines() {
    let good: Vec<LockedPackage> = dependency_packages(
        "serde v1.0.200 (/some/path)\nclap v4.5.0\nserde v1.0.200 (/some/path)\nshared v0.1.0 (/some/path) (*)\n",
    )
    .expect("recorded tree labels parse");
    assert_eq!(
        good,
        vec![
            LockedPackage {
                name: "clap".to_string(),
                version: "4.5.0".to_string(),
            },
            LockedPackage {
                name: "serde".to_string(),
                version: "1.0.200".to_string(),
            },
            LockedPackage {
                name: "shared".to_string(),
                version: "0.1.0".to_string(),
            },
        ]
    );
    for (tree, expected_message) in [
        ("", "cargo tree printed an invalid package label: \"\""),
        (
            "serde 1.0.200\n",
            "cargo tree printed an invalid package label: \"serde 1.0.200\"",
        ),
        (
            "serde\n",
            "cargo tree printed an invalid package label: \"serde\"",
        ),
    ] {
        match dependency_packages(tree) {
            Ok(_) => {
                panic!("invalid tree label {tree:?} is refused");
            }
            Err(error) => {
                assert_eq!(error.name(), "NativeVerificationError");
                assert_eq!(error.to_string(), expected_message);
            }
        }
    }
}
