//! What:
//!  The fixture-index integrity test for the split placement tree corpus.
//! Why:
//!  The committed corpus is the durable oracle,
//!  so every recorded digest,
//!  byte count and case name must match the files on disk,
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

use super::split_placement_tree_fixture_tree::{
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

/// What:
///  Check the fixture index digests,
///  byte counts and recorded case names against the committed files.
/// Why:
///  A changed or missing fixture must fail before any behavior comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assertIndexMatchesCommittedFiles();
/// ```
#[test]
fn fixture_index_digests_and_counts_match_the_committed_files() {
    let root: PathBuf = fixture_root();
    let index: Value = read_fixture_json("index.json");
    let files: &Vec<Value> = index["fixtures"]
        .as_array()
        .expect("fixture files are a list");
    assert!(!files.is_empty(), "the fixture index names files");
    for item in files {
        let relative: &str = item["path"].as_str().expect("fixture path is a string");
        assert!(
            !relative.ends_with(".md") && relative != "index.json",
            "the index hashes no living markdown or itself: {relative}"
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
    }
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
    let mut on_disk: Vec<String> = Vec::new();
    for relative in all_files_under(root.as_path()) {
        if relative == "index.json" || relative.ends_with(".md") {
            continue;
        }
        on_disk.push(relative);
    }
    assert_eq!(listed, on_disk, "index names every committed data file");
    let pure: &Vec<Value> = index["pureCases"]
        .as_array()
        .expect("pure cases are a list");
    for item in pure {
        let name: &str = item.as_str().expect("pure case name is text");
        assert!(
            root.join("cases").join(name).join("case.json").is_file(),
            "pure case {name} has its case file"
        );
    }
    assert_eq!(
        pure.len(),
        case_directory_count(root.join("cases").as_path()),
        "pure case count"
    );
    let trees: &Vec<Value> = index["treeCases"]
        .as_array()
        .expect("tree cases are a list");
    for item in trees {
        let name: &str = item.as_str().expect("tree case name is text");
        assert!(
            root.join("trees").join(name).join("case.json").is_file(),
            "tree case {name} has its case file"
        );
    }
    assert_eq!(
        trees.len(),
        case_directory_count(root.join("trees").as_path()),
        "tree case count"
    );
    assert!(
        index["sourceCommit"]
            .as_str()
            .is_some_and(|commit| return !commit.is_empty()),
        "source commit is recorded"
    );
    let sources: &Vec<Value> = index["sources"].as_array().expect("sources are a list");
    assert!(!sources.is_empty(), "captured source files are recorded");
    for item in sources {
        assert!(
            item["path"]
                .as_str()
                .is_some_and(|path| return !path.is_empty()),
            "source path is recorded"
        );
        assert!(
            item["bytes"].as_u64().is_some(),
            "source byte count is recorded"
        );
        assert!(
            item["sha256"]
                .as_str()
                .is_some_and(|digest| return !digest.is_empty()),
            "source digest is recorded"
        );
    }
}
