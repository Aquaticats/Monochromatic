//! Shared fixture readers,
//! outcome assertions and disposable crate copies for scanner tests.

/// Import the tooling refusal type whose recorded name and message are compared.
use crate::rust_module_error::CargoMutantsToolingError;
/// Import the scanned target module shape that is normalized for fixtures.
use crate::rust_module_target_scan::TargetModules;
/// Import serialization so scanner results become JSON fixture values.
use serde::Serialize;
/// Import the JSON object and value types for fixture assertions.
use serde_json::{
    Map,
    Value,
};
/// Import filesystem calls for reading and copying fixture files.
use std::fs;
/// Import borrowed and owned path types for fixture directories.
use std::path::{
    Path,
    PathBuf,
};

/// Path of the committed fixture directory.
pub(crate) fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/rust-module-scanner");
}

/// Read one fixture JSON file as a value.
pub(crate) fn read_fixture_json(name: &str) -> Value {
    let path: PathBuf = fixture_root().join(name);
    let bytes: Vec<u8> = fs::read(&path).expect("fixture file is readable");
    return serde_json::from_slice(&bytes).expect("fixture file is valid JSON");
}

/// Find a named case in a fixture list.
pub(crate) fn find_case<'file>(
    document: &'file Value,
    list: &str,
    name: &str,
) -> &'file Value {
    let cases: &Vec<Value> = document[list].as_array().expect("case list is an array");
    for case in cases {
        if case["name"].as_str() == Some(name) {
            return case;
        }
    }
    panic!("fixture case {name} is missing from {list}");
}

/// Case name text.
pub(crate) fn case_name(case: &Value) -> &str {
    return case["name"].as_str().expect("case name is text");
}

/// Assert a successful value equals the fixture's recorded value.
pub(crate) fn assert_value_case<T: Serialize>(
    case: &Value,
    value: &T,
) {
    let outcome: &Value = &case["outcome"];
    assert_eq!(
        outcome["ok"].as_bool(),
        Some(true),
        "case {} should be accepted",
        case_name(case)
    );
    let actual: Value = serde_json::to_value(value).expect("value serializes");
    assert_eq!(&actual, &outcome["value"], "case {}", case_name(case));
}

/// Normalize an error message as the fixture README documents.
fn normalized_message(
    message: &str,
    crate_directory: Option<&str>,
) -> String {
    let mut text: String = String::from(message);
    if let Some(directory) = crate_directory {
        text = text.replace(directory, "<crate>");
    }
    let marker: &str = " for the module scan: ";
    if let Some(at) = text.find(marker) {
        let cut: usize = at + marker.len();
        text.truncate(cut);
        text.push_str("<io error>");
    }
    return text;
}

/// Assert a rejection carries the recorded error name and normalized sentence.
pub(crate) fn assert_error_case(
    case: &Value,
    error: &CargoMutantsToolingError,
    crate_directory: Option<&str>,
) {
    let expected: &Value = &case["outcome"]["error"];
    assert_eq!(
        error.name(),
        expected["name"].as_str().expect("error name is text"),
        "case {}",
        case_name(case)
    );
    assert_eq!(
        normalized_message(&error.to_string(), crate_directory),
        expected["message"].as_str().expect("error message is text"),
        "case {}",
        case_name(case)
    );
}

/// Assert a result is either the recorded value or the recorded rejection.
pub(crate) fn assert_outcome<T: Serialize>(
    case: &Value,
    result: Result<T, CargoMutantsToolingError>,
    crate_directory: Option<&str>,
) {
    match result {
        Ok(value) => assert_value_case(case, &value),
        Err(error) => {
            assert_eq!(
                case["outcome"]["rejected"].as_bool(),
                Some(true),
                "case {} should be accepted",
                case_name(case)
            );
            assert_error_case(case, &error, crate_directory);
        }
    }
}

/// Read a string list from JSON.
pub(crate) fn string_list(value: &Value) -> Vec<String> {
    let items: &Vec<Value> = value.as_array().expect("value is an array");
    let mut result: Vec<String> = Vec::new();
    for item in items {
        result.push(item.as_str().expect("item is text").to_string());
    }
    return result;
}

/// A disposable copy of one fixture crate.
pub struct FixtureCrate {
    /// Directory whose lifetime keeps the copy alive.
    _temporary: tempfile::TempDir,
    /// Absolute path of the copied crate directory.
    pub directory: PathBuf,
}

/// Copy a fixture crate tree iteratively and rename its manifest.
pub(crate) fn copy_fixture_crate(input_crate: &str) -> FixtureCrate {
    let source: PathBuf = fixture_root().join(input_crate);
    let parent: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("target/rust-module-scanner-fixtures");
    fs::create_dir_all(&parent).expect("fixture scratch parent is created");
    let temporary = tempfile::tempdir_in(&parent).expect("fixture scratch directory is created");
    let directory: PathBuf = temporary.path().join("crate");
    let mut stack: Vec<(PathBuf, PathBuf)> = vec![(source, directory.clone())];
    while let Some((from, to)) = stack.pop() {
        fs::create_dir_all(&to).expect("fixture directory is created");
        for read_entry in fs::read_dir(&from).expect("fixture directory is readable") {
            let entry = read_entry.expect("fixture entry is readable");
            let target: PathBuf = to.join(entry.file_name());
            if entry.file_type().expect("entry type").is_dir() {
                stack.push((entry.path(), target));
            } else {
                fs::copy(entry.path(), target).expect("fixture file is copied");
            }
        }
    }
    fs::rename(
        directory.join("Cargo.toml.fixture"),
        directory.join("Cargo.toml"),
    )
    .expect("fixture manifest is renamed");
    return FixtureCrate {
        _temporary: temporary,
        directory,
    };
}

/// Path text relative to a crate directory with forward separators.
fn relative_file(
    crate_directory: &Path,
    file: &str,
) -> String {
    let relative = Path::new(file)
        .strip_prefix(crate_directory)
        .expect("scanned file lies below the crate");
    return relative.to_string_lossy().replace('\\', "/");
}

/// Convert a scanned target into the normalized fixture shape.
pub(crate) fn normalized_target_modules(
    scanned: &TargetModules,
    crate_directory: &Path,
) -> Value {
    let mut modules: Vec<Value> = Vec::new();
    for entry in &scanned.modules {
        let mut object: Map<String, Value> = Map::new();
        object.insert(
            String::from("path"),
            serde_json::to_value(&entry.path).expect("module path serializes"),
        );
        object.insert(
            String::from("file"),
            Value::String(relative_file(crate_directory, &entry.file)),
        );
        modules.push(Value::Object(object));
    }
    let mut references: Map<String, Value> = Map::new();
    for (file, names) in &scanned.references {
        let mut sorted: Vec<String> = names.iter().cloned().collect();
        sorted.sort();
        references.insert(
            relative_file(crate_directory, file),
            serde_json::to_value(sorted).expect("reference names serialize"),
        );
    }
    let mut reexports: Map<String, Value> = Map::new();
    for (item, source_modules) in &scanned.reexports {
        reexports.insert(
            item.clone(),
            serde_json::to_value(source_modules).expect("re-export sources serialize"),
        );
    }
    let mut root: Map<String, Value> = Map::new();
    root.insert(String::from("modules"), Value::Array(modules));
    root.insert(String::from("references"), Value::Object(references));
    root.insert(String::from("reexports"), Value::Object(reexports));
    return Value::Object(root);
}
