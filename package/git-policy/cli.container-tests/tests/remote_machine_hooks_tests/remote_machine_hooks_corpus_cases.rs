//! Replays the committed TypeScript reference corpus for the rented machine hooks.

use crate::recording_as_read_in_this_checkout::recording_as_read_in_this_checkout;
use crate::support::remote_machine_hooks_fixture_tree::{
    fixture_document,
    input_text,
    repository_root,
    string_list,
};
use crate::support::remote_machine_hooks_main_case::replay_main_case;
use crate::support::remote_machine_hooks_prepare_case::replay_prepare_case;
use crate::support::remote_machine_hooks_snapshot_case::replay_snapshot_case;
use serde_json::Value;

#[test]
fn hooks_corpus_has_expected_shape() {
    let document: Value = fixture_document();
    assert_eq!(document["schemaVersion"].as_u64(), Some(1));
    assert_eq!(
        document["captureCommit"].as_str(),
        Some("879c2d54de180254dbb6ec76b9501a296f7b9bf3")
    );
    let source_files: Vec<String> = string_list(&document["sourceFiles"]);
    assert!(source_files.contains(&String::from(
        "package/git-policy/cli/bin/native-rented-machine.ts"
    )));
    assert!(source_files.contains(&String::from(
        "package/git-policy/cli/bin/native-rented-machine-worktree-snapshot.ts"
    )));
    let source_tests: Vec<String> = string_list(&document["sourceTestFiles"]);
    assert!(source_tests.contains(&String::from(
        "package/git-policy/cli/bin/native-rented-machine.unit.test.ts"
    )));
    assert!(
        !document["normalizedFields"]
            .as_array()
            .expect("normalized fields")
            .is_empty()
    );
    assert!(!input_text(&document, "lockText").is_empty());
}

#[test]
fn replays_every_committed_hook_case() {
    let document: Value = fixture_document();
    let lock_text: &str = input_text(&document, "lockText");
    let repo_root = repository_root();
    let repo_root_text: String = repo_root.to_string_lossy().replace('\\', "/");
    let cases: &Vec<Value> = document["cases"].as_array().expect("cases list");
    let mut replayed: usize = 0;
    for case in cases {
        let id: &str = case["id"].as_str().expect("case id");
        let operation: &str = case["operation"].as_str().expect("operation");
        let input: &Value = &case["input"];
        let expected: &Value = &recording_as_read_in_this_checkout(
            &case["expected"],
            repo_root_text.as_str(),
            "<repo>",
        );
        match operation {
            "prepareTheMachine" => {
                replay_prepare_case(input, expected, id, lock_text, repo_root_text.as_str())
            }
            "pushTheWorktreeSnapshot" => {
                replay_snapshot_case(input, expected, id, repo_root_text.as_str())
            }
            "main" => replay_main_case(input, expected, id, lock_text, repo_root_text.as_str()),
            other => panic!("case {id} names unknown operation {other}"),
        }
        replayed += 1;
    }
    assert_eq!(replayed, cases.len());
    assert!(replayed > 0);
}
