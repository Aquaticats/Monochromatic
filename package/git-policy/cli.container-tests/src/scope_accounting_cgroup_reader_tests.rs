//! Sidecar tests for captured scope paths,
//! accounting trees and the reader.

use super::*;
use crate::scope_accounting_cgroup_path::{
    CheckScopeCgroupPathInput,
    check_scope_cgroup_path,
};
use crate::scope_accounting_file_error_codes::error_code_name;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// A fixture cgroup path placeholder used in captured records.
const CGROUP_PLACEHOLDER: &str = "<cgroup-path>";
/// A fixture read-time placeholder used in captured records.
const READ_AT_PLACEHOLDER: &str = "<read-at>";
/// The fixture tree for every check-scope accounting capture.
fn fixture_json(name: &str) -> Value {
    let fixture_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/scope-accounting")
        .join(name);
    let bytes: Vec<u8> = std::fs::read(&fixture_path).expect("scope fixture is readable");
    return serde_json::from_slice(&bytes).expect("scope fixture is valid JSON");
}

/// A disposable scratch parent under the package build directory.
fn build_directory() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&parent).expect("package target directory is created");
    return parent;
}

/// Create one captured cgroup tree inside a disposable directory.
fn write_tree(
    cgroup_path: &Path,
    cgroup_kind: &str,
    entries: &Vec<Value>,
) {
    if cgroup_kind == "missing" {
        return;
    }
    if cgroup_kind == "file" {
        let parent = cgroup_path.parent().expect("cgroup path has a parent");
        fs::create_dir_all(parent).expect("cgroup parent is created");
        fs::write(cgroup_path, "not a cgroup directory\n").expect("cgroup file is written");
        return;
    }
    fs::create_dir_all(cgroup_path).expect("cgroup directory is created");
    for entry in entries {
        let relative_text: &str = entry["path"].as_str().expect("entry path is a string");
        let entry_path: PathBuf = if relative_text.is_empty() {
            cgroup_path.to_path_buf()
        } else {
            cgroup_path.join(relative_text)
        };
        let kind: &str = entry["kind"].as_str().expect("entry kind is a string");
        if kind == "directory" {
            fs::create_dir_all(&entry_path).expect("entry directory is created");
        } else {
            let parent = entry_path.parent().expect("entry path has a parent");
            fs::create_dir_all(parent).expect("entry parent is created");
            let text: &str = entry["text"].as_str().expect("entry text is a string");
            fs::write(&entry_path, text).expect("entry file is written");
        }
    }
}

/// Insert one named map of counters as a JSON object.
fn counters_value(counters: &BTreeMap<String, u64>) -> Value {
    let mut object = serde_json::Map::new();
    for (name, number) in counters {
        object.insert(name.clone(), Value::from(*number));
    }
    return Value::Object(object);
}

/// Render one sample as the captured fixture's camel-case record with placeholders.
fn sample_value(sample: &ScopeAccountingSample) -> Value {
    let mut object = serde_json::Map::new();
    object.insert(
        String::from("cgroupPath"),
        Value::String(String::from(CGROUP_PLACEHOLDER)),
    );
    object.insert(
        String::from("readAt"),
        Value::String(String::from(READ_AT_PLACEHOLDER)),
    );
    for (field_name, maybe_number) in [
        ("pidsCurrent", sample.pids_current),
        ("pidsPeak", sample.pids_peak),
        ("pidsMax", sample.pids_max),
        ("memoryCurrentBytes", sample.memory_current_bytes),
        ("memoryPeakBytes", sample.memory_peak_bytes),
        ("memoryMaxBytes", sample.memory_max_bytes),
        ("cpuQuotaMicroseconds", sample.cpu_quota_microseconds),
        ("cpuPeriodMicroseconds", sample.cpu_period_microseconds),
    ] {
        if let Some(number) = maybe_number {
            object.insert(field_name.to_string(), Value::from(number));
        }
    }
    object.insert(
        String::from("pidsEvents"),
        counters_value(&sample.pids_events),
    );
    object.insert(
        String::from("memoryEvents"),
        counters_value(&sample.memory_events),
    );
    object.insert(String::from("cpuStat"), counters_value(&sample.cpu_stat));
    return Value::Object(object);
}

/// Render one reading as the captured fixture's outcome.
fn reading_value(reading: &ScopeAccountingRead) -> Value {
    let mut object = serde_json::Map::new();
    match reading {
        ScopeAccountingRead::NotRead => {
            object.insert(
                String::from("kind"),
                Value::String(String::from("not-read")),
            );
        }
        ScopeAccountingRead::Sample(sample) => {
            object = match sample_value(sample) {
                Value::Object(found) => found,
                _ => serde_json::Map::new(),
            };
        }
    }
    return Value::Object(object);
}

/// Read one optional whole-number field from a captured sample record.
fn optional_u64(
    value: &Value,
    field_name: &str,
) -> Option<u64> {
    return value.get(field_name).and_then(Value::as_u64);
}

/// Read one captured counter map from a sample record.
fn counters_from_record(
    value: &Value,
    field_name: &str,
) -> BTreeMap<String, u64> {
    let mut counters: BTreeMap<String, u64> = BTreeMap::new();
    let object = match value.get(field_name).and_then(Value::as_object) {
        Some(found) => found,
        None => return counters,
    };
    for (name, counter_value) in object {
        if let Some(number) = counter_value.as_u64() {
            counters.insert(name.clone(), number);
        }
    }
    return counters;
}

/// Convert one captured sample record into the sample type.
fn sample_from_record(value: &Value) -> ScopeAccountingSample {
    return ScopeAccountingSample {
        cgroup_path: PathBuf::from(CGROUP_PLACEHOLDER),
        read_at: String::from(READ_AT_PLACEHOLDER),
        pids_current: optional_u64(value, "pidsCurrent"),
        pids_peak: optional_u64(value, "pidsPeak"),
        pids_max: optional_u64(value, "pidsMax"),
        pids_events: counters_from_record(value, "pidsEvents"),
        memory_current_bytes: optional_u64(value, "memoryCurrentBytes"),
        memory_peak_bytes: optional_u64(value, "memoryPeakBytes"),
        memory_max_bytes: optional_u64(value, "memoryMaxBytes"),
        memory_events: counters_from_record(value, "memoryEvents"),
        cpu_quota_microseconds: optional_u64(value, "cpuQuotaMicroseconds"),
        cpu_period_microseconds: optional_u64(value, "cpuPeriodMicroseconds"),
        cpu_stat: counters_from_record(value, "cpuStat"),
    };
}

/// Convert one captured replacement input into a reading.
fn replaces_from_record(value: &Value) -> ScopeAccountingRead {
    if value.as_str() == Some("not-read") || value.as_str() == Some("default") {
        return ScopeAccountingRead::NotRead;
    }
    return ScopeAccountingRead::Sample(Box::new(sample_from_record(value)));
}

#[test]
fn check_scope_cgroup_path_matches_the_captured_cases() {
    let fixture: Value = fixture_json("paths.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("path cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let input: &Value = &test_case["input"];
        let scope_name: &str = input["name"].as_str().expect("scope name is a string");
        let root_text: Option<&str> = input["root"].as_str();
        let root_path: Option<&Path> = root_text.map(Path::new);
        let user_id: Option<u32> = input["userId"]
            .as_u64()
            .and_then(|number| return u32::try_from(number).ok());
        let actual: PathBuf = check_scope_cgroup_path(CheckScopeCgroupPathInput {
            name: scope_name,
            root: root_path,
            user_id,
        });
        let expected: &str = test_case["output"]
            .as_str()
            .expect("path output is a string");
        assert_eq!(actual, PathBuf::from(expected), "{name}");
    }
}

#[test]
fn read_scope_accounting_matches_every_captured_case() {
    let fixture: Value = fixture_json("accounting.json");
    let cases: &Vec<Value> = fixture["cases"]
        .as_array()
        .expect("accounting cases are a list");
    let parent: PathBuf = build_directory();
    let scratch = tempfile::tempdir_in(&parent).expect("scratch directory is created");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let input: &Value = &test_case["input"];
        let case_dir = tempfile::tempdir_in(scratch.path()).expect("case directory is created");
        let cgroup_path: PathBuf = case_dir.path().join("app.slice").join("scope.scope");
        let cgroup_kind: &str = input["cgroupKind"].as_str().unwrap_or("directory");
        let entries: &Vec<Value> = input["entries"].as_array().expect("entries are a list");
        write_tree(&cgroup_path, cgroup_kind, entries);
        let replaces: ScopeAccountingRead = replaces_from_record(&input["replaces"]);
        let actual_read = read_scope_accounting(&cgroup_path, &replaces);
        let outcome: &Value = &test_case["outcome"];
        let expected_ok: bool = outcome["ok"].as_bool().expect("ok is a boolean");
        if expected_ok {
            let reading = actual_read.expect("captured accepted reading succeeds");
            let expected_reading: &Value = &outcome["read"];
            assert_eq!(&reading_value(&reading), expected_reading, "{name}");
        } else {
            let error = match actual_read {
                Ok(found) => panic!("{name}: expected rejection, got {found:?}"),
                Err(caught) => caught,
            };
            let expected_error: &Value = &outcome["error"];
            let expected_code: Option<&str> = expected_error["code"].as_str();
            assert_eq!(error_code_name(&error), expected_code, "{name}");
            assert_eq!(expected_error["name"].as_str(), Some("Error"), "{name}");
        }
    }
}
