//! What:
//!  Fixture reading,
//!  disposable folders and path normalization for the step 22 reference tests.
//! Why:
//!  Each reference case runs inside its own case folder under the crate target.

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

/// Build one JSON object from ordered fields.
pub fn object_of(fields: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (name, value) in fields {
        map.insert(name.to_owned(), value);
    }
    return Value::Object(map);
}

/// Read one fixture file as JSON.
pub fn fixture(name: &str) -> Value {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/guest-step-22")
        .join(name);
    let text: String = fs::read_to_string(path.as_path()).expect("fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is valid JSON");
}

/// Create one disposable folder under this crate's target directory.
pub fn fresh_case(prefix: &str) -> tempfile::TempDir {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("target folder exists");
    let _prefix: &str = prefix;
    return tempfile::tempdir_in(parent.as_path()).expect("case folder is created");
}

/// Replace every occurrence of a placeholder in a JSON value.
pub fn replace_value(
    value: &Value,
    from: &str,
    to: &str,
) -> Value {
    return match value {
        Value::String(text) => Value::String(text.replace(from, to)),
        Value::Array(items) => {
            let mut replaced: Vec<Value> = Vec::new();
            for item in items {
                replaced.push(replace_value(item, from, to));
            }
            Value::Array(replaced)
        }
        Value::Object(members) => {
            let mut replaced: Map<String, Value> = Map::new();
            for (key, inner) in members {
                replaced.insert(key.clone(), replace_value(inner, from, to));
            }
            Value::Object(replaced)
        }
        other => other.clone(),
    };
}

/// Materialize the `<case>` placeholder of one input value.
pub fn materialize(
    value: &Value,
    case_root: &Path,
) -> Value {
    return replace_value(value, "<case>", case_root.to_string_lossy().as_ref());
}

/// Replace this case's absolute root with the `<case>` placeholder in text.
pub fn normalize_text(
    text: &str,
    case_root: &Path,
) -> String {
    let replaced: String = text.replace(case_root.to_string_lossy().as_ref(), "<case>");
    let recipe_path: String = guest_recipe_path().to_string_lossy().into_owned();
    return replaced.replace(
        recipe_path.as_str(),
        "/step-22-capture-inert/run-fixture.ts",
    );
}

/// Read one string list from a JSON array.
pub fn string_list(value: &Value) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for item in value.as_array().expect("a string list") {
        words.push(item.as_str().expect("a string item").to_owned());
    }
    return words;
}
