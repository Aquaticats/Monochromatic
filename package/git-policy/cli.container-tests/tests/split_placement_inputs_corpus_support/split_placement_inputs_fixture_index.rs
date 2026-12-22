//! What:
//!  The fixture-index integrity test for the split placement input corpus.
//! Why:
//!  The committed corpus is the durable oracle,
//!  so every recorded digest,
//!  byte count and case count must match the files
//!  on disk,
//!  and no living Markdown may be hashed into the index.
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
/// Import path types for fixture files.
use std::path::PathBuf;

use super::split_placement_inputs_fixture_tree::{
    all_files_under,
    fixture_root,
    read_fixture_json,
};

#[test]
fn fixture_index_digests_and_counts_match_the_committed_files() {
    let root: PathBuf = fixture_root();
    // The parsed index record.
    let index: Value = read_fixture_json("index.json");
    let files: &Vec<Value> = index["fixtures"]
        .as_array()
        .expect("fixture files are a list");
    assert!(!files.is_empty(), "the fixture index names files");
    for item in files {
        let relative: &str = item["path"].as_str().expect("fixture path is a string");
        assert!(!relative.ends_with(".md"), "no living Markdown is hashed");
        let expected_sha: &str = item["sha256"].as_str().expect("fixture digest is a string");
        let expected_bytes: u64 = item["bytes"].as_u64().expect("fixture bytes is a number");
        let content: Vec<u8> = fs::read(root.join(relative)).expect("fixture file is readable");
        assert_eq!(
            sha256_hex(content.as_slice()).as_str(),
            expected_sha,
            "digest of {relative}"
        );
        assert_eq!(content.len() as u64, expected_bytes, "bytes of {relative}");
    }
    // Every non-Markdown data file under the fixture root is indexed.
    let mut listed: Vec<String> = Vec::new();
    for item in files {
        listed.push(
            item["path"]
                .as_str()
                .expect("fixture path is a string")
                .to_string(),
        );
    }
    listed.sort();
    // The data files found on disk.
    let mut on_disk: Vec<String> = Vec::new();
    for relative in all_files_under(root.as_path()) {
        if relative == "index.json" || relative.ends_with(".md") {
            continue;
        }
        on_disk.push(relative);
    }
    assert_eq!(listed, on_disk, "index names every committed data file");
    // The pure case count matches the case list.
    let pure: Value = read_fixture_json("pure-cases.json");
    let pure_count: usize = pure["cases"]
        .as_array()
        .expect("pure cases are a list")
        .len();
    assert_eq!(
        Some(pure_count as u64),
        index["pureCaseCount"].as_u64(),
        "pure case count"
    );
    // The tree case count matches the committed case folders.
    let trees: PathBuf = root.join("trees");
    let mut tree_count: usize = 0;
    for entry in fs::read_dir(trees.as_path()).expect("tree cases are readable") {
        let found = entry.expect("tree case entry is readable");
        if found
            .file_type()
            .expect("tree case type is readable")
            .is_dir()
        {
            tree_count += 1;
        }
    }
    assert_eq!(
        Some(tree_count as u64),
        index["treeCaseCount"].as_u64(),
        "tree case count"
    );
    // The recorded source commit and source list are present.
    assert!(
        index["sourceCommit"]
            .as_str()
            .is_some_and(|commit| return !commit.is_empty()),
        "source commit is recorded"
    );
    assert!(
        !index["sources"]
            .as_array()
            .expect("sources are a list")
            .is_empty(),
        "captured source files are recorded"
    );
}
