//! Shared fixture and scratch helpers for the gate manifest reference tests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shared helpers of the gate manifest fixture tests
//! ```

mod gate_manifest_fixture_files;

pub use gate_manifest_fixture_files::apply_setup;
pub use gate_manifest_fixture_files::manifest_from_value;
pub use gate_manifest_fixture_files::manifest_to_value;
pub use gate_manifest_fixture_files::tree_rows;

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

use serde_json::Map;
use serde_json::Value;
use tempfile::TempDir;

use git_policy_cli_container_tests::gate_manifest::GateContainerRole;
use git_policy_cli_container_tests::gate_verdict_error::NativeGateError;

/// Path of the gate manifest fixture directory.
pub fn fixture_directory() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/gate-manifest");
}

/// Reads one committed fixture JSON file.
pub fn read_fixture(name: &str) -> Value {
    let path: PathBuf = fixture_directory().join(name);
    let text: String = fs::read_to_string(path).expect("fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is JSON");
}

/// Returns the cases array of one fixture.
pub fn cases(fixture: &Value) -> &[Value] {
    return fixture["cases"]
        .as_array()
        .expect("fixture has a cases array")
        .as_slice();
}

/// Makes one disposable case directory below the package build directory.
pub fn scratch(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("gate-manifest-fixture-tests");
    fs::create_dir_all(base.as_path()).expect("fixture scratch base exists");
    let safe_prefix: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(safe_prefix.as_str())
        .tempdir_in(base.as_path())
        .expect("fixture scratch directory is made under the package target");
}

/// The absolute path text of one disposable case directory.
pub fn root_text(base: &Path) -> String {
    return base.to_string_lossy().into_owned();
}

/// Resolves a fixture path,
/// replacing `<root>` and joining relative paths.
pub fn token_path(
    base: &Path,
    raw: &str,
) -> String {
    if raw.is_empty() {
        return String::new();
    }
    let root: String = root_text(base);
    if let Some(rest) = raw.strip_prefix("<root>") {
        return format!("{root}{rest}");
    }
    if raw.starts_with('/') {
        return raw.to_string();
    }
    let joined: PathBuf = base.join(raw);
    return joined.to_string_lossy().into_owned();
}

/// Replaces only `<root>` in an input string,
/// keeping relative paths relative.
pub fn path_input_text(
    base: &Path,
    raw: &str,
) -> String {
    let root: String = root_text(base);
    return raw.replace("<root>", root.as_str());
}

/// Replaces every `<root>` token in a value with one root text.
pub fn replace_root_token(
    value: &Value,
    root: &str,
) -> Value {
    if let Some(text) = value.as_str() {
        return Value::String(text.replace("<root>", root));
    }
    if let Some(items) = value.as_array() {
        let replaced: Vec<Value> = items
            .iter()
            .map(|item| return replace_root_token(item, root))
            .collect();
        return Value::Array(replaced);
    }
    if let Some(object) = value.as_object() {
        let mut replaced = Map::new();
        for (key, item) in object.iter() {
            replaced.insert(key.clone(), replace_root_token(item, root));
        }
        return Value::Object(replaced);
    }
    return value.clone();
}

/// Replaces every occurrence of the case root text in a string with `<root>`.
pub fn normalize_root_text(
    text: &str,
    base: &Path,
) -> String {
    let root: String = root_text(base);
    return text.replace(root.as_str(), "<root>");
}

/// Replaces the case root text in every string of a JSON value with `<root>`.
pub fn normalize_root_value(
    value: &Value,
    base: &Path,
) -> Value {
    let root: String = root_text(base);
    return replace_string_value(value, root.as_str(), "<root>");
}

/// Replaces one text with another inside every string of a JSON value.
fn replace_string_value(
    value: &Value,
    old: &str,
    new: &str,
) -> Value {
    if let Some(text) = value.as_str() {
        return Value::String(text.replace(old, new));
    }
    if let Some(items) = value.as_array() {
        let replaced: Vec<Value> = items
            .iter()
            .map(|item| return replace_string_value(item, old, new))
            .collect();
        return Value::Array(replaced);
    }
    if let Some(object) = value.as_object() {
        let mut replaced = Map::new();
        for (key, item) in object.iter() {
            replaced.insert(key.clone(), replace_string_value(item, old, new));
        }
        return Value::Object(replaced);
    }
    return value.clone();
}

/// Reads one string field from a fixture object.
pub fn string_field(
    value: &Value,
    name: &str,
) -> String {
    return value[name]
        .as_str()
        .expect("fixture field is text")
        .to_string();
}

/// Reads an optional string field from a fixture object.
pub fn optional_string(
    value: &Value,
    name: &str,
) -> Option<String> {
    return value[name].as_str().map(str::to_string);
}

/// Reads a string list field from a fixture object.
pub fn string_list(value: &Value) -> Vec<String> {
    let items = value.as_array().expect("fixture field is a list");
    let mut words: Vec<String> = Vec::new();
    for item in items {
        words.push(
            item.as_str()
                .expect("fixture list item is text")
                .to_string(),
        );
    }
    return words;
}

/// Builds a JSON object from ordered key and value pairs.
pub fn object_value(entries: Vec<(&str, Value)>) -> Value {
    let mut object = Map::new();
    for (key, value) in entries {
        object.insert(key.to_string(), value);
    }
    return Value::Object(object);
}

/// Reads a container role from its fixture text.
pub fn role_of(text: &str) -> GateContainerRole {
    if text == "suite" {
        return GateContainerRole::Suite;
    }
    if text == "clippy" {
        return GateContainerRole::Clippy;
    }
    panic!("unknown container role {text}");
}

/// Builds an environment map from one fixture object,
/// resolving root tokens.
pub fn environment_from_value(
    value: &Value,
    base: &Path,
) -> BTreeMap<String, String> {
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    let object = value.as_object().expect("environment is an object");
    for (key, item) in object.iter() {
        let text: &str = item.as_str().expect("environment value is text");
        environment.insert(key.clone(), path_input_text(base, text));
    }
    return environment;
}

/// Builds the fixture path error object with the runtime suffix normalized.
pub fn path_error_value(
    error: &NativeGateError,
    base: &Path,
    replace_runtime: bool,
) -> Value {
    let mut message: String = normalize_root_text(error.message(), base);
    if replace_runtime {
        let marker = "so what it is stays unknown: ";
        if let Some(index) = message.find(marker) {
            let end: usize = index + marker.len();
            message = format!("{}<runtime-error>", &message[..end]);
        }
    }
    return object_value(vec![
        ("name", Value::String(error.name().to_string())),
        ("message", Value::String(message)),
    ]);
}

/// Linux `ENOENT` errno for an absent path.
const ENOENT_ERRNO: i32 = 2;
/// Linux `EACCES` errno for a permission refusal.
const EACCES_ERRNO: i32 = 13;
/// Linux `ENOTDIR` errno for a path component that is not a directory.
const ENOTDIR_ERRNO: i32 = 20;
/// Linux `EISDIR` errno for reading a directory as a regular file.
const EISDIR_ERRNO: i32 = 21;
/// Linux `ELOOP` errno for a symbolic-link loop.
const ELOOP_ERRNO: i32 = 40;

/// Builds an operating-system error carrying one captured Node code.
pub fn io_error_from_code(code: Option<&str>) -> io::Error {
    if let Some(name) = code {
        if name == "ENOENT" {
            return io::Error::from_raw_os_error(ENOENT_ERRNO);
        }
        if name == "ENOTDIR" {
            return io::Error::from_raw_os_error(ENOTDIR_ERRNO);
        }
        if name == "EISDIR" {
            return io::Error::from_raw_os_error(EISDIR_ERRNO);
        }
        if name == "EACCES" {
            return io::Error::from_raw_os_error(EACCES_ERRNO);
        }
        if name == "ELOOP" {
            return io::Error::from_raw_os_error(ELOOP_ERRNO);
        }
        panic!("unexpected fixture error code {name}");
    }
    return io::Error::other("fixture error without a code");
}
