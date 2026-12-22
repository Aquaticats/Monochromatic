//! What:
//!  The pure-case comparison test of the source-group-map reference corpus.
//! Why:
//!  Every captured pure operation must answer its recorded value or refusal,
//!  compared after the corpus's documented normalizations.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of corpus.cases) assert.deepStrictEqual(actualOf(testCase), testCase.expected);
//! ```

/// Import JSON values for the corpus and outcomes.
use serde_json::Value;
/// Import filesystem reading for the corpus file.
use std::fs;

use super::source_groups_fixture_tree::fixture_root;
use super::source_groups_normalization::normalize_value;
use super::source_groups_pure_folder_rule_cases::run_folder_rule_pure_case;
use super::source_groups_pure_group_cases::run_group_pure_case;
use super::source_groups_pure_layout_cases::run_layout_pure_case;

/// Compare one actual outcome with its expected record and print both on failure.
pub fn assert_same_outcome(
    case_name: &str,
    actual: Value,
    expected: &Value,
) {
    assert_eq!(
        &actual,
        expected,
        "case {case_name} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&actual).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
}

#[test]
fn every_captured_pure_case_matches_the_rust_answer() {
    let path = fixture_root().join("pure-cases.json");
    let text: String = fs::read_to_string(&path).expect("pure case corpus is readable");
    let document: Value = serde_json::from_str(&text).expect("pure case corpus is valid JSON");
    let cases: &Vec<Value> = document["cases"]
        .as_array()
        .expect("pure cases are a list");
    assert!(!cases.is_empty(), "the pure corpus holds cases");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name is a string");
        let operation: &str = case["operation"]
            .as_str()
            .expect("case operation is a string");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let actual: Value = match run_group_pure_case(operation, input, "") {
            Some(found) => found,
            None => match run_layout_pure_case(name, operation, input, "") {
                Some(found) => found,
                None => run_folder_rule_pure_case(operation, input, "")
                    .unwrap_or_else(|| {
                        panic!("pure corpus runner does not handle operation '{operation}'")
                    }),
            },
        };
        let normalized: Value = normalize_value(&actual, "");
        assert_same_outcome(name, normalized, expected);
    }
}
