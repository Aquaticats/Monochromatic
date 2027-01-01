//! What:
//!  Fixture index integrity checks for the split library source rounds corpus.
//! Why:
//!  Every recorded digest,
//!  byte count and case list must match the committed files,
//!  and no living Markdown may be hashed into the index.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(sha256(readFile(path))).toBe(index.fixtures[i].sha256);
//! ```

/// Import the shared digest helper.
use git_policy_cli_container_tests::container_image_sha256::sha256_hex;
/// Import JSON values for index checks.
use serde_json::Value;
/// Import filesystem operations for index checks.
use std::fs;
/// Import path types for fixture files.
use std::path::PathBuf;

use super::split_library_source_rounds_fixture_tree::{
    all_files_under,
    fixture_root,
    read_fixture_json,
};

/// What:
///  Every indexed fixture file matches its digest and byte count.
/// Why:
///  The committed corpus is the durable oracle only while its bytes stay fixed.
#[test]
fn fixture_index_digests_and_counts_match_the_committed_files() {
    let root: PathBuf = fixture_root();
    // The parsed index record.
    let index: Value = read_fixture_json("index.json");
    let files: &Vec<Value> = index["fixtures"]
        .as_array()
        .expect("fixture files are a list");
    assert!(!files.is_empty(), "the fixture index names files");
    // The indexed relative paths in sorted order.
    let mut listed: Vec<String> = Vec::new();
    for item in files {
        let relative: &str = item["path"].as_str().expect("fixture path is text");
        assert!(!relative.ends_with(".md"), "no living Markdown is hashed");
        let expected_sha: &str = item["sha256"].as_str().expect("fixture digest is text");
        let expected_bytes: u64 = item["bytes"].as_u64().expect("fixture bytes are a number");
        let content: Vec<u8> = fs::read(root.join(relative)).expect("fixture file is readable");
        assert_eq!(
            sha256_hex(content.as_slice()).as_str(),
            expected_sha,
            "digest of {relative}"
        );
        assert_eq!(content.len() as u64, expected_bytes, "bytes of {relative}");
        listed.push(relative.to_string());
    }
    listed.sort();
    // Every non-Markdown data file under the fixture root is indexed.
    let mut on_disk: Vec<String> = Vec::new();
    for relative in all_files_under(root.as_path()) {
        if relative == "index.json" || relative.ends_with(".md") {
            continue;
        }
        on_disk.push(relative);
    }
    assert_eq!(listed, on_disk, "index names every committed data file");
    // The recorded source and capture revisions are present.
    assert!(
        index["sourceRevision"]
            .as_str()
            .is_some_and(|value| return !value.is_empty()),
        "source revision is recorded"
    );
    assert!(
        index["captureRevision"]
            .as_str()
            .is_some_and(|value| return !value.is_empty()),
        "capture revision is recorded"
    );
    assert!(
        !index["sources"]
            .as_array()
            .expect("sources are a list")
            .is_empty(),
        "captured source files are recorded"
    );
}

/// What:
///  The indexed case list matches the committed tree folders and count.
/// Why:
///  A new case folder that the index omits would escape the digest check.
#[test]
fn fixture_index_cases_match_the_tree_folders() {
    let root: PathBuf = fixture_root();
    let index: Value = read_fixture_json("index.json");
    let indexed_cases: Vec<String> = index["cases"]
        .as_array()
        .expect("case list is present")
        .iter()
        .map(|item| return item.as_str().expect("case name is text").to_string())
        .collect();
    // The case folders that stand in the corpus.
    let mut standing_cases: Vec<String> = Vec::new();
    for listed in fs::read_dir(root.join("trees")).expect("trees folder is readable") {
        let entry = listed.expect("tree entry is readable");
        if entry
            .file_type()
            .expect("tree entry type is readable")
            .is_dir()
        {
            standing_cases.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    let mut sorted_indexed: Vec<String> = indexed_cases.clone();
    sorted_indexed.sort();
    standing_cases.sort();
    assert_eq!(
        sorted_indexed, standing_cases,
        "indexed cases match folders"
    );
    assert_eq!(
        Some(standing_cases.len() as u64),
        index["treeCaseCount"].as_u64(),
        "tree case count"
    );
}
