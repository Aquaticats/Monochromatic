//! What:
//!  Materializing fixture trees and recording their exact contents after an operation.
//! Why:
//!  The captured expected files list every folder,
//!  file byte and symlink target.
//!  The disposable folder sits under the package target directory,
//!  never `/tmp`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // mkdir(folder, { recursive: true }); writeFile(file, text); symlink(target, link);
//! ```

/// Import JSON values and object maps for captured records.
use serde_json::{
    Map,
    Value,
};
/// Import filesystem helpers.
use std::fs;
/// Import Unix symlink creation and reading.
use std::os::unix::fs::symlink;
/// Import paths for fixture and disposable folders.
use std::path::{
    Path,
    PathBuf,
};

/// Build one JSON object from its key and value pairs without an unwrapping macro.
pub fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

/// Convert one text list into a JSON string array.
pub fn string_array(items: &[String]) -> Value {
    let mut values: Vec<Value> = Vec::new();
    for item in items {
        values.push(Value::String(item.clone()));
    }
    return Value::Array(values);
}

/// Read one string field of a JSON object.
pub fn string_field<'a>(
    value: &'a Value,
    name: &str,
) -> &'a str {
    return value[name].as_str().expect("captured field is a string");
}

/// Read one JSON array field.
pub fn array_field<'a>(
    value: &'a Value,
    name: &str,
) -> &'a Vec<Value> {
    return value[name].as_array().expect("captured field is an array");
}

/// Create the disposable parent folder under the package target directory.
pub fn scratch_parent() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("target directory exists");
    return parent;
}

/// Materialize a captured tree object into one disposable root.
pub fn materialize_tree(
    root: &Path,
    tree: &Value,
) {
    fs::create_dir_all(root).expect("case root is created");
    if let Some(dirs) = tree["dirs"].as_array() {
        for entry in dirs {
            let relative: &str = entry.as_str().expect("directory entry is text");
            fs::create_dir_all(root.join(relative)).expect("fixture directory is created");
        }
    }
    if let Some(files) = tree["files"].as_object() {
        for (relative, content) in files {
            let full: PathBuf = root.join(relative);
            if let Some(parent) = full.parent() {
                fs::create_dir_all(parent).expect("fixture file parent exists");
            }
            let text: &str = content.as_str().expect("fixture file text is text");
            fs::write(full, text).expect("fixture file is written");
        }
    }
    if let Some(links) = tree["links"].as_object() {
        for (relative, target) in links {
            let full: PathBuf = root.join(relative);
            if let Some(parent) = full.parent() {
                fs::create_dir_all(parent).expect("fixture link parent exists");
            }
            let spelling: &str = target.as_str().expect("fixture link target is text");
            symlink(spelling, full).expect("fixture link is created");
        }
    }
}

/// Collect one folder's entries recursively into sorted records.
fn walk_tree(
    root: &Path,
    current: &Path,
    dirs: &mut Vec<String>,
    files: &mut std::collections::BTreeMap<String, String>,
    links: &mut std::collections::BTreeMap<String, String>,
) {
    let entries = fs::read_dir(current).expect("fixture directory is readable");
    let mut names: Vec<String> = Vec::new();
    for entry_result in entries {
        let entry = entry_result.expect("fixture entry is readable");
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    for name in names {
        let full: PathBuf = current.join(name.as_str());
        let relative: String = full
            .strip_prefix(root)
            .expect("entry stands under the case root")
            .to_string_lossy()
            .into_owned();
        let metadata = fs::symlink_metadata(full.as_path()).expect("entry metadata is readable");
        if metadata.file_type().is_symlink() {
            let target: String = fs::read_link(full.as_path())
                .expect("fixture link is readable")
                .to_string_lossy()
                .into_owned();
            links.insert(relative, target);
        } else if metadata.is_dir() {
            dirs.push(relative);
            walk_tree(root, full.as_path(), dirs, files, links);
        } else if metadata.is_file() {
            let bytes: Vec<u8> = fs::read(full.as_path()).expect("fixture file is readable");
            files.insert(
                relative,
                String::from_utf8_lossy(bytes.as_slice()).into_owned(),
            );
        }
    }
}

/// Snapshot one disposable tree as the captured `{ dirs, files, links }` record.
pub fn snapshot_tree(root: &Path) -> Value {
    let mut dirs: Vec<String> = Vec::new();
    let mut files: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    let mut links: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    walk_tree(root, root, &mut dirs, &mut files, &mut links);
    dirs.sort();
    let mut file_map: Map<String, Value> = Map::new();
    for (path, text) in files {
        file_map.insert(path, Value::String(text));
    }
    let mut link_map: Map<String, Value> = Map::new();
    for (path, target) in links {
        link_map.insert(path, Value::String(target));
    }
    return object_of(vec![
        ("dirs", string_array(dirs.as_slice())),
        ("files", Value::Object(file_map)),
        ("links", Value::Object(link_map)),
    ]);
}
