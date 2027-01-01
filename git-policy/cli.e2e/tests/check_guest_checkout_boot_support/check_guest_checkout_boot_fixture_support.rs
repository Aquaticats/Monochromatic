//! What:
//!  Fixture reading,
//!  path normalization and directory records for the checkout boot tests.
//! Why:
//!  Each reference case runs in its own disposable folder under the crate
//!  target and compares normalized paths and files.

use git_policy_cli_container_tests::guest_options_recipe_step::guest_recipe_path;
use serde_json::{
    Map,
    Value,
};
use std::fs;
use std::os::unix::fs::PermissionsExt;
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
        .join("fixtures/guest-checkout-boot")
        .join(name);
    let text: String = fs::read_to_string(path.as_path()).expect("fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is valid JSON");
}

/// Create one disposable folder under the crate's target directory.
pub fn fresh_case(prefix: &str) -> tempfile::TempDir {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("target folder exists");
    let _prefix: &str = prefix;
    return tempfile::tempdir_in(parent.as_path()).expect("case folder is created");
}

/// Materialize the `<case>` placeholder of one text.
pub fn materialize_text_value(
    text: &str,
    case_root: &Path,
) -> String {
    return text.replace("<case>", case_root.to_string_lossy().as_ref());
}

/// Replace this case's absolute root and recipe path in text.
pub fn normalize_text(
    text: &str,
    case_root: &Path,
) -> String {
    let replaced: String = text.replace(case_root.to_string_lossy().as_ref(), "<case>");
    let recipe_path: String = guest_recipe_path().to_string_lossy().into_owned();
    return replaced.replace(
        recipe_path.as_str(),
        "/step-19-capture-inert/run-fixture.ts",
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

/// Write one small placeholder tree for every wrapper snapshot entry.
pub fn tiny_package_root(case_root: &Path) -> PathBuf {
    use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;
    let root: PathBuf = case_root.join("package-source");
    for crate_entries in CRATE_ENTRIES {
        for name in crate_entries.names {
            let entry_path: PathBuf = root.join(crate_entries.crate_folder).join(name);
            let is_file: bool = name.contains('.') || *name == "build.rs";
            if let Some(parent) = entry_path.parent() {
                fs::create_dir_all(parent).expect("snapshot parent folder");
            }
            if is_file {
                fs::write(entry_path.as_path(), b"source\n").expect("snapshot file");
            } else {
                fs::create_dir_all(entry_path.as_path()).expect("snapshot folder");
                fs::write(entry_path.join("snapshot-placeholder.txt"), b"source\n")
                    .expect("snapshot placeholder file");
            }
        }
    }
    return root;
}

/// Read one directory's entries with the captured fields.
pub fn tree_of(
    directory: &Path,
    case_root: &Path,
    omit_snapshot: bool,
    include_text: bool,
) -> Value {
    if !directory.exists() {
        return object_of(vec![
            ("exists", Value::Bool(false)),
            ("entries", Value::Array(Vec::new())),
        ]);
    }
    let mut names: Vec<String> = Vec::new();
    for item in fs::read_dir(directory).expect("directory listing") {
        names.push(
            item.expect("directory entry")
                .file_name()
                .to_string_lossy()
                .into_owned(),
        );
    }
    names.sort();
    let mut entries: Vec<Value> = Vec::new();
    for name in names {
        let full: PathBuf = directory.join(name.as_str());
        let metadata = fs::symlink_metadata(full.as_path()).expect("entry metadata");
        let kind: &str = if metadata.is_dir() {
            "dir"
        } else if metadata.is_file() {
            "file"
        } else {
            "other"
        };
        let mode: String = format!("{:04o}", metadata.permissions().mode() & 0o777);
        let mut fields: Vec<(&str, Value)> = vec![
            ("name", Value::String(name.clone())),
            ("kind", Value::String(kind.to_owned())),
            ("mode", Value::String(mode)),
        ];
        if kind == "dir" && omit_snapshot && name == "snapshot" {
            fields.push(("omitted", Value::Bool(true)));
        } else if kind == "file" && include_text {
            let text: String = fs::read_to_string(full.as_path()).expect("entry text reads");
            fields.push((
                "text",
                Value::String(normalize_text(text.as_str(), case_root)),
            ));
        }
        entries.push(object_of(fields));
    }
    return object_of(vec![
        ("exists", Value::Bool(true)),
        ("entries", Value::Array(entries)),
    ]);
}
