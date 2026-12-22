//! What:
//!  Checks the committed split package contents fixture index against its files.
//! Why:
//!  The corpus survives an ordinary new checkout and hashes no living Markdown.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Read index.json and compare every listed fixture digest and case directory.
//! ```

use crate::support;
use crate::support::fixture_root;
use git_policy_cli_container_tests::container_image_sha256::sha256_hex;
use serde_json::Value;
use std::collections::BTreeSet;
use std::fs;

// Read and parse the committed fixture index.
fn index_value() -> Value {
    let index_text: String =
        fs::read_to_string(fixture_root().join("index.json")).expect("fixture index is readable");
    return serde_json::from_str(index_text.as_str()).expect("fixture index is valid JSON");
}

/// Captured fixture digests and byte counts match the committed files.
#[test]
fn split_package_contents_fixture_index_digests_match_the_committed_files() {
    let index: Value = index_value();
    let fixtures: &Vec<Value> = index["fixtures"]
        .as_array()
        .expect("fixture list is present");
    assert!(!fixtures.is_empty(), "fixture list holds files");
    for item in fixtures {
        let path_text: &str = item["path"].as_str().expect("fixture path is a string");
        let expected_sha: &str = item["sha256"].as_str().expect("digest is a string");
        let expected_bytes: u64 = item["bytes"].as_u64().expect("size is a number");
        let content: Vec<u8> =
            fs::read(fixture_root().join(path_text)).expect("fixture file is readable");
        let actual_sha: String = sha256_hex(&content);
        assert_eq!(actual_sha, expected_sha, "digest of {path_text}");
        assert_eq!(content.len() as u64, expected_bytes, "size of {path_text}");
    }
}

/// Index case names match every captured case directory once.
#[test]
fn split_package_contents_fixture_index_names_every_case_directory() {
    let index: Value = index_value();
    let cases: &Vec<Value> = index["cases"].as_array().expect("case list is present");
    let mut listed: BTreeSet<String> = BTreeSet::new();
    for case in cases {
        let name: &str = case.as_str().expect("case name is a string");
        let _ = listed.insert(name.to_string());
        assert!(
            fixture_root()
                .join("cases")
                .join(name)
                .join("case.json")
                .is_file(),
            "case {name} has its case file"
        );
    }
    let mut found: BTreeSet<String> = BTreeSet::new();
    let entries = fs::read_dir(fixture_root().join("cases")).expect("case folder is readable");
    for entry_result in entries {
        let entry = entry_result.expect("case entry is readable");
        let _ = found.insert(entry.file_name().to_string_lossy().into_owned());
    }
    assert_eq!(listed, found, "index names every case directory once");
}

/// The index hashes no living Markdown and no ignored component name.
#[test]
fn split_package_contents_fixture_index_hashes_no_markdown_or_ignored_component() {
    let index: Value = index_value();
    let fixtures: &Vec<Value> = index["fixtures"]
        .as_array()
        .expect("fixture list is present");
    for item in fixtures {
        let path_text: &str = item["path"].as_str().expect("fixture path is a string");
        assert!(
            !path_text.ends_with(".md"),
            "living Markdown hashed: {path_text}"
        );
        assert!(
            !path_text.ends_with("meta.json"),
            "ignored meta.json hashed: {path_text}"
        );
        for part in path_text.split('/') {
            assert_ne!(
                part, "target",
                "ignored target component hashed: {path_text}"
            );
        }
    }
}

/// The index lists every captured input besides its living docs and metadata.
#[test]
fn split_package_contents_fixture_index_lists_every_committed_input() {
    let index: Value = index_value();
    let fixtures: &Vec<Value> = index["fixtures"]
        .as_array()
        .expect("fixture list is present");
    let mut listed: BTreeSet<String> = BTreeSet::new();
    for item in fixtures {
        let path_text: &str = item["path"].as_str().expect("fixture path is a string");
        let _ = listed.insert(path_text.to_string());
    }
    let mut metadata: BTreeSet<String> = BTreeSet::new();
    let _ = metadata.insert("index.json".to_string());
    let _ = metadata.insert(".gitattributes".to_string());
    let _ = metadata.insert("README.md".to_string());
    let _ = metadata.insert("REPRODUCE.md".to_string());
    let mut found: BTreeSet<String> = BTreeSet::new();
    for path in support::all_files_under(fixture_root().as_path()) {
        if !metadata.contains(&path) {
            let _ = found.insert(path);
        }
    }
    assert_eq!(listed, found, "index lists every fixture input");
}
