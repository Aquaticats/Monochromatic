//! What:
//!  Fixture readers and disposable scratch folders for the gate assembly controls.
//! Why:
//!  Each binary test runs the real check_wrapper executable against one isolated repository,
//!  without touching the checkout or the host.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const cases = JSON.parse(readFileSync('fixtures/gate-assembly/cases.json', 'utf8'));
//! ```

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use serde_json::Value;

/// The folder holding the committed gate assembly corpus.
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/gate-assembly");
}

/// Read one committed fixture file as bytes.
pub fn read_fixture_bytes(relative_path: &str) -> Vec<u8> {
    return fs::read(fixture_root().join(relative_path)).expect("fixture file is readable");
}

/// Read the committed cases document.
pub fn read_cases() -> Value {
    let bytes: Vec<u8> = read_fixture_bytes("cases.json");
    return serde_json::from_slice(bytes.as_slice()).expect("cases fixture is JSON");
}

/// Read the committed index document.
pub fn read_index() -> Value {
    let bytes: Vec<u8> = read_fixture_bytes("index.json");
    return serde_json::from_slice(bytes.as_slice()).expect("index fixture is JSON");
}

/// Find one named case in the cases document.
pub fn case_named<'cases>(
    cases: &'cases Value,
    name: &str,
) -> &'cases Value {
    let list: &Vec<Value> = cases["cases"].as_array().expect("cases array");
    for case in list {
        if case["name"].as_str() == Some(name) {
            return case;
        }
    }
    panic!("gate assembly case {name} exists");
}

/// Make one disposable directory under the package target folder.
pub fn scratch_dir(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("target/gate-checks-wrapper-assembly-tests");
    fs::create_dir_all(base.as_path()).expect("assembly scratch base exists");
    let safe_prefix: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(format!("{safe_prefix}-").as_str())
        .tempdir_in(base.as_path())
        .expect("assembly scratch directory is made");
}

/// Write one file,
/// creating its parent folders.
pub fn write_file(
    path: &Path,
    text: &str,
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("fixture parent folder is made");
    }
    fs::write(path, text.as_bytes()).expect("fixture file is written");
}

/// Read the recorded calls of one case as JSON values.
pub fn read_calls(root: &Path) -> Vec<Value> {
    let text: String = fs::read_to_string(root.join("calls.jsonl")).expect("call log reads");
    let mut calls: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        calls.push(serde_json::from_str(line).expect("call log line is JSON"));
    }
    return calls;
}

/// Answer the evidence directory created under one repository,
/// when any.
pub fn find_evidence(root: &Path) -> Option<(PathBuf, String)> {
    let verification: PathBuf = root.join("package/git-policy/cli/target/verification");
    if !verification.exists() {
        return None;
    }
    let mut found: Vec<(PathBuf, String)> = Vec::new();
    for entry in fs::read_dir(verification.as_path()).expect("verification folder reads") {
        let item = entry.expect("verification entry reads");
        if !item.path().is_dir() {
            continue;
        }
        let name: String = item.file_name().to_string_lossy().into_owned();
        if name.starts_with("native-") {
            found.push((item.path(), name));
        }
    }
    if found.is_empty() {
        return None;
    }
    return Some(found.remove(0));
}

/// Read every evidence file in sorted name order.
pub fn read_evidence_files(evidence_path: &Path) -> Vec<(String, String)> {
    let mut names: Vec<String> = Vec::new();
    for entry in fs::read_dir(evidence_path).expect("evidence folder reads") {
        let item = entry.expect("evidence entry reads");
        if item.path().is_file() {
            names.push(item.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    let mut files: Vec<(String, String)> = Vec::new();
    for name in names {
        let text: String = fs::read_to_string(evidence_path.join(name.as_str()))
            .expect("evidence file reads");
        files.push((name, text));
    }
    return files;
}

/// List the entries left in the package scratch base.
pub fn leftover_contexts(root: &Path) -> Vec<String> {
    let base: PathBuf = root.join("package/git-policy/cli/node_modules/.monochromatic");
    if !base.exists() {
        return Vec::new();
    }
    let mut names: Vec<String> = Vec::new();
    for entry in fs::read_dir(base.as_path()).expect("scratch base reads") {
        names.push(
            entry
                .expect("scratch entry reads")
                .file_name()
                .to_string_lossy()
                .into_owned(),
        );
    }
    names.sort();
    return names;
}
