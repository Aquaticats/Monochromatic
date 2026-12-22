//! What:
//!  Snapshots a disposable fixture tree and reads single fixture files.
//! Why:
//!  Captured outcomes hold every changed and unchanged path
//!  with file texts,
//!  link targets and directory entries.

/// Import filesystem operations.
use std::fs;
/// Import path types.
use std::path::Path;
use std::path::PathBuf;
/// Import JSON values.
use serde_json::Value;

/// Build the JSON object one tree snapshot entry needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { kind: 'file', text } | { kind: 'link', target } | { kind: 'dir' }
/// ```
fn snapshot_kind(
    kind: &str,
    field: Option<(&str, String)>,
) -> Value {
    // The object fields in insertion order.
    let mut map = serde_json::Map::new();
    map.insert("kind".to_string(), Value::String(kind.to_string()));
    if let Some((name, text)) = field {
        map.insert(name.to_string(), Value::String(text));
    }
    return Value::Object(map);
}

/// Snapshot every file,
/// directory and symlink under one disposable root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path: { kind, text?, target? } }
/// ```
fn snapshot_entries(
    root: &Path,
    dir: &Path,
    entries: &mut serde_json::Map<String, Value>,
) {
    // The directory's entry names in sorted order.
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("snapshot directory is readable")
        .map(|entry| {
            return entry
                .expect("snapshot entry is readable")
                .file_name()
                .to_string_lossy()
                .into_owned();
        })
        .collect();
    names.sort();
    for name in names {
        // The entry's full path.
        let full: PathBuf = dir.join(name.as_str());
        // The entry's path relative to the root.
        let rel: String = full
            .strip_prefix(root)
            .expect("entry stands under root")
            .to_string_lossy()
            .replace('\\', "/");
        // The entry's metadata without following symlinks.
        let metadata = fs::symlink_metadata(full.as_path()).expect("entry metadata is readable");
        let file_type = metadata.file_type();
        if file_type.is_symlink() {
            // The link's target spelling.
            let target: String = fs::read_link(full.as_path())
                .expect("symlink target is readable")
                .to_string_lossy()
                .into_owned();
            entries.insert(rel, snapshot_kind("link", Some(("target", target))));
        } else if file_type.is_dir() {
            entries.insert(rel, snapshot_kind("dir", None));
            snapshot_entries(root, full.as_path(), entries);
        } else if file_type.is_file() {
            // The file's whole text.
            let bytes: Vec<u8> = fs::read(full.as_path()).expect("snapshot file is readable");
            let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
            entries.insert(rel, snapshot_kind("file", Some(("text", text))));
        } else {
            entries.insert(rel, snapshot_kind("other", None));
        }
    }
}

/// Snapshot one disposable tree as a JSON object keyed by relative path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// snapshot(root);
/// ```
pub fn snapshot_tree(root: &Path) -> Value {
    // Every entry keyed by its relative path.
    let mut entries = serde_json::Map::new();
    snapshot_entries(root, root, &mut entries);
    return Value::Object(entries);
}

/// Read one fixture file's text,
/// empty when the path stands nowhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// existsSync(full) ? readFile(full, 'utf8') : '';
/// ```
pub fn read_tree_file(
    root: &str,
    path: &str,
) -> String {
    // The file's whole path in the disposable tree.
    let full: PathBuf = Path::new(root).join(path);
    if !full.exists() {
        return String::new();
    }
    return fs::read_to_string(full.as_path()).expect("fixture file text is readable");
}
