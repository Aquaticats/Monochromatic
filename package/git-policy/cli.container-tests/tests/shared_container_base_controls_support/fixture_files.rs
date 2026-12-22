//! What:
//!  Fixture reads and disposable scratch folders for the complete base image controls.
//! Why:
//!  Every control reads the captured reference files under one fixture root
//!  and writes disposable mirrors under the package target directory.

/// Import filesystem helpers for fixture and scratch paths.
use std::fs;
/// Import path types for fixture locations.
use std::path::{
    Path,
    PathBuf,
};

/// Import JSON values for fixture documents.
use serde_json::Value;
/// Import the temporary directory owner for disposable mirrors.
use tempfile::{
    Builder,
    TempDir,
};

/// Absolute path of the complete base image control fixtures.
pub fn fixture_root() -> PathBuf {
    // The manifest directory is package/git-policy/cli.container-tests.
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/complete-base-image-controls");
}

/// Read one fixture file as bytes.
pub fn read_fixture_bytes(path: &str) -> Vec<u8> {
    return fs::read(fixture_root().join(path)).expect("complete base control fixture is readable");
}

/// Read one fixture file as UTF-8 text.
pub fn read_fixture_text(path: &str) -> String {
    return fs::read_to_string(fixture_root().join(path))
        .expect("complete base control fixture text is readable");
}

/// Read one fixture file as JSON.
pub fn read_fixture_json(path: &str) -> Value {
    let bytes: Vec<u8> = read_fixture_bytes(path);
    return serde_json::from_slice(bytes.as_slice())
        .expect("complete base control fixture is valid JSON");
}

/// Read one text fixture from elsewhere under the package fixtures directory.
pub fn read_other_fixture_text(relative: &str) -> String {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(relative);
    return fs::read_to_string(path.as_path()).expect("existing fixture text is readable");
}

/// Read one JSON fixture from elsewhere under the package fixtures directory.
pub fn read_other_fixture_json(relative: &str) -> Value {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(relative);
    let bytes: Vec<u8> = fs::read(path.as_path()).expect("existing fixture is readable");
    return serde_json::from_slice(bytes.as_slice()).expect("existing fixture is valid JSON");
}

/// Read a JSON array of strings as owned strings.
pub fn string_list(value: &Value) -> Vec<String> {
    return value
        .as_array()
        .expect("fixture value is a list")
        .iter()
        .map(|entry| return entry.as_str().expect("list entry is a string").to_owned())
        .collect();
}

/// Make one disposable scratch folder under the package target directory.
pub fn scratch_folder(prefix: &str) -> TempDir {
    // The shared base is inside the crate target directory, never the system temporary directory.
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/complete-base-image-controls-tests");
    fs::create_dir_all(base.as_path()).expect("complete base control scratch base is made");
    let safe_prefix: String = prefix.replace('/', "-");
    return Builder::new()
        .prefix(safe_prefix.as_str())
        .tempdir_in(base.as_path())
        .expect("complete base control scratch folder is made under the package target");
}
