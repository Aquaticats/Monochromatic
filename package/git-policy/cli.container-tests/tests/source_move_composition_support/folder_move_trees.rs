//! Materialize each captured folder as a disposable crate and compare every path.
//! Files and link targets are captured as text.
//! Directories include empty folders.
//! A missing key in a change list means keep the original entry.
//! An explicit JSON null removes the entry.

use super::source_move_composition_fixture::fixture_root;
use super::source_move_composition_tree::snapshot_tree;
use serde_json::{
    Map,
    Value,
};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{
    Component,
    Path,
    PathBuf,
};

/// Each committed case preserves the title of its TypeScript control.
pub(super) fn load_capture(name: &str) -> Value {
    let file: PathBuf = fixture_root()
        .join("folder-tests")
        .join(format!("{name}.json"));
    let text: String = fs::read_to_string(&file)
        .unwrap_or_else(|error| panic!("could not read {} ({error})", file.display()));
    return serde_json::from_str(&text).expect("folder case is JSON");
}

/// Rebuild the complete tree before or after the operation.
/// Checking for a removed entry prevents an accidental typo from turning into an empty change.
pub(super) fn apply_changes(
    tree: &mut Value,
    changes: &Value,
) {
    let entries: &mut Map<String, Value> = tree.as_object_mut().expect("tree is a path map");
    for (path, value) in changes.as_object().expect("changed paths") {
        if value.is_null() {
            entries
                .remove(path)
                .unwrap_or_else(|| panic!("nothing to remove at {path}"));
        } else {
            entries.insert(path.clone(), value.clone());
        }
    }
}

/// Compare individual paths first so the first difference names the actual file.
pub(super) fn check_tree(
    root: &Path,
    expected: &Value,
    phase: &str,
) {
    let actual: Value = snapshot_tree(root);
    for (path, entry) in expected.as_object().expect("expected tree") {
        assert_eq!(&actual[path], entry, "{phase} at {path}");
    }
    for path in actual.as_object().expect("observed tree").keys() {
        assert!(
            expected.get(path).is_some(),
            "{phase} unexpected path {path}"
        );
    }
}

/// Build ordinary files before creating links so no write can follow a fixture link.
pub(super) fn prepare_tree(
    root: &Path,
    run: &Value,
) -> Value {
    let mut tree: Value = if run["usesSharedCrate"].as_bool().expect("base choice") {
        load_capture("shared-crate")
    } else {
        Value::Object(Map::new())
    };
    apply_changes(&mut tree, &run["before"]);
    let mut links: Vec<(PathBuf, &str)> = Vec::new();
    for (name, entry) in tree.as_object().expect("original tree") {
        let relative: &Path = Path::new(name);
        assert!(
            relative
                .components()
                .all(|part| return matches!(part, Component::Normal(_)))
        );
        let path: PathBuf = root.join(relative);
        fs::create_dir_all(path.parent().expect("parent folder")).expect("parent exists");
        match entry["kind"].as_str().expect("entry type") {
            "dir" => fs::create_dir_all(&path).expect("empty folder"),
            "file" => fs::write(&path, entry["text"].as_str().expect("file contents"))
                .expect("fixture file"),
            "link" => links.push((path, entry["target"].as_str().expect("link destination"))),
            kind => panic!("unknown fixture entry {kind}"),
        }
    }
    for (path, target) in links {
        symlink(target, path).expect("fixture link");
    }
    check_tree(root, &tree, "before the move");
    return tree;
}
