//! Sidecar tests for the captured real Cargo dependency,
//! alias,
//! malformed-lock and entry-point cases.

use super::*;
use crate::sidecar_locks_cargo::read_resolution;
use crate::sidecar_locks_types::Resolution;
use serde_json::Value;
use std::path::Path;
use std::path::PathBuf;

fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/sidecar-lock-checks");
}

fn read_fixture_json(name: &str) -> Value {
    let bytes: Vec<u8> =
        std::fs::read(fixture_root().join(name)).expect("fixture file is readable");
    return serde_json::from_slice(&bytes).expect("fixture file is valid JSON");
}

fn copy_fixture_directory(
    source: &Path,
    target: &Path,
) {
    std::fs::create_dir_all(target).expect("fixture target directory exists");
    let entries = std::fs::read_dir(source).expect("fixture source directory is readable");
    for entry_result in entries {
        let entry = entry_result.expect("fixture entry is readable");
        let name: String = entry.file_name().to_string_lossy().into_owned();
        let source_path: PathBuf = entry.path();
        if entry.file_type().expect("entry type is readable").is_dir() {
            copy_fixture_directory(source_path.as_path(), target.join(&name).as_path());
            continue;
        }
        let Some(stripped) = name.strip_suffix(".fixture") else {
            panic!("committed fixture file {name} carries the .fixture suffix");
        };
        std::fs::copy(source_path.as_path(), target.join(stripped))
            .expect("fixture file is copied");
    }
}

fn normalize_text(
    text: &str,
    root: &str,
    root_after_package: &str,
) -> String {
    let mut normalized: String = text.replace(root, "<fixture>");
    if !root_after_package.is_empty() {
        normalized = normalized.replace(root_after_package, "<fixture>");
    }
    return normalized;
}

fn normalize_value(
    value: &Value,
    root: &str,
    root_after_package: &str,
) -> Value {
    match value {
        Value::String(text) => {
            return Value::from(normalize_text(text, root, root_after_package));
        }
        Value::Array(items) => {
            let mut normalized: Vec<Value> = Vec::new();
            for item in items {
                normalized.push(normalize_value(item, root, root_after_package));
            }
            return Value::Array(normalized);
        }
        Value::Object(members) => {
            let mut normalized = serde_json::Map::new();
            for (key, item) in members {
                normalized.insert(key.clone(), normalize_value(item, root, root_after_package));
            }
            return Value::Object(normalized);
        }
        _ => {
            return value.clone();
        }
    }
}

fn root_after_package(root: &str) -> String {
    let marker: &str = "/package/";
    return match root.rfind(marker) {
        Some(index) => root[index + marker.len()..].to_string(),
        None => String::new(),
    };
}

fn package_directory_from(
    template: &str,
    scratch: &Path,
) -> PathBuf {
    let root_text: String = scratch.to_string_lossy().into_owned();
    return PathBuf::from(template.replace("<fixture>", root_text.as_str()));
}

fn compare_value_case(
    id: &str,
    expected: &Value,
    result: Result<Value, SidecarLockError>,
    root: &str,
    root_after_package: &str,
) {
    if let Some(expected_value) = expected.get("value") {
        match result {
            Ok(actual) => {
                assert_eq!(
                    normalize_value(&actual, root, root_after_package),
                    *expected_value,
                    "{id}"
                );
            }
            Err(error) => {
                panic!("case {id} expected a value, got error {error}");
            }
        }
        return;
    }
    let Some(error_object) = expected.get("error") else {
        panic!("case {id} expects a value or an error");
    };
    let expected_name: &str = error_object
        .get("name")
        .and_then(Value::as_str)
        .expect("error name");
    let expected_message: &str = error_object
        .get("message")
        .and_then(Value::as_str)
        .expect("error message");
    match result {
        Ok(_) => {
            panic!("case {id} expected refusal {expected_name}");
        }
        Err(error) => {
            assert_eq!(error.name(), expected_name, "{id}");
            let actual_message: String =
                normalize_text(error.to_string().as_str(), root, root_after_package);
            assert_eq!(actual_message, expected_message, "{id}");
        }
    }
}

#[test]
fn integration_cases_match_captured_cargo_results() {
    let fixture: Value = read_fixture_json("integration-cases.json");
    let Some(cases) = fixture.get("cases").and_then(Value::as_array) else {
        panic!("fixture holds a cases array");
    };
    let target: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&target).expect("target folder exists");
    let scratch = tempfile::tempdir_in(&target).expect("scratch folder is created");
    copy_fixture_directory(
        fixture_root().join("crates").as_path(),
        scratch.path().join("crates").as_path(),
    );
    let root_text: String = scratch.path().to_string_lossy().into_owned();
    let after_package: String = root_after_package(root_text.as_str());
    let mut seen: usize = 0;
    for case in cases {
        seen += 1;
        let id: &str = case.get("id").and_then(Value::as_str).expect("case id");
        let operation: &str = case
            .get("operation")
            .and_then(Value::as_str)
            .expect("case operation");
        let input = case.get("input").expect("case input");
        let expected = case.get("expected").expect("case expected");
        match operation {
            "readResolution" => {
                let directory_template: &str = input
                    .get("directory")
                    .and_then(Value::as_str)
                    .expect("directory template");
                let as_dependency: bool = input
                    .get("asDependency")
                    .and_then(Value::as_bool)
                    .expect("asDependency flag");
                let directory: PathBuf = package_directory_from(directory_template, scratch.path());
                let result = read_resolution(directory.as_path(), as_dependency).map(
                    |resolution: Resolution| -> Value {
                        return serde_json::to_value(&resolution).expect("resolution serializes");
                    },
                );
                compare_value_case(
                    id,
                    expected,
                    result,
                    root_text.as_str(),
                    after_package.as_str(),
                );
            }
            "sidecarLockProblems" => {
                let template: &str = input
                    .get("packageDirectory")
                    .and_then(Value::as_str)
                    .expect("package directory template");
                let directory: PathBuf = package_directory_from(template, scratch.path());
                let result = sidecar_lock_problems(directory.as_path()).map(
                    |problems: Vec<SidecarLockProblem>| -> Value {
                        return serde_json::to_value(&problems).expect("problems serialize");
                    },
                );
                compare_value_case(
                    id,
                    expected,
                    result,
                    root_text.as_str(),
                    after_package.as_str(),
                );
            }
            "sidecarLocksCli" => {
                let template: &str = input
                    .get("packageDirectory")
                    .and_then(Value::as_str)
                    .expect("package directory template");
                let directory: PathBuf = package_directory_from(template, scratch.path());
                let report = sidecar_locks_report(directory.as_path()).expect("report runs");
                let mut map = serde_json::Map::new();
                map.insert(
                    "diagnostics".to_string(),
                    Value::Array(
                        report
                            .diagnostics
                            .iter()
                            .map(|line| -> Value {
                                return Value::from(line.as_str());
                            })
                            .collect(),
                    ),
                );
                map.insert("exitCode".to_string(), Value::from(report.exit_code));
                let actual: Value = Value::Object(map);
                let Some(expected_inner) =
                    expected.get("value").and_then(|value| -> Option<&Value> {
                        return value.get("value");
                    })
                else {
                    panic!("case {id} holds a nested report value");
                };
                assert_eq!(
                    normalize_value(&actual, root_text.as_str(), after_package.as_str(),),
                    *expected_inner,
                    "{id}"
                );
            }
            _ => {
                panic!("unknown integration operation {operation} in case {id}");
            }
        }
    }
    assert!(seen > 0, "captured integration cases ran");
}

#[test]
fn a_planted_stale_sidecar_lock_is_reported_as_stale_with_lock_members_advice() {
    let target: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&target).expect("target folder exists");
    let scratch = tempfile::tempdir_in(&target).expect("scratch folder is created");
    let tree_root: PathBuf = scratch.path().join("crates/stale-lock");
    copy_fixture_directory(
        fixture_root().join("crates/stale-lock").as_path(),
        tree_root.as_path(),
    );
    let package_directory: PathBuf = tree_root.join("cli");
    let report = sidecar_locks_report(package_directory.as_path()).expect("report runs");
    assert_eq!(report.exit_code, 1);
    assert_eq!(report.diagnostics.len(), 1);
    let diagnostic: &str = report.diagnostics[0].as_str();
    assert!(
        diagnostic.starts_with("cli.fuzz: its Cargo.lock no longer agrees with cli/Cargo.lock\n"),
        "{diagnostic}"
    );
    assert!(
        diagnostic.contains("because --locked was passed to prevent this"),
        "{diagnostic}"
    );
    assert!(
        diagnostic.contains(":lock.members` to record these versions"),
        "{diagnostic}"
    );
    assert!(
        !diagnostic.contains("locked packages are not all on this computer"),
        "{diagnostic}"
    );
}
