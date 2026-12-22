//! Shared readers and disposable case helpers for the ZFS doctor reference tests.

/// Expose the disposable case layout and native stand-in setup.
pub mod case_setup;
/// Expose the built executable caller helper.
pub mod cli_runner;
/// Expose the call and log record readers.
pub mod records;
/// Expose the corpus case replay helpers.
pub mod replay;

use git_policy_cli_container_tests::guest_options_recipe_step::guest_recipe_path;
use serde_json::{
    Map,
    Value,
};
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// The embedded TypeScript reference corpus.
pub const CASES_JSON: &str = include_str!("../../fixtures/guest-zfs-doctor/cases.json");
/// The embedded exported constants fixture.
pub const CONSTANTS_JSON: &str = include_str!("../../fixtures/guest-zfs-doctor/constants.json");
/// The sample manifest bytes a snapshot copy must preserve.
pub const SAMPLE_MANIFEST: &str = include_str!("Cargo.toml.fixture");
/// The sample library bytes a snapshot copy must preserve.
pub const SAMPLE_LIBRARY: &str = include_str!("sample_library.rs.fixture");

pub use case_setup::{
    case_environment,
    make_owner_only_directory,
    prepare_case_directories,
    tiny_package_root,
    write_stand_in_config,
};
pub use records::{
    file_record,
    list_log_entries,
    list_tree,
    read_calls,
};

/// Parse the embedded reference corpus.
pub fn corpus() -> Value {
    return serde_json::from_str(CASES_JSON).expect("the reference corpus is valid JSON");
}

/// Borrow the case list of one corpus document.
pub fn cases(document: &Value) -> &Vec<Value> {
    return document["cases"]
        .as_array()
        .expect("the corpus holds a cases array");
}

/// Parse the embedded exported constants fixture.
pub fn constants() -> Value {
    return serde_json::from_str(CONSTANTS_JSON).expect("the constants fixture is valid JSON");
}

/// Read one required string field from a JSON object.
pub fn field<'value>(
    value: &'value Value,
    key: &str,
) -> &'value str {
    return match value[key].as_str() {
        Some(text) => text,
        None => panic!("field {key} is a string"),
    };
}

/// Read one JSON string array as owned words.
pub fn string_list(value: &Value) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for item in value.as_array().expect("value is a list") {
        words.push(item.as_str().expect("list item is a string").to_owned());
    }
    return words;
}

/// Build a JSON object from ordered field pairs.
pub fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        map.insert(key.to_owned(), value);
    }
    return Value::Object(map);
}

/// Create one disposable case folder under the crate's target folder.
pub fn fresh_case(prefix: &str) -> tempfile::TempDir {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("the target folder exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(parent.as_path())
        .expect("the disposable case folder is created");
}

/// Replace every `<case>` placeholder in one JSON value.
pub fn materialize_value(
    value: &Value,
    case_directory: &Path,
) -> Value {
    return match value {
        Value::String(text) => Value::String(
            text.replace("<case>", case_directory.to_string_lossy().as_ref()),
        ),
        Value::Array(items) => {
            let mut replaced: Vec<Value> = Vec::new();
            for item in items {
                replaced.push(materialize_value(item, case_directory));
            }
            Value::Array(replaced)
        }
        Value::Object(members) => {
            let mut replaced: Map<String, Value> = Map::new();
            for (key, inner) in members {
                replaced.insert(key.clone(), materialize_value(inner, case_directory));
            }
            Value::Object(replaced)
        }
        other => other.clone(),
    };
}

/// Replace the default log folder and case folder paths with placeholders.
pub fn normalize_text(
    text: &str,
    case_directory: &Path,
    default_log_directory: &str,
) -> String {
    let without_default: String = if default_log_directory.is_empty() {
        text.to_owned()
    } else {
        text.replace(default_log_directory, "<default-log-dir>")
    };
    let without_case: String =
        without_default.replace(case_directory.to_string_lossy().as_ref(), "<case>");
    let recipe_path: String = guest_recipe_path().to_string_lossy().into_owned();
    return without_case.replace(recipe_path.as_str(), "/step-doctor-capture-inert/run-fixture.ts");
}

/// Normalize every string leaf of one JSON value.
pub fn normalize_value(
    value: &Value,
    case_directory: &Path,
    default_log_directory: &str,
) -> Value {
    return match value {
        Value::String(text) => Value::String(normalize_text(
            text.as_str(),
            case_directory,
            default_log_directory,
        )),
        Value::Array(items) => {
            let mut normalized: Vec<Value> = Vec::new();
            for item in items {
                normalized.push(normalize_value(
                    item,
                    case_directory,
                    default_log_directory,
                ));
            }
            Value::Array(normalized)
        }
        Value::Object(members) => {
            let mut normalized: Map<String, Value> = Map::new();
            for (key, inner) in members {
                normalized.insert(
                    key.clone(),
                    normalize_value(inner, case_directory, default_log_directory),
                );
            }
            Value::Object(normalized)
        }
        other => other.clone(),
    };
}
