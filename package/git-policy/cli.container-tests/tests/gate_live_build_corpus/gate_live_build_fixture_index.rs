//! Digest and size checks for the committed gate live build reference corpus.

use std::fs;
use std::path::PathBuf;

use git_policy_cli_container_tests::container_image_base_image_constants::repository_root;
use git_policy_cli_container_tests::container_image_sha256::sha256_hex;
use serde_json::Value;

use crate::gate_live_build_fixture_support::{
    fixture_directory,
    read_fixture_json,
};

fn check_entries(
    entries: &Vec<Value>,
    base: &std::path::Path,
) {
    for entry in entries {
        let relative: &str = entry["path"].as_str().expect("entry has a path");
        let expected_bytes: u64 = entry["bytes"].as_u64().expect("entry has a byte count");
        let expected_sha: &str = entry["sha256"].as_str().expect("entry has a digest");
        let bytes: Vec<u8> =
            fs::read(base.join(relative)).expect("indexed file is readable");
        assert_eq!(bytes.len() as u64, expected_bytes, "size of {relative}");
        assert_eq!(sha256_hex(bytes.as_slice()), expected_sha, "digest of {relative}");
    }
}

#[test]
fn fixture_index_digests_match_sources_and_committed_files() {
    let index: Value = read_fixture_json("index.json");
    assert_eq!(
        index["captureRevision"].as_str(),
        Some("ed8b96805ecc855b16cfc8b14467d8f2feaca7a6"),
        "capture revision"
    );
    let sources: &Vec<Value> = index["sources"].as_array().expect("sources are an array");
    check_entries(sources, repository_root().as_path());
    let fixtures: &Vec<Value> =
        index["fixtures"].as_array().expect("fixtures are an array");
    check_entries(fixtures, fixture_directory().as_path());
    let _root: PathBuf = repository_root();
}
