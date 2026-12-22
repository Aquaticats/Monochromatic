//! What:
//!  Tests for the pure tree facts and folder file cases of the split placement
//!  tree corpus.
//! Why:
//!  Each captured pure case runs through the Rust equivalent and compares its
//!  exact expected value.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const one of pureCases) assert.deepEqual(runPureCase(one), one.expected);
//! ```

/// Import JSON values for case comparison.
use serde_json::Value;

use super::split_placement_tree_fixture_tree::read_fixture_json;
use super::split_placement_tree_outcomes::run_pure_case;

// Replay one pure case from its committed case file.
fn run_case(case_name: &str) {
    let relative: String = format!("cases/{case_name}/case.json");
    let case: Value = read_fixture_json(relative.as_str());
    let actual: Value = run_pure_case(&case);
    let expected: &Value = &case["expected"];
    assert_eq!(
        &actual,
        expected,
        "case {case_name} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&actual).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
}

/// Captured case `tree-subjects-declarers-and-paths`.
#[test]
fn tree_subjects_declarers_and_paths() {
    run_case("tree-subjects-declarers-and-paths");
}

/// Captured case `files-nested-folders-and-sidecars`.
#[test]
fn files_nested_folders_and_sidecars() {
    run_case("files-nested-folders-and-sidecars");
}

/// Captured case `tree-source-outside-root-and-normalization`.
#[test]
fn tree_source_outside_root_and_normalization() {
    run_case("tree-source-outside-root-and-normalization");
}

/// Captured case `tree-empty`.
#[test]
fn tree_empty() {
    run_case("tree-empty");
}

/// Captured case `files-empty`.
#[test]
fn files_empty() {
    run_case("files-empty");
}
