//! Checks the committed source-move-apply fixture index against the files it names.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::container_image_sha256::sha256_hex;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// The root holding the committed source-move-apply fixtures.
fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/source-move-apply");
}

/// Every fixture file's byte count and digest match the index.
#[test]
fn fixture_index_digests_match_the_committed_files() {
    let index_text: String =
        fs::read_to_string(fixture_root().join("index.json")).expect("fixture index is readable");
    let index: Value =
        serde_json::from_str(index_text.as_str()).expect("fixture index is valid JSON");
    let fixtures: &Vec<Value> = index["fixtures"]
        .as_array()
        .expect("fixture list is present");
    for item in fixtures {
        let path_text: &str = item["path"].as_str().expect("fixture path is a string");
        let expected_sha: &str = item["sha256"].as_str().expect("digest is a string");
        let expected_bytes: u64 = item["bytes"].as_u64().expect("size is a number");
        let content: Vec<u8> =
            fs::read(fixture_root().join(path_text)).expect("fixture file is readable");
        let actual_sha: String = sha256_hex(content.as_slice());
        assert_eq!(actual_sha, expected_sha, "digest of {path_text}");
        assert_eq!(content.len() as u64, expected_bytes, "size of {path_text}");
    }
}

/// Every listed case has a committed case file and every case file is listed.
#[test]
fn fixture_index_cases_match_the_committed_case_folders() {
    let index_text: String =
        fs::read_to_string(fixture_root().join("index.json")).expect("fixture index is readable");
    let index: Value =
        serde_json::from_str(index_text.as_str()).expect("fixture index is valid JSON");
    let listed: &Vec<Value> = index["cases"].as_array().expect("case list is present");
    let mut expected_names: Vec<String> = Vec::new();
    for entry in listed {
        expected_names.push(entry.as_str().expect("case name is a string").to_string());
    }
    expected_names.sort();
    let cases_folder: PathBuf = fixture_root().join("cases");
    let mut found_names: Vec<String> = Vec::new();
    for entry_result in fs::read_dir(cases_folder.as_path()).expect("cases folder is readable") {
        let entry = entry_result.expect("case entry is readable");
        let name: String = entry.file_name().to_string_lossy().into_owned();
        assert!(
            entry.path().join("case.json").is_file(),
            "case folder {name} holds case.json"
        );
        found_names.push(name);
    }
    found_names.sort();
    assert_eq!(
        found_names, expected_names,
        "listed cases match case folders"
    );
}

/// The four captured operation groups each have at least one case.
#[test]
fn fixture_index_holds_every_operation_group() {
    let index_text: String =
        fs::read_to_string(fixture_root().join("index.json")).expect("fixture index is readable");
    let index: Value =
        serde_json::from_str(index_text.as_str()).expect("fixture index is valid JSON");
    let listed: &Vec<Value> = index["cases"].as_array().expect("case list is present");
    let mut operations: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for entry in listed {
        let name: &str = entry.as_str().expect("case name is a string");
        let text: String =
            fs::read_to_string(fixture_root().join("cases").join(name).join("case.json"))
                .expect("case file is readable");
        let case: Value = serde_json::from_str(text.as_str()).expect("case is valid JSON");
        operations.insert(
            case["operation"]
                .as_str()
                .expect("operation is text")
                .to_string(),
        );
    }
    for group in [
        "applyPlan",
        "undoLog",
        "formatRewrittenRust",
        "refuseDirtyTree",
        "refuseUncommittedPaths",
        "gitCommand",
        "runCheck",
    ] {
        assert!(operations.contains(group), "fixtures cover {group}");
    }
}
