//! Verifies the committed base image command fixture index digests.

use crate::base_image_command_support::fixtures::fixture_root;
use git_policy_cli_container_tests::container_image_sha256::sha256_hex;
use serde_json::Value;

pub fn fixture_index_digests_match() {
    let index_path = fixture_root().join("index.json");
    let bytes: Vec<u8> = std::fs::read(index_path).expect("fixture index is readable");
    let index: Value = serde_json::from_slice(&bytes).expect("fixture index is JSON");
    let fixtures: &Vec<Value> = index["fixtures"]
        .as_array()
        .expect("fixture list is present");
    for item in fixtures {
        let path: &str = item["path"].as_str().expect("fixture path is a string");
        let expected_sha: &str = item["sha256"].as_str().expect("digest is a string");
        let expected_bytes: u64 = item["bytes"].as_u64().expect("size is a number");
        let content: Vec<u8> =
            std::fs::read(fixture_root().join(path)).expect("fixture file is readable");
        assert_eq!(
            sha256_hex(content.as_slice()),
            expected_sha,
            "digest of {path}"
        );
        assert_eq!(content.len() as u64, expected_bytes, "size of {path}");
    }
}
