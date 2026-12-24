//! What:
//!  Snapshots one disposable apply-source-move fixture tree and normalizes its root path.
//! Why:
//!  The captured outcomes hold file bytes,
//!  directory entries and symlink targets with only the disposable root normalized.

/// Import JSON values.
use serde_json::Value;
/// Import filesystem operations.
use std::fs;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Build one snapshot entry object with its kind and optional text or target field.
///  Its sibling a bare string would lose whether the entry is a file,
///  directory or link.
/// Why:
///  The captured tree keeps one typed record per relative path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { kind: 'file', text } | { kind: 'link', target } | { kind: 'dir' }
/// ```
fn snapshot_entry(
    kind: &str,
    field: Option<(&str, String)>,
) -> Value {
    // What: The entry object fields in insertion order.
    // Why: JSON object comparison ignores order while the snapshot stays easy to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const map: Record<string, string> = { kind };
    // ```
    let mut map = serde_json::Map::new();
    map.insert("kind".to_string(), Value::String(kind.to_string()));
    if let Some((name, text)) = field {
        map.insert(name.to_string(), Value::String(text));
    }
    return Value::Object(map);
}

/// What:
///  Snapshot every file,
///  directory and symlink under one disposable root.
///  Its sibling reading only regular files would miss links and empty folders.
/// Why:
///  A move's correctness includes symlink targets and removed folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { [path]: { kind, text?, target? } }
/// ```
fn snapshot_entries(
    dir: &Path,
    root: &Path,
    entries: &mut serde_json::Map<String, Value>,
) {
    // What: The directory's entry names in sorted order.
    // Why: Sorted names make the snapshot deterministic across filesystems.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = readdirSync(dir).sort();
    // ```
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
        // What: The entry's full path in the disposable tree.
        // Why: Its metadata and content are read from this path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const full = join(dir, name);
        // ```
        let full: PathBuf = dir.join(name.as_str());
        // What: The entry's path relative to the fixture root with forward slashes.
        // Why: Captured snapshots key entries by their root-relative spelling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rel = relative(root, full).replaceAll('\\', '/');
        // ```
        let relative: String = full
            .strip_prefix(root)
            .expect("entry stands under root")
            .to_string_lossy()
            .replace('\\', "/");
        // What: The entry's metadata without following a symlink.
        // Why: A link is recorded as a link even when its target exists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const metadata = lstatSync(full);
        // ```
        let metadata = fs::symlink_metadata(full.as_path()).expect("entry metadata is readable");
        // What: The entry's file type.
        // Why: Files, directories and links get different snapshot records.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const type = metadata.fileType();
        // ```
        let file_type = metadata.file_type();
        if file_type.is_symlink() {
            // What: The symlink target spelling.
            // Why: The configured link target is part of the captured outcome.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const target = readlinkSync(full);
            // ```
            let target: String = fs::read_link(full.as_path())
                .expect("symlink target is readable")
                .to_string_lossy()
                .into_owned();
            entries.insert(relative, snapshot_entry("link", Some(("target", target))));
        } else if file_type.is_dir() {
            entries.insert(relative, snapshot_entry("dir", None));
            snapshot_entries(full.as_path(), root, entries);
        } else if file_type.is_file() {
            // What: The file's whole text.
            // Why: A move's rewrite correctness is checked by exact bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const text = readFileSync(full, 'utf8');
            // ```
            let bytes: Vec<u8> = fs::read(full.as_path()).expect("snapshot file is readable");
            let text: String = String::from_utf8_lossy(bytes.as_slice()).into_owned();
            entries.insert(relative, snapshot_entry("file", Some(("text", text))));
        } else {
            entries.insert(relative, snapshot_entry("other", None));
        }
    }
}

/// What:
///  Snapshot one disposable tree as a JSON object keyed by relative path.
///  Its sibling a list of entries would make expected lookups linear in every case.
/// Why:
///  Every captured outcome compares the complete fixture tree after its command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// snapshot(root);
/// ```
pub fn snapshot_tree(root: &Path) -> Value {
    // What: The snapshot map being filled.
    // Why: Each relative path holds one entry record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries: Record<string, unknown> = {};
    // ```
    let mut entries = serde_json::Map::new();
    snapshot_entries(root, root, &mut entries);
    return Value::Object(entries);
}

/// What:
///  Replace the disposable root path in every string of one JSON value.
///  Its sibling a byte replacement only in stdout would miss errors and Git calls.
/// Why:
///  The only normalized field in the corpus is the disposable fixture root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalizeValue(value, root);
/// ```
pub fn normalize_value(
    value: &Value,
    root: &str,
) -> Value {
    return match value {
        Value::String(text) => Value::String(text.as_str().replace(root, "<root>")),
        Value::Array(items) => {
            return Value::Array(
                items
                    .iter()
                    .map(|item| return normalize_value(item, root))
                    .collect(),
            );
        }
        Value::Object(map) => {
            // What: The converted object with each field normalized.
            // Why: Every nested string shares the same disposable root.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const out = {};
            // ```
            let mut converted = serde_json::Map::new();
            for (key, item) in map {
                converted.insert(key.clone(), normalize_value(item, root));
            }
            return Value::Object(converted);
        }
        other => other.clone(),
    };
}
