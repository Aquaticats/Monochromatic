//! Checks the committed source-move visibility fixture index against its files.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::container_image_sha256::sha256_hex;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// The root holding the committed source-move visibility fixtures.
fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/source-move-visibility");
}

/// The parsed fixture index.
fn fixture_index() -> Value {
    let index_text: String =
        fs::read_to_string(fixture_root().join("index.json")).expect("fixture index is readable");
    return serde_json::from_str(&index_text).expect("fixture index is valid JSON");
}

#[test]
fn fixture_index_digests_match_the_committed_files() {
    let index: Value = fixture_index();
    let fixtures: &Vec<Value> = index["fixtures"]
        .as_array()
        .expect("fixture list is present");
    for item in fixtures {
        let path_text: &str = item["path"].as_str().expect("fixture path is a string");
        let path: PathBuf = fixture_root().join(path_text);
        if let Some(symlink_target) = item.get("symlink").and_then(Value::as_str) {
            let metadata = fs::symlink_metadata(&path).expect("fixture symlink is readable");
            assert!(metadata.file_type().is_symlink(), "symlink {path_text}");
            let actual: PathBuf = fs::read_link(&path).expect("fixture symlink target is read");
            assert_eq!(
                actual.to_string_lossy(),
                symlink_target,
                "symlink target of {path_text}"
            );
            continue;
        }
        let expected_sha: &str = item["sha256"].as_str().expect("digest is a string");
        let expected_bytes: u64 = item["bytes"].as_u64().expect("size is a number");
        let content: Vec<u8> = fs::read(&path).expect("fixture file is readable");
        let actual_sha: String = sha256_hex(&content);
        assert_eq!(actual_sha, expected_sha, "digest of {path_text}");
        assert_eq!(content.len() as u64, expected_bytes, "size of {path_text}");
    }
}

#[test]
fn fixture_index_names_one_case_directory_for_each_case() {
    let index: Value = fixture_index();
    let cases: &Vec<Value> = index["cases"].as_array().expect("case list is present");
    for case in cases {
        let name: &str = case.as_str().expect("case name is a string");
        let case_file: PathBuf = fixture_root().join("cases").join(name).join("case.json");
        assert!(case_file.is_file(), "case {name} has its case file");
        let text: String = fs::read_to_string(&case_file).expect("case file is readable");
        let record: Value = serde_json::from_str(&text).expect("case file is valid JSON");
        assert_eq!(
            record["name"].as_str(),
            Some(name),
            "case {name} keeps its recorded name"
        );
        assert!(
            record["request"]["operation"].as_str().is_some(),
            "case {name} records an operation"
        );
    }
}

#[test]
fn fixture_index_records_the_capture_commit_and_sources() {
    let index: Value = fixture_index();
    let commit: &str = index["sourceCommit"]
        .as_str()
        .expect("source commit is a string");
    assert!(
        !commit.is_empty() && commit.chars().all(|one| return one.is_ascii_hexdigit()),
        "source commit is a Git hex hash"
    );
    let digest_length: usize = sha256_hex(b"").len();
    let sources: &Vec<Value> = index["sources"].as_array().expect("source list is present");
    assert!(!sources.is_empty(), "source list names captured sources");
    for source in sources {
        let path: &str = source["path"].as_str().expect("source path is a string");
        assert!(
            path.starts_with("package/git-policy/cli/bin/"),
            "source path stays in the wrapper bin folder: {path}"
        );
        let digest: &str = source["sha256"]
            .as_str()
            .expect("source digest is a string");
        assert_eq!(
            digest.len(),
            digest_length,
            "source digest is one SHA-256 text"
        );
    }
}
