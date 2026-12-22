//! Sidecar tests for the captured refusal-line and Cargo argument cases.

use super::*;
use serde_json::Value;
use std::path::Path;
use std::path::PathBuf;

fn fixture_path(name: &str) -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/sidecar-lock-checks")
        .join(name);
}

fn read_fixture_json(name: &str) -> Value {
    let bytes: Vec<u8> = std::fs::read(fixture_path(name)).expect("fixture file is readable");
    return serde_json::from_slice(&bytes).expect("fixture file is valid JSON");
}

#[test]
fn refusal_line_matches_the_captured_cases() {
    let fixture: Value = read_fixture_json("pure-cases.json");
    let Some(cases) = fixture.get("cases").and_then(Value::as_array) else {
        panic!("fixture holds a cases array");
    };
    let mut seen: usize = 0;
    for case in cases {
        if case.get("operation").and_then(Value::as_str) != Some("refusalLine") {
            continue;
        }
        seen += 1;
        let stderr: &str = case
            .get("input")
            .and_then(|input| -> Option<&Value> {
                return input.get("stderr");
            })
            .and_then(Value::as_str)
            .expect("refusal case holds stderr");
        let expected: &str = case
            .get("expected")
            .and_then(|expected| -> Option<&Value> {
                return expected.get("value");
            })
            .and_then(Value::as_str)
            .expect("refusal case holds expected text");
        let id: &str = case.get("id").and_then(Value::as_str).expect("case id");
        assert_eq!(refusal_line(stderr), expected, "{id}");
    }
    assert!(seen > 0, "captured refusal cases ran");
}

#[test]
fn resolution_arguments_match_metadata_and_dependency_tree_commands() {
    let directory: &Path = Path::new("/work/package/git-policy/cli");
    let mut expected_metadata: Vec<String> = vec![
        "metadata".to_string(),
        "--format-version".to_string(),
        "1".to_string(),
        "--locked".to_string(),
        "--offline".to_string(),
        "--manifest-path".to_string(),
        "/work/package/git-policy/cli/Cargo.toml".to_string(),
    ];
    assert_eq!(resolution_arguments(directory, false), expected_metadata);
    expected_metadata = vec![
        "tree".to_string(),
        "--edges".to_string(),
        "normal,build".to_string(),
        "--target".to_string(),
        "all".to_string(),
        "--prefix".to_string(),
        "none".to_string(),
        "--format".to_string(),
        "{p}".to_string(),
        "--color".to_string(),
        "never".to_string(),
        "--locked".to_string(),
        "--offline".to_string(),
        "--manifest-path".to_string(),
        "/work/package/git-policy/cli/Cargo.toml".to_string(),
    ];
    assert_eq!(resolution_arguments(directory, true), expected_metadata);
}

#[test]
fn a_missing_cargo_program_is_a_start_refusal_for_both_queries() {
    let target: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&target).expect("target folder exists");
    let scratch = tempfile::tempdir_in(&target).expect("scratch folder is created");
    let missing: PathBuf = scratch.path().join("missing-cargo-program");
    for (as_dependency, step) in [(false, "cargo metadata"), (true, "cargo tree")] {
        match read_resolution_with_program(scratch.path(), as_dependency, missing.as_path()) {
            Ok(_) => {
                panic!("missing Cargo program is refused");
            }
            Err(error) => {
                assert_eq!(error.name(), "NativeVerificationError");
                assert_eq!(
                    error.to_string(),
                    format!("{step} could not start or its output could not be read.")
                );
            }
        }
    }
}
