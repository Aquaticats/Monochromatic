//! What:
//!  Checks the committed source-move allow-list corpus index against the files it names.
//! Why:
//!  The reference corpus is the durable proof oracle,
//!  so its case list,
//!  revision and digest must match the committed bytes.

/// Import the image digest helper for fixture integrity.
use git_policy_cli_container_tests::container_image_sha256::sha256_hex;
/// Import JSON values for the index.
use serde_json::Value;
/// Import filesystem reading for the index and fixture.
use std::fs;
/// Import paths for the fixture root.
use std::path::Path;
use std::path::PathBuf;

/// The root holding the committed source-move allow-list fixtures.
fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/source-move-allowlist");
}

/// The committed index lists the same case names and revision as the corpus.
#[test]
fn source_move_allowlist_corpus_index_names_every_captured_case() {
    let index_text: String = fs::read_to_string(fixture_root().join("index.json"))
        .expect("fixture index is readable");
    let index: Value = serde_json::from_str(&index_text).expect("fixture index is valid JSON");
    let corpus_text: String = fs::read_to_string(fixture_root().join("cases.json"))
        .expect("fixture corpus is readable");
    let corpus: Value = serde_json::from_str(&corpus_text).expect("fixture corpus is valid JSON");
    let mut indexed: Vec<String> = Vec::new();
    for entry in index["cases"].as_array().expect("indexed cases are a list") {
        indexed.push(
            entry
                .as_str()
                .expect("indexed case name is a string")
                .to_string(),
        );
    }
    let mut captured: Vec<String> = Vec::new();
    for case in corpus["cases"].as_array().expect("corpus cases are a list") {
        captured.push(
            case["name"]
                .as_str()
                .expect("case name is a string")
                .to_string(),
        );
    }
    assert_eq!(indexed, captured);
    assert_eq!(
        index["captureRevision"]
            .as_str()
            .expect("capture revision is a string"),
        corpus["sourceCommit"]
            .as_str()
            .expect("source commit is a string")
    );
}

/// The committed index digest matches the committed cases file.
#[test]
fn source_move_allowlist_corpus_index_digest_matches_the_committed_cases() {
    let index_text: String = fs::read_to_string(fixture_root().join("index.json"))
        .expect("fixture index is readable");
    let index: Value = serde_json::from_str(&index_text).expect("fixture index is valid JSON");
    let fixtures: &Vec<Value> = index["fixtures"]
        .as_array()
        .expect("fixture list is present");
    for item in fixtures {
        let path_text: &str = item["path"]
            .as_str()
            .expect("fixture path is a string");
        let expected_sha: &str = item["sha256"]
            .as_str()
            .expect("fixture digest is a string");
        let expected_bytes: u64 = item["bytes"]
            .as_u64()
            .expect("fixture size is a number");
        let content: Vec<u8> = fs::read(fixture_root().join(path_text))
            .expect("fixture file is readable");
        assert_eq!(sha256_hex(&content), expected_sha, "digest of {path_text}");
        assert_eq!(content.len() as u64, expected_bytes, "size of {path_text}");
    }
}
