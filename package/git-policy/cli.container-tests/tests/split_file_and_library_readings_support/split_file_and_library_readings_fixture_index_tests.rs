//! What:
//!  Fixture index integrity checks for the split file and library readings
//!  corpus.
//! Why:
//!  Every recorded digest,
//!  byte count,
//!  case and input must match the committed files,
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
/// Import filesystem operations.
use std::fs;
/// Import key and path types.
use std::collections::BTreeSet;
use std::path::PathBuf;

use super::fixture_tree::{
    all_files_under,
    fixture_root,
    read_fixture_json,
};

// Read and parse the committed fixture index.
fn index_value() -> Value {
    return read_fixture_json("index.json");
}

/// What:
///  Every indexed fixture file matches its digest and byte count.
/// Why:
///  The committed corpus is the durable oracle only while its bytes stay
///  fixed.
#[test]
fn split_file_and_library_readings_fixture_index_digests_match() {
    // The committed fixture root.
    let root: PathBuf = fixture_root();
    // The parsed index record.
    let index: Value = index_value();
    // The recorded fixture entries.
    let fixtures: &Vec<Value> = index["fixtures"]
        .as_array()
        .expect("fixture list is present");
    assert!(!fixtures.is_empty(), "fixture list holds files");
    for item in fixtures {
        // The fixture path relative to the fixture root.
        let relative: &str = item["path"]
            .as_str()
            .expect("fixture path is text");
        // The recorded SHA-256 digest.
        let expected_sha: &str = item["sha256"]
            .as_str()
            .expect("fixture digest is text");
        // The recorded byte count.
        let expected_bytes: u64 = item["bytes"]
            .as_u64()
            .expect("fixture bytes are a number");
        // The committed file's bytes.
        let content: Vec<u8> =
            fs::read(root.join(relative)).expect("fixture file is readable");
        assert_eq!(
            sha256_hex(content.as_slice()).as_str(),
            expected_sha,
            "digest of {relative}"
        );
        assert_eq!(
            content.len() as u64,
            expected_bytes,
            "bytes of {relative}"
        );
    }
}

/// What:
///  The index names every committed data file once.
/// Why:
///  A fixture file missing from the index would escape its digest check.
#[test]
fn split_file_and_library_readings_fixture_index_lists_every_input() {
    // The committed fixture root.
    let root: PathBuf = fixture_root();
    // The parsed index record.
    let index: Value = index_value();
    // The fixture paths the index lists.
    let mut listed: Vec<String> = Vec::new();
    for item in index["fixtures"].as_array().expect("fixture list is present") {
        listed.push(
            item["path"]
                .as_str()
                .expect("fixture path is text")
                .to_string(),
        );
    }
    listed.sort();
    // The data files that stand on disk beside the living Markdown.
    let mut on_disk: Vec<String> = Vec::new();
    for relative in all_files_under(root.as_path()) {
        if relative == "index.json" || relative.ends_with(".md") {
            continue;
        }
        on_disk.push(relative);
    }
    assert_eq!(listed, on_disk, "index names every committed data file");
}

/// What:
///  The index hashes no living Markdown and no ignored component name.
/// Why:
///  Line wrapping may change Markdown and ignored names break checkouts.
#[test]
fn split_file_and_library_readings_fixture_index_avoids_markdown_and_ignored_names() {
    // The parsed index record.
    let index: Value = index_value();
    for item in index["fixtures"].as_array().expect("fixture list is present") {
        // The fixture path the index records.
        let relative: &str = item["path"]
            .as_str()
            .expect("fixture path is text");
        assert!(
            !relative.ends_with(".md"),
            "living Markdown hashed: {relative}"
        );
        assert!(
            !relative.ends_with("meta.json"),
            "ignored meta.json hashed: {relative}"
        );
        for part in relative.split('/') {
            assert_ne!(
                part, "target",
                "ignored target component hashed: {relative}"
            );
        }
    }
}

/// What:
///  The index case names match every captured case directory once.
/// Why:
///  A new case folder the index omits must be caught.
#[test]
fn split_file_and_library_readings_fixture_index_names_every_case() {
    // The parsed index record.
    let index: Value = index_value();
    // The case names the index lists.
    let listed: BTreeSet<String> = index["cases"]
        .as_array()
        .expect("case list is present")
        .iter()
        .map(|item| {
            return item.as_str().expect("case name is text").to_string();
        })
        .collect();
    // The case folders that stand on disk.
    let mut found: BTreeSet<String> = BTreeSet::new();
    for entry_result in
        fs::read_dir(fixture_root().join("cases")).expect("case folder is readable")
    {
        let entry = entry_result.expect("case entry is readable");
        let name: String = entry.file_name().to_string_lossy().into_owned();
        assert!(
            fixture_root()
                .join("cases")
                .join(name.as_str())
                .join("case.json")
                .is_file(),
            "case {name} has its case file"
        );
        let _ = found.insert(name);
    }
    assert_eq!(listed, found, "index names every case directory once");
}

/// What:
///  The index records a source commit,
///  the operations and the TypeScript source digests.
/// Why:
///  A reader can trace the oracle to its revision and operation surface.
#[test]
fn split_file_and_library_readings_fixture_index_records_source_and_operations() {
    // The parsed index record.
    let index: Value = index_value();
    assert!(
        index["sourceCommit"]
            .as_str()
            .is_some_and(|commit| return !commit.is_empty()),
        "source commit is recorded"
    );
    assert_eq!(index["captureRevision"], index["sourceCommit"]);
    // The operation names the index records.
    let operations: BTreeSet<String> = index["operations"]
        .as_array()
        .expect("operations are a list")
        .iter()
        .map(|item| {
            return item
                .as_str()
                .expect("operation name is text")
                .to_string();
        })
        .collect();
    for operation in ["roundThree", "roundNine", "roundTen", "roundEleven"] {
        assert!(
            operations.contains(operation),
            "operation {operation} is recorded"
        );
    }
    // The TypeScript source entries the index records.
    let sources: &Vec<Value> = index["sources"]
        .as_array()
        .expect("source list is present");
    assert!(!sources.is_empty(), "source list holds files");
    for source in sources {
        // The source path relative to the repository root.
        let path: &str = source["path"]
            .as_str()
            .expect("source path is text");
        assert!(!path.ends_with(".md"), "living Markdown hashed: {path}");
        assert!(
            source["sha256"].as_str().is_some_and(|digest| return !digest.is_empty()),
            "digest of {path} is recorded"
        );
    }
}
