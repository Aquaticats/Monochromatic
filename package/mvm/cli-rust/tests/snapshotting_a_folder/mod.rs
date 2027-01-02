#![allow(dead_code)]
//! What:
//!     Reads a folder's files and bytes in sorted order for comparison between two runs.
//! Why:
//!     These helpers stood as copies in the tests of this package and are kept here once.

/// Import a type the helpers in this module use.
use std::fs;
/// Import a type the helpers in this module use.
use std::path::{
    Path,
    PathBuf,
};

/// Read the sorted file names and bytes left in one provider-record folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const snapshot = (dir) => { try { return readdirSync(dir).sort().map(n => [n, readFileSync(join(dir, n), 'base64')]); } catch (e) { if (e.code === 'ENOENT') return []; throw e; } };
/// ```
pub(crate) fn record_folder_snapshot(records: &Path) -> Vec<(String, Vec<u8>)> {
    let entries = match fs::read_dir(records) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
        Err(error) => panic!("the record folder must be readable: {error}"),
    };
    let mut names: Vec<String> = Vec::new();
    for entry in entries {
        let item = entry.expect("a record folder entry must be readable");
        if item
            .file_type()
            .expect("a record entry's type must be readable")
            .is_file()
        {
            names.push(item.file_name().to_string_lossy().into_owned());
        }
    }
    names.sort();
    let mut snapshot: Vec<(String, Vec<u8>)> = Vec::with_capacity(names.len());
    for name in names {
        let bytes: Vec<u8> = fs::read(records.join(name.as_str()))
            .expect("a record file left behind must be readable");
        snapshot.push((name, bytes));
    }
    return snapshot;
}

/// Read every path and file under one folder,
/// sorted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const walk = (dir) => readdirSync(dir, { withFileTypes: true }).flatMap(...);
/// ```
pub(crate) fn walk_entries(
    root: &Path,
    current: &Path,
    entries: &mut Vec<(String, bool, Vec<u8>)>,
) {
    let mut names: Vec<PathBuf> = match fs::read_dir(current) {
        Ok(found) => found.flatten().map(|entry| return entry.path()).collect(),
        Err(_) => return,
    };
    names.sort();
    for path in names {
        let relative: String = path
            .strip_prefix(root)
            .expect("a walked path stands under the root")
            .to_string_lossy()
            .into_owned();
        let metadata =
            fs::symlink_metadata(path.as_path()).expect("a walked entry must be readable");
        if metadata.is_dir() {
            entries.push((relative, true, Vec::new()));
            walk_entries(root, path.as_path(), entries);
        } else {
            let bytes: Vec<u8> = fs::read(path.as_path()).expect("a walked file must be readable");
            entries.push((relative, false, bytes));
        }
    }
}

/// Snapshot one folder's entries in sorted order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const snapshot = (dir) => { const entries = []; walk(dir, dir, entries); return entries; };
/// ```
pub(crate) fn folder_snapshot(folder: &Path) -> Vec<(String, bool, Vec<u8>)> {
    let mut entries: Vec<(String, bool, Vec<u8>)> = Vec::new();
    walk_entries(folder, folder, &mut entries);
    return entries;
}

/// The note file of one attempt stands in the snapshot's host files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hasPath = (snapshot, path) => snapshot.host_root.some(([p]) => p === path);
/// ```
pub(crate) fn snapshot_has_path(
    entries: &[(String, bool, Vec<u8>)],
    path: &str,
) -> bool {
    return entries.iter().any(|(found, _, _)| return found == path);
}
