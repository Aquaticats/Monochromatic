//! Disposable fixture copies and the planted defects of the placement report controls.

use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// The committed fixture folder for these controls.
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assert-the-placement-reports");
}

/// The package build directory where disposable trees are made.
pub fn scratch_parent() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("assert-the-placement-reports-fixtures");
    fs::create_dir_all(parent.as_path()).expect("fixture scratch parent is created");
    return parent;
}

/// A disposable folder under the package build directory.
pub fn disposable_folder(prefix: &str) -> tempfile::TempDir {
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(scratch_parent())
        .expect("disposable fixture folder is created");
}

/// Copy one tree of committed files into a disposable root.
pub fn copy_tree(
    from: &Path,
    to: &Path,
) {
    fs::create_dir_all(to).expect("fixture target folder is created");
    let entries = fs::read_dir(from).expect("fixture folder is readable");
    for entry_result in entries {
        let entry = entry_result.expect("fixture entry is readable");
        let name: String = entry.file_name().to_string_lossy().into_owned();
        let source: PathBuf = entry.path();
        let target: PathBuf = to.join(name.as_str());
        let kind = entry.file_type().expect("fixture entry type is readable");
        if kind.is_dir() {
            copy_tree(source.as_path(), target.as_path());
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).expect("fixture file parent is created");
        }
        fs::copy(source.as_path(), target.as_path()).expect("fixture file is copied");
    }
}

/// Copy one named committed fixture tree into a fresh disposable root.
pub fn fixture_copy(name: &str) -> tempfile::TempDir {
    let temporary = disposable_folder(format!("{name}-").as_str());
    copy_tree(fixture_root().join(name).as_path(), temporary.path());
    return temporary;
}

/// Copy one file into a disposable root with the first occurrence of a needle removed.
///
/// Returns false when the source file does not hold the needle,
/// so a control
/// cannot pass by copying a file that never held the defect it removes.
pub fn copy_relative_file_without(
    from_root: &Path,
    to_root: &Path,
    relative: &str,
    needle: &str,
) -> bool {
    let from: PathBuf = from_root.join(relative);
    let text: String = fs::read_to_string(from.as_path()).expect("source file is readable");
    let changed: String = text.replace(needle, "");
    if changed == text {
        return false;
    }
    let to: PathBuf = to_root.join(relative);
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent).expect("copied file parent is created");
    }
    fs::write(to.as_path(), changed).expect("changed file is written");
    return true;
}

/// Read one JSON file under a disposable root.
pub fn read_json(path: &Path) -> Value {
    let text: String = fs::read_to_string(path).expect("fixture JSON is readable");
    return serde_json::from_str(text.as_str()).expect("fixture JSON parses");
}

/// Write one JSON file under a disposable root.
pub fn write_json(
    path: &Path,
    value: &Value,
) {
    let text: String = serde_json::to_string_pretty(value).expect("fixture JSON serializes");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("JSON file parent is created");
    }
    fs::write(path, format!("{text}\n")).expect("fixture JSON is written");
}

/// A JSON string value.
fn text_value(text: &str) -> Value {
    return Value::String(text.to_string());
}

/// A JSON array value.
fn array_value(items: Vec<Value>) -> Value {
    return Value::Array(items);
}

/// A JSON object value built from member pairs.
fn object_value(pairs: Vec<(&str, Value)>) -> Value {
    let mut map = serde_json::Map::new();
    for (key, value) in pairs {
        let _ = map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

/// Write one source file under a disposable root.
fn write_file(
    root: &Path,
    relative: &str,
    text: &str,
) {
    let path: PathBuf = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("planted file parent is created");
    }
    fs::write(path, text).expect("planted file is written");
}

/// The planning data of a disposable fixture root.
fn planning_data_path(root: &Path) -> PathBuf {
    return root.join("doc/planning/cli-git-source-layout-groups.json");
}

/// The decided rows file of a disposable fixture root's source folder.
fn source_folder_decided_path(root: &Path) -> PathBuf {
    return root.join("package/git-policy/cli/layout-placement/decided/native__source_folder.json");
}

/// Plant an item row that names a module the fixture crate does not hold.
pub fn plant_item_row_that_places_nothing(root: &Path) {
    let path: PathBuf = planning_data_path(root);
    let mut data: Value = read_json(path.as_path());
    let items = data
        .get_mut("items")
        .and_then(Value::as_object_mut)
        .expect("fixture planning data holds an items object");
    let _ = items.insert(
        "missing_module::Thing".to_string(),
        Value::String("first_target".to_string()),
    );
    write_json(path.as_path(), &data);
}

/// Plant two source files whose planning rows send them to one target name.
pub fn plant_target_collision(root: &Path) {
    let path: PathBuf = planning_data_path(root);
    let mut data: Value = read_json(path.as_path());
    let placements = data["after_the_reformat"]["placements"]
        .as_object_mut()
        .expect("fixture planning data holds placements");
    let _ = placements.insert(
        "dup".to_string(),
        array_value(vec![
            text_value("cli"),
            text_value("first_target"),
            text_value("one"),
        ]),
    );
    write_json(path.as_path(), &data);
    write_file(
        root,
        "package/git-policy/cli/src/source_folder/dup.rs",
        "//! Dup.\n",
    );
}

/// Plant a standing folder no row or target names.
pub fn plant_unvisited_folder(root: &Path) {
    write_file(
        root,
        "package/git-policy/cli/src/standing_unvisited/thing.rs",
        "//! Unvisited.\n",
    );
}

/// Plant a decided row that sends a file to another target than the README order.
pub fn plant_conflicting_decided_row(root: &Path) {
    let path: PathBuf = source_folder_decided_path(root);
    let mut decided: Value = read_json(path.as_path());
    let rows = decided
        .as_object_mut()
        .expect("fixture decided rows hold an object");
    let _ = rows.insert(
        "native/source_folder/one.rs".to_string(),
        object_value(vec![
            ("crate", text_value("cli")),
            ("folder", text_value("second_target")),
            ("file", text_value("one")),
            ("why", text_value("A conflicting decided row.")),
        ]),
    );
    write_json(path.as_path(), &decided);
}

/// Plant a file standing in a target folder that no decided row or plan row names.
pub fn plant_extra_file_in_target_folder(root: &Path) {
    write_file(
        root,
        "package/git-policy/cli/src/second_target/extra.rs",
        "//! Extra.\n",
    );
}

/// Plant the outer index case whose declared subfolder file now lands in the folder's own target.
pub fn plant_outer_index_same_target(root: &Path) {
    let path: PathBuf = planning_data_path(root);
    let mut data: Value = read_json(path.as_path());
    let placements = data["after_the_reformat"]["placements"]
        .as_object_mut()
        .expect("fixture planning data holds placements");
    let _ = placements.insert(
        "sub_module".to_string(),
        array_value(vec![
            text_value("cli"),
            text_value("target_one"),
            text_value("sub_module"),
        ]),
    );
    write_json(path.as_path(), &data);
}
