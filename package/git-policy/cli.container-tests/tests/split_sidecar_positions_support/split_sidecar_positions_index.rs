//! What:
//!  The fixture-index integrity test for the split sidecar positions corpus.
//! Why:
//!  Every recorded digest,
//!  byte count and case name must match the committed files,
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
use std::path::{
    Path,
    PathBuf,
};

use super::split_sidecar_positions_fixture_tree::{
    all_files_under,
    fixture_root,
    read_fixture_json,
};

// Count the case directories under one fixture folder.
fn case_directory_count(folder: &Path) -> usize {
    let mut count: usize = 0;
    for entry in fs::read_dir(folder).expect("case folder is readable") {
        let found = entry.expect("case entry is readable");
        if found
            .file_type()
            .expect("case entry type is readable")
            .is_dir()
        {
            count += 1;
        }
    }
    return count;
}

// List the sorted directory names under one fixture folder.
fn directory_names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for entry in fs::read_dir(folder).expect("fixture folder is readable") {
        let found = entry.expect("fixture entry is readable");
        if found
            .file_type()
            .expect("fixture entry type is readable")
            .is_dir()
        {
            names.push(found.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    return names;
}

// Read the list of strings under one index member.
fn index_strings(
    index: &Value,
    member: &str,
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for item in index[member].as_array().expect("index member is an array") {
        out.push(item.as_str().expect("index entry is text").to_string());
    }
    return out;
}

/// What:
///  Check the fixture index digests,
///  byte counts,
///  case names and bases against the committed files.
/// Why:
///  A changed or missing fixture must fail before any behavior comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assertIndexMatchesCommittedFiles();
/// ```
pub fn fixture_index_digests_and_counts_match_the_committed_files() {
    let root: PathBuf = fixture_root();
    let index: Value = read_fixture_json("index.json");
    let files: &Vec<Value> = index["fixtures"]
        .as_array()
        .expect("fixture files are a list");
    assert!(!files.is_empty(), "the fixture index names files");
    let mut listed: Vec<String> = Vec::new();
    for item in files {
        let relative: &str = item["path"].as_str().expect("fixture path is a string");
        assert!(
            !relative.ends_with(".md") && relative != "index.json",
            "the index hashes no living markdown or itself: {relative}"
        );
        let parts: Vec<&str> = relative.split('/').collect();
        assert!(
            !parts.contains(&"target") && !parts.contains(&"meta.json"),
            "no ignored component name is used: {relative}"
        );
        let expected_sha: &str = item["sha256"].as_str().expect("fixture digest is a string");
        let expected_bytes: u64 = item["bytes"].as_u64().expect("fixture bytes is a number");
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
    let mut on_disk: Vec<String> = Vec::new();
    for relative in all_files_under(root.as_path()) {
        if relative == "index.json" || relative.ends_with(".md") {
            continue;
        }
        on_disk.push(relative);
    }
    assert_eq!(listed, on_disk, "index names every committed data file");
    let case_names: Vec<String> = index_strings(&index, "caseNames");
    let mut sorted_case_names: Vec<String> = case_names.clone();
    sorted_case_names.sort();
    assert_eq!(
        sorted_case_names,
        directory_names(root.join("cases").as_path()),
        "index names every case directory"
    );
    assert_eq!(
        index["caseCount"].as_u64(),
        Some(case_names.len() as u64),
        "index case count matches the case names"
    );
    assert_eq!(
        directory_names(root.join("cases").as_path()).len(),
        case_directory_count(root.join("cases").as_path()),
        "case directory count"
    );
    assert_eq!(
        index_strings(&index, "bases"),
        directory_names(root.join("bases").as_path()),
        "index names every base directory"
    );
    assert!(
        index["sourceCommit"]
            .as_str()
            .is_some_and(|commit| return !commit.is_empty()),
        "source commit is recorded"
    );
    let sources: Vec<String> = index_strings(&index, "sources");
    assert!(!sources.is_empty(), "captured source files are recorded");
    for source in sources {
        assert!(!source.is_empty(), "source path is non-empty");
    }
}
