//! Shared readers and disposable fixture helpers for the machine preparation corpus.

use git_policy_cli_container_tests::rented_commit_source::RentedFetchedCommit;
use serde_json::Map;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use tempfile::TempDir;

/// The committed fixture directory.
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/machine-preparation");
}

/// Read one fixture file as JSON.
pub fn load_fixture(name: &str) -> Value {
    let path: PathBuf = fixture_root().join(name);
    let text: String = fs::read_to_string(path.as_path()).expect("fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is valid JSON");
}

/// Read one string field from an object.
pub fn field<'a>(
    value: &'a Value,
    key: &str,
) -> &'a str {
    return value[key]
        .as_str()
        .unwrap_or_else(|| panic!("field {key} is a string"));
}

/// Read one string list from a JSON array.
pub fn string_list(value: &Value) -> Vec<String> {
    let mut strings: Vec<String> = Vec::new();
    for item in value.as_array().expect("value is a string list") {
        strings.push(item.as_str().expect("list item is a string").to_owned());
    }
    return strings;
}

/// Build an object from ordered key-value pairs.
pub fn object_value(entries: Vec<(&str, Value)>) -> Value {
    let mut members: Map<String, Value> = Map::new();
    for (key, value) in entries {
        members.insert(key.to_owned(), value);
    }
    return Value::Object(members);
}

/// Build a JSON array of strings.
pub fn string_array(values: &[String]) -> Value {
    let mut items: Vec<Value> = Vec::new();
    for value in values {
        items.push(Value::String(value.clone()));
    }
    return Value::Array(items);
}

/// Build the fetched-commit record from fixture input when present.
pub fn fetched_commit_from(input: &Value) -> Option<RentedFetchedCommit> {
    let object = input.get("fetchedCommit")?;
    if object.is_null() {
        return None;
    }
    return Some(RentedFetchedCommit {
        commit: field(object, "commit").to_owned(),
        remote_url: field(object, "remoteUrl").to_owned(),
    });
}

/// Make a disposable fixture folder under the package target directory.
pub fn case_dir(prefix: &str) -> TempDir {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("target directory exists");
    let scratch_base: PathBuf = parent.join("remote-prepare-fixture-tests");
    fs::create_dir_all(scratch_base.as_path()).expect("fixture base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(scratch_base)
        .expect("disposable fixture folder");
}

/// The repository root above the container-tests crate.
pub fn repository_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("crate sits three folders below repository root")
        .to_path_buf();
}
