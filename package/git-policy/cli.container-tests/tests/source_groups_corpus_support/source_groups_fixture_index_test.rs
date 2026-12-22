//! What:
//!  The fixture-index integrity test for the source-group-map corpus.
//! Why:
//!  The committed corpus is the durable oracle,
//!  so every recorded digest,
//!  size and case count must match the files on disk.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! assert.equal(sha256(await readFile(path)), recordedSha);
//! ```

/// Import the shared digest helper.
use git_policy_cli_container_tests::container_image_sha256::sha256_hex;
/// Import JSON values for the fixture index.
use serde_json::Value;
/// Import filesystem operations for index checks.
use std::fs;

use super::source_groups_fixture_tree::fixture_root;

/// Count every `case.json` below the fixture trees.
fn count_tree_cases() -> usize {
    let mut total: usize = 0;
    let topics_root = fixture_root().join("trees");
    let topics = fs::read_dir(&topics_root).expect("fixture topics are readable");
    for topic_entry in topics {
        let topic = topic_entry.expect("topic entry is readable");
        if !topic.file_type().expect("topic type is readable").is_dir() {
            continue;
        }
        let cases = fs::read_dir(topic.path()).expect("fixture cases are readable");
        for case_entry in cases {
            let case = case_entry.expect("case entry is readable");
            if case.file_type().expect("case type is readable").is_dir() {
                total += 1;
            }
        }
    }
    return total;
}

#[test]
fn fixture_index_digests_and_counts_match_the_committed_files() {
    let root = fixture_root();
    let text: String = fs::read_to_string(root.join("index.json"))
        .expect("fixture index is readable");
    let index: Value = serde_json::from_str(&text).expect("fixture index is valid JSON");
    let files = index["files"].as_array().expect("fixture files are a list");
    assert!(!files.is_empty(), "the fixture index names files");
    for item in files {
        let relative: &str = item["path"].as_str().expect("fixture path is a string");
        let expected_sha: &str = item["sha256"].as_str().expect("digest is a string");
        let expected_bytes: u64 = item["bytes"].as_u64().expect("size is a number");
        let content: Vec<u8> = fs::read(root.join(relative)).expect("fixture file is readable");
        assert_eq!(sha256_hex(&content), expected_sha, "digest of {relative}");
        assert_eq!(content.len() as u64, expected_bytes, "size of {relative}");
    }
    let pure_text: String =
        fs::read_to_string(root.join("pure-cases.json")).expect("pure cases are readable");
    let pure: Value = serde_json::from_str(&pure_text).expect("pure cases are valid JSON");
    let pure_count: usize = pure["cases"]
        .as_array()
        .expect("pure cases are a list")
        .len();
    assert_eq!(
        Some(pure_count as u64),
        index["pureCaseCount"].as_u64(),
        "pure case count"
    );
    assert_eq!(
        Some(count_tree_cases() as u64),
        index["treeCaseCount"].as_u64(),
        "tree case count"
    );
}
