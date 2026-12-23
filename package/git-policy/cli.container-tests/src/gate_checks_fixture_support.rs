//! What:
//!  Shared readers and disposable scratch folders for the gate checks fixture tests.
//! Why:
//!  Every captured fixture test reads the same corpus under `fixtures/gate-checks`,
//!  compares the same JSON shapes and creates scratch folders under the build directory,
//!  never under the system temporary directory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // readFile(join(fixtureDir, name), 'utf8')
//! ```

/// Import filesystem helpers for reading fixture text and making scratch roots.
use std::fs;
/// Import path types for fixture and scratch paths.
use std::path::{
    Path,
    PathBuf,
};

/// Import JSON values for fixture documents.
use serde_json::Value;
/// Import temporary directories created under a build directory.
use tempfile::TempDir;

/// Absolute path of the gate-checks fixture folder.
pub(crate) fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/gate-checks");
}

/// Read one committed fixture file as bytes.
pub(crate) fn read_fixture(name: &str) -> Vec<u8> {
    let path: PathBuf = fixture_root().join(name);
    return fs::read(path).expect("fixture file is readable");
}

/// Read one committed fixture file as UTF-8 text.
pub(crate) fn read_fixture_text(name: &str) -> String {
    let path: PathBuf = fixture_root().join(name);
    return fs::read_to_string(path).expect("fixture text is readable");
}

/// Read one committed fixture JSON document.
pub(crate) fn read_fixture_json(name: &str) -> Value {
    let bytes: Vec<u8> = read_fixture(name);
    return serde_json::from_slice(bytes.as_slice()).expect("fixture file is valid JSON");
}

/// Read a JSON array of strings into an owned vector.
pub(crate) fn string_list(value: &Value) -> Vec<String> {
    let entries: &Vec<Value> = value.as_array().expect("value is a list");
    let mut words: Vec<String> = Vec::new();
    for entry in entries {
        words.push(entry.as_str().expect("list item is a string").to_string());
    }
    return words;
}

/// Make one disposable scratch folder under the crate's build directory.
pub(crate) fn scratch_case(prefix: &str) -> TempDir {
    let executable: PathBuf = std::env::current_exe().expect("the test executable path");
    let target: PathBuf = executable
        .ancestors()
        .nth(3)
        .expect("the build directory above the test executable")
        .to_path_buf();
    let base: PathBuf = target.join("gate-checks-fixture-tests");
    fs::create_dir_all(base.as_path()).expect("fixture scratch base exists");
    let safe_prefix: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(safe_prefix.as_str())
        .tempdir_in(base.as_path())
        .expect("fixture scratch directory is made under the package target");
}

/// Sidecar tests for the gate checks fixture support.
#[cfg(test)]
#[path = "gate_checks_fixture_support_tests.rs"]
mod tests;
