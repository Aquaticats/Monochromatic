//! Checks the committed split lifted crate names fixture index against its files.

use git_policy_cli_container_tests::container_image_sha256::sha256_hex;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// The root holding the committed split lifted crate names fixtures.
fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/split-lifted-crate-names");
}

/// Read and parse the committed fixture index.
fn index_value() -> Value {
    let index_text: String =
        fs::read_to_string(fixture_root().join("index.json")).expect("fixture index is readable");
    return serde_json::from_str(index_text.as_str()).expect("fixture index is valid JSON");
}

#[test]
fn split_lifted_crate_names_fixture_index_digests_match_the_committed_files() {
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

#[test]
fn split_lifted_crate_names_fixture_index_digests_match_the_captured_sources() {
    let index: Value = index_value();
    let repository: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let sources: &Vec<Value> = index["sources"].as_array().expect("source list is present");
    assert!(!sources.is_empty(), "source list holds files");
    for item in sources {
        let path_text: &str = item["path"].as_str().expect("source path is a string");
        let expected_sha: &str = item["sha256"].as_str().expect("digest is a string");
        let expected_bytes: u64 = item["bytes"].as_u64().expect("size is a number");
        let content: Vec<u8> =
            fs::read(repository.join(path_text)).expect("captured source file is readable");
        let actual_sha: String = sha256_hex(&content);
        assert_eq!(actual_sha, expected_sha, "digest of {path_text}");
        assert_eq!(content.len() as u64, expected_bytes, "size of {path_text}");
    }
}

#[test]
fn split_lifted_crate_names_fixture_index_names_every_case_directory() {
    let index: Value = index_value();
    let cases: &Vec<Value> = index["cases"].as_array().expect("case list is present");
    let mut listed: Vec<String> = Vec::new();
    for case in cases {
        let name: &str = case.as_str().expect("case name is a string");
        listed.push(name.to_string());
        assert!(
            fixture_root()
                .join("cases")
                .join(name)
                .join("case.json")
                .is_file(),
            "case {name} has its case file"
        );
    }
    let mut found: Vec<String> = Vec::new();
    let entries = fs::read_dir(fixture_root().join("cases")).expect("case folder is readable");
    for entry_result in entries {
        let entry = entry_result.expect("case entry is readable");
        found.push(entry.file_name().to_string_lossy().into_owned());
    }
    listed.sort();
    found.sort();
    assert_eq!(listed, found, "index names every case directory once");
}
