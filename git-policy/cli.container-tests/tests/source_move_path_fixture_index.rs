//! Checks the committed source-move path fixture index against its files.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::container_image_sha256::sha256_hex;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

// The root holding the committed source-move path fixtures.
fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/source-move-paths");
}

/// Every indexed fixture file keeps its captured digest and byte count.
#[test]
fn fixture_index_digests_match_the_committed_files() {
    let index_text: String =
        fs::read_to_string(fixture_root().join("index.json")).expect("fixture index is readable");
    let index: Value = serde_json::from_str(&index_text).expect("fixture index is valid JSON");
    let fixtures: &Vec<Value> = index["fixtures"]
        .as_array()
        .expect("fixture list is present");
    assert!(!fixtures.is_empty(), "fixture list is not empty");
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

/// Every captured case names its case file and each case file is listed once.
#[test]
fn fixture_index_names_each_case_directory() {
    let index_text: String =
        fs::read_to_string(fixture_root().join("index.json")).expect("fixture index is readable");
    let index: Value = serde_json::from_str(&index_text).expect("fixture index is valid JSON");
    assert!(
        index["sourceCommit"]
            .as_str()
            .is_some_and(|commit| return commit.len() == 40),
        "capture records the forty-character source commit"
    );
    let cases: &Vec<Value> = index["cases"].as_array().expect("case list is present");
    assert!(!cases.is_empty(), "case list is not empty");
    let mut seen: Vec<String> = Vec::new();
    for case in cases {
        let name: &str = case.as_str().expect("case name is a string");
        assert!(
            !seen.iter().any(|held| return held == name),
            "case {name} listed once"
        );
        seen.push(name.to_string());
        assert!(
            fixture_root()
                .join("cases")
                .join(name)
                .join("case.json")
                .is_file(),
            "case {name} has its case file"
        );
    }
    let entries = fs::read_dir(fixture_root().join("cases")).expect("case folder is readable");
    for entry_result in entries {
        let entry = entry_result.expect("case entry is readable");
        let name: String = entry.file_name().to_string_lossy().into_owned();
        assert!(seen.contains(&name), "case folder {name} is indexed");
    }
}
