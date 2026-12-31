//! Sidecar tests for the captured stand-in Cargo resolution cases.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::sidecar_locks_cargo::read_resolution_with_program;
use git_policy_cli_container_tests::sidecar_locks_types::Resolution;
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

fn normalize_value(
    value: &Value,
    root: &str,
) -> Value {
    match value {
        Value::String(text) => {
            return Value::from(text.replace(root, "<fixture>"));
        }
        Value::Array(items) => {
            let mut normalized: Vec<Value> = Vec::new();
            for item in items {
                normalized.push(normalize_value(item, root));
            }
            return Value::Array(normalized);
        }
        Value::Object(members) => {
            let mut normalized = serde_json::Map::new();
            for (key, item) in members {
                normalized.insert(key.clone(), normalize_value(item, root));
            }
            return Value::Object(normalized);
        }
        _ => {
            return value.clone();
        }
    }
}

fn write_standin_cargo(
    folder: &Path,
    outcome: &Value,
) -> PathBuf {
    let program = folder.join("cargo");
    let text = serde_json::to_vec(outcome).expect("serialize the recorded output");
    std::fs::write(folder.join("outcome.json"), text).expect("write the outcome");
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_respond_to_cargo_probe"), &program)
        .expect("point this case at the Rust stand-in");
    return program;
}

fn expected_error(case: &Value) -> (&str, &str) {
    let Some(error) = case.get("expected").and_then(|expected| -> Option<&Value> {
        return expected.get("error");
    }) else {
        panic!("fixture case expects an error");
    };
    let name: &str = error
        .get("name")
        .and_then(Value::as_str)
        .expect("error name");
    let message: &str = error
        .get("message")
        .and_then(Value::as_str)
        .expect("error message");
    return (name, message);
}

#[test]
fn read_resolution_matches_captured_standin_outcomes_and_invocations() {
    let fixture: Value = read_fixture_json("read-resolution-cases.json");
    let Some(cases) = fixture.get("cases").and_then(Value::as_array) else {
        panic!("fixture holds a cases array");
    };
    let target: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&target).expect("target folder exists");
    let scratch = tempfile::tempdir_in(&target).expect("scratch folder is created");
    let root_text: String = scratch.path().to_string_lossy().into_owned();
    let mut seen: usize = 0;
    for case in cases {
        seen += 1;
        let id: &str = case.get("id").and_then(Value::as_str).expect("case id");
        let input = case.get("input").expect("case input");
        let as_dependency: bool = input
            .get("asDependency")
            .and_then(Value::as_bool)
            .expect("asDependency flag");
        let cwd: PathBuf = scratch.path().join("standin/cwd");
        std::fs::create_dir_all(&cwd).expect("stand-in cwd exists");
        let program_dir = scratch.path().join(format!("{id}.bin"));
        let invocation_path = program_dir.join("invocation.json");
        let outcome = input.get("outcome").expect("case outcome");
        let start_failure: bool = outcome
            .get("startFailure")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let script_path: PathBuf = if start_failure {
            scratch.path().join("missing-cargo")
        } else {
            std::fs::create_dir_all(&program_dir).expect("program folder exists");
            write_standin_cargo(program_dir.as_path(), outcome)
        };
        let result =
            read_resolution_with_program(cwd.as_path(), as_dependency, script_path.as_path());
        let expected = case.get("expected").expect("case expected");
        if let Some(expected_value) = expected.get("value") {
            match result {
                Ok(resolution) => {
                    let actual: Resolution = resolution;
                    assert_eq!(
                        serde_json::to_value(&actual).expect("resolution serializes"),
                        *expected_value,
                        "{id}"
                    );
                }
                Err(error) => {
                    panic!("case {id} expected a value, got error {error}");
                }
            }
        } else {
            let (expected_name, expected_message) = expected_error(case);
            match result {
                Ok(_) => {
                    panic!("case {id} expected refusal {expected_name}");
                }
                Err(error) => {
                    assert_eq!(error.name(), expected_name, "{id}");
                    if expected_message != "<JSON.parse error>" {
                        assert_eq!(error.to_string(), expected_message, "{id}");
                    }
                }
            }
        }
        if let Some(expected_invocation) = expected.get("invocation") {
            let raw: String =
                std::fs::read_to_string(&invocation_path).expect("invocation record exists");
            let actual_invocation: Value =
                serde_json::from_str(&raw).expect("invocation record is JSON");
            assert_eq!(
                normalize_value(&actual_invocation, root_text.as_str()),
                *expected_invocation,
                "{id}"
            );
        }
    }
    assert!(seen > 0, "captured resolution cases ran");
}
