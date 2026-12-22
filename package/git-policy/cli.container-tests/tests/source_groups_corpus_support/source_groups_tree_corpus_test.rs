//! What:
//!  The tree-case comparison test of the source-group-map reference corpus.
//! Why:
//!  Every captured tree operation must answer its recorded value or refusal
//!  and leave the recorded tree state,
//!  compared after the corpus's documented normalizations.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of treeCases) assert.deepStrictEqual(actualOf(testCase), testCase.expected);
//! ```

/// Import JSON values for the case records.
use serde_json::Value;
/// Import filesystem reading for tree case folders.
use std::fs;
/// Import paths for tree case folders.
use std::path::PathBuf;

use super::source_groups_fixture_tree::{
    fixture_root,
    materialize_case,
    read_case,
};
use super::source_groups_normalization::normalize_value;
use super::source_groups_pure_corpus_test::assert_same_outcome;
use super::source_groups_tree_group_layout_cases::run_group_layout_tree_case;
use super::source_groups_tree_link_cases::run_link_tree_case;

/// Run one captured tree case from its topic and folder name.
pub fn run_tree_case(
    topic: &str,
    name: &str,
) {
    let case: Value = read_case(topic, name);
    let request: &Value = &case["request"];
    let expected: &Value = &case["expected"];
    let operation: &str = request["operation"]
        .as_str()
        .expect("tree case operation is a string");
    let (_temporary, root) = materialize_case(topic, name, &case);
    let root_text: String = root.to_string_lossy().into_owned();
    let actual: Value = match topic {
        "group" | "layout" => {
            run_group_layout_tree_case(operation, request, &root, &root_text)
        }
        "links" => run_link_tree_case(operation, request, &root, &root_text),
        _ => None,
    }
    .unwrap_or_else(|| {
        panic!("tree corpus runner does not handle operation '{topic}:{operation}'")
    });
    let normalized: Value = normalize_value(&actual, &root_text);
    let label: String = format!("{topic}/{name}");
    assert_same_outcome(&label, normalized, expected);
}

#[test]
fn every_captured_tree_case_matches_the_rust_answer() {
    let trees_root: PathBuf = fixture_root().join("trees");
    let topics = fs::read_dir(&trees_root).expect("tree topics are readable");
    let mut count: usize = 0;
    for topic_entry in topics {
        let topic = topic_entry.expect("topic entry is readable");
        if !topic.file_type().expect("topic type is readable").is_dir() {
            continue;
        }
        let topic_name: String = topic.file_name().to_string_lossy().into_owned();
        let cases = fs::read_dir(topic.path()).expect("tree cases are readable");
        for case_entry in cases {
            let case = case_entry.expect("case entry is readable");
            if !case.file_type().expect("case type is readable").is_dir() {
                continue;
            }
            let case_name: String = case.file_name().to_string_lossy().into_owned();
            run_tree_case(&topic_name, &case_name);
            count += 1;
        }
    }
    assert!(count > 0, "the tree corpus holds cases");
}
