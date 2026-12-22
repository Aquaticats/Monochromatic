//! What:
//!  Checks the committed split library code use fixture index against its files and sources.
//! Why:
//!  The index is the durable oracle list,
//!  and its digests must match every committed case and captured TypeScript source.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // assert.equal(sha256(readFile(path)), indexed.sha256);
//! ```

use git_policy_cli_container_tests::container_image_sha256::sha256_hex;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// The root holding the committed split library code use fixtures.
fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/split-library-code-uses");
}

/// Read and parse the committed fixture index.
fn index_value() -> Value {
    // The index file's text.
    let index_text: String =
        fs::read_to_string(fixture_root().join("index.json")).expect("fixture index is readable");
    return serde_json::from_str(index_text.as_str()).expect("fixture index is valid JSON");
}

#[test]
fn split_library_code_uses_fixture_index_names_every_case_file() {
    // The parsed index document.
    let index: Value = index_value();
    // The case names the index lists.
    let cases: &Vec<Value> = index["cases"].as_array().expect("case list is present");
    // The listed case names in order.
    let mut listed: Vec<String> = Vec::new();
    for case in cases {
        let name: &str = case.as_str().expect("case name is a string");
        listed.push(name.to_string());
        assert!(
            fixture_root()
                .join("cases")
                .join(format!("{name}.json"))
                .is_file(),
            "case {name} has its case file"
        );
    }
    // The case files found on disk.
    let mut found: Vec<String> = Vec::new();
    let entries = fs::read_dir(fixture_root().join("cases")).expect("case folder is readable");
    for entry_result in entries {
        let entry = entry_result.expect("case entry is readable");
        // The case file's name without its JSON ending.
        let name: String = entry
            .file_name()
            .to_string_lossy()
            .trim_end_matches(".json")
            .to_string();
        found.push(name);
    }
    listed.sort();
    found.sort();
    assert_eq!(listed, found, "index names every case file once");
}

#[test]
fn split_library_code_uses_fixture_index_digests_match_committed_case_files() {
    // The parsed index document.
    let index: Value = index_value();
    // The file records the index carries.
    let fixtures: &Vec<Value> = index["fixtures"]
        .as_array()
        .expect("fixture list is present");
    assert!(!fixtures.is_empty(), "fixture list holds files");
    for item in fixtures {
        // The fixture path under the fixture root.
        let path_text: &str = item["path"].as_str().expect("fixture path is a string");
        // The digest and size the index recorded.
        let expected_sha: &str = item["sha256"].as_str().expect("digest is a string");
        let expected_bytes: u64 = item["bytes"].as_u64().expect("size is a number");
        // The committed fixture bytes.
        let content: Vec<u8> =
            fs::read(fixture_root().join(path_text)).expect("fixture file is readable");
        let actual_sha: String = sha256_hex(&content);
        assert_eq!(actual_sha, expected_sha, "digest of {path_text}");
        assert_eq!(content.len() as u64, expected_bytes, "size of {path_text}");
    }
}

#[test]
fn split_library_code_uses_fixture_index_digests_match_captured_sources() {
    // The parsed index document.
    let index: Value = index_value();
    // The repository root three folders above the package.
    let repository: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    // The captured source records.
    let sources: &Vec<Value> = index["sources"].as_array().expect("source list is present");
    assert!(!sources.is_empty(), "source list holds files");
    for item in sources {
        // The source path from the repository root.
        let path_text: &str = item["path"].as_str().expect("source path is a string");
        // The digest and size the index recorded.
        let expected_sha: &str = item["sha256"].as_str().expect("digest is a string");
        let expected_bytes: u64 = item["bytes"].as_u64().expect("size is a number");
        // The live source bytes at the captured revision.
        let content: Vec<u8> =
            fs::read(repository.join(path_text)).expect("captured source file is readable");
        let actual_sha: String = sha256_hex(&content);
        assert_eq!(actual_sha, expected_sha, "digest of {path_text}");
        assert_eq!(content.len() as u64, expected_bytes, "size of {path_text}");
    }
}
