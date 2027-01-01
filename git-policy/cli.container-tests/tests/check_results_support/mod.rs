//! Shared fixture reading and disposable-folder helpers for the check result tests.

use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use tempfile::TempDir;

/// The directory holding the captured check result fixtures.
pub const FIXTURE_DIRECTORY: &str = "fixtures/scope-result-checks";

/// The path of one captured fixture file.
pub fn fixture_path(file_name: &str) -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(FIXTURE_DIRECTORY)
        .join(file_name);
}

/// Read one captured fixture as JSON.
pub fn read_fixture(file_name: &str) -> Value {
    let path: PathBuf = fixture_path(file_name);
    let text: String = fs::read_to_string(path.as_path()).expect("fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is valid JSON");
}

/// Create one disposable folder below the package build directory.
pub fn scratch_dir(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("check-results-fixture-tests");
    fs::create_dir_all(base.as_path()).expect("check result fixture scratch base exists");
    let safe_prefix: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(safe_prefix.as_str())
        .tempdir_in(base)
        .expect("check result fixture scratch directory is made under the package target");
}

/// Convert a JSON array of strings into an owned vector.
pub fn strings(value: &Value) -> Vec<String> {
    let entries: &Vec<Value> = value.as_array().expect("expected value is an array");
    let mut result: Vec<String> = Vec::new();
    for entry in entries {
        result.push(
            entry
                .as_str()
                .expect("expected entry is a string")
                .to_owned(),
        );
    }
    return result;
}
