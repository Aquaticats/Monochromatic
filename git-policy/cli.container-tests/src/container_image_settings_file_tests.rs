//! Sidecar tests for the captured settings-file lookup cases.

use super::*;
use serde_json::Value;
use std::path::Path;
use std::path::PathBuf;

fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/container-image");
}

fn read_fixture_json(path: &str) -> Value {
    let full_path: PathBuf = fixture_root().join(path);
    let bytes: Vec<u8> = std::fs::read(&full_path).expect("fixture file is readable");
    return serde_json::from_slice(&bytes).expect("fixture file is valid JSON");
}

fn build_directory() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&parent).expect("crate target directory can be created");
    return parent;
}

#[test]
fn settings_file_lookup_matches_the_fixture_cases() {
    let fixture: Value = read_fixture_json("containerfile/settings-file-cases.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases are a list");
    let parent: PathBuf = build_directory();
    let scratch = tempfile::tempdir_in(&parent).expect("test scratch directory is created");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let case_dir = tempfile::tempdir_in(scratch.path()).expect("case directory is created");
        let existing: &Vec<Value> = test_case["input"]["existingFiles"]
            .as_array()
            .expect("existing files are a list");
        for file_name in existing {
            let file_text: &str = file_name.as_str().expect("file name is a string");
            std::fs::write(case_dir.path().join(file_text), "{}\n")
                .expect("fixture settings file is written");
        }
        let actual: String =
            repository_settings_file_name_of(case_dir.path()).expect("fixture root is readable");
        assert_eq!(
            actual,
            test_case["output"]
                .as_str()
                .expect("expected file name is a string"),
            "{name}"
        );
    }
}

#[test]
fn settings_file_lookup_reports_a_non_directory_error() {
    let parent: PathBuf = build_directory();
    let scratch = tempfile::tempdir_in(&parent).expect("test scratch directory is created");
    let regular_file: PathBuf = scratch.path().join("not-a-directory");
    std::fs::write(&regular_file, "not a directory\n").expect("regular file is written");
    let result = repository_settings_file_name_of(&regular_file);
    assert!(
        result.is_err(),
        "a file root is not silently treated as absent"
    );
}

#[test]
fn settings_file_lookup_on_the_repository_finds_the_current_name() {
    let actual: String = repository_settings_file_name().expect("the repository root is readable");
    assert_eq!(actual, CURRENT_SETTINGS_FILE);
}
