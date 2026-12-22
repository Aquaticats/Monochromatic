//! What:
//!  Disposable fixture-tree helpers for the source-group-map corpus tests.
//! Why:
//!  Each tree case copies its committed files into a folder of its own,
//!  strips `.fixture` from Rust and manifest samples,
//!  creates the recorded links and snapshots files and links after a run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixture = await makeFixture({ topic, name });
//! ```

/// Import JSON values for case records and snapshots.
use serde_json::Value;
/// Import maps for sorted snapshots.
use std::collections::BTreeMap;
/// Import filesystem operations for fixture copies.
use std::fs;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};

/// The root holding the committed source-group-map fixtures.
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/source-group-map");
}

/// The package build directory where disposable trees are made.
pub fn scratch_parent() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&parent).expect("package target directory is created");
    return parent;
}

/// Copy one fixture folder into a disposable folder,
/// stripping `.fixture` from stored sample names and skipping the case file.
fn copy_tree(
    from: &Path,
    to: &Path,
    top_level: bool,
) {
    fs::create_dir_all(to).expect("fixture target folder is created");
    let entries = fs::read_dir(from).expect("fixture directory is readable");
    for entry_result in entries {
        let entry = entry_result.expect("fixture entry is readable");
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if top_level && name == "case.json" {
            continue;
        }
        let target_name: String = match name.strip_suffix(".fixture") {
            Some(stripped) => stripped.to_string(),
            None => name,
        };
        let source_path: PathBuf = entry.path();
        let target_path: PathBuf = to.join(target_name);
        let file_type = entry.file_type().expect("fixture entry type is readable");
        if file_type.is_dir() {
            copy_tree(&source_path, &target_path, false);
        } else if file_type.is_file() {
            let bytes: Vec<u8> = fs::read(&source_path).expect("fixture file is readable");
            fs::write(&target_path, bytes).expect("fixture file is written");
        }
    }
}

/// Read one case's JSON record.
pub fn read_case(
    topic: &str,
    name: &str,
) -> Value {
    let path: PathBuf = fixture_root()
        .join("trees")
        .join(topic)
        .join(name)
        .join("case.json");
    let text: String = fs::read_to_string(&path).expect("tree case file is readable");
    return serde_json::from_str(&text).expect("tree case file is valid JSON");
}

/// Create one disposable tree and its recorded symbolic links.
pub fn materialize_case(
    topic: &str,
    name: &str,
    case: &Value,
) -> (tempfile::TempDir, PathBuf) {
    let temporary = tempfile::tempdir_in(scratch_parent())
        .expect("disposable fixture directory is created");
    let root: PathBuf = temporary.path().to_path_buf();
    let case_directory: PathBuf = fixture_root().join("trees").join(topic).join(name);
    copy_tree(&case_directory, &root, true);
    if let Some(links) = case["links"].as_array() {
        for link in links {
            let at: &str = link["at"].as_str().expect("link path is a string");
            let to: &str = link["to"].as_str().expect("link target is a string");
            let link_path: PathBuf = root.join(at);
            if let Some(parent) = link_path.parent() {
                fs::create_dir_all(parent).expect("link parent folder is created");
            }
            std::os::unix::fs::symlink(to, &link_path).expect("fixture link is created");
        }
    }
    return (temporary, root);
}

/// Record every file's text and every link's target below one root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await snapshotTree(root)
/// ```
pub fn snapshot_tree(root: &Path) -> Value {
    let mut records: BTreeMap<String, Value> = BTreeMap::new();
    walk_tree(root, root, &mut records);
    let mut map = serde_json::Map::new();
    for (path, record) in records {
        let _ = map.insert(path, record);
    }
    return Value::Object(map);
}

/// Walk one folder,
/// recording regular files and links without following links.
fn walk_tree(
    root: &Path,
    folder: &Path,
    records: &mut BTreeMap<String, Value>,
) {
    let entries = fs::read_dir(folder).expect("snapshot folder is readable");
    for entry_result in entries {
        let entry = entry_result.expect("snapshot entry is readable");
        let path: PathBuf = entry.path();
        let relative: PathBuf = match path.strip_prefix(root) {
            Ok(found) => found.to_path_buf(),
            Err(_) => path.clone(),
        };
        let relative_text: String = relative
            .components()
            .map(|part| return part.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<String>>()
            .join("/");
        let metadata = fs::symlink_metadata(&path).expect("snapshot entry metadata is readable");
        if metadata.file_type().is_symlink() {
            let target: String = fs::read_link(&path)
                .expect("snapshot link target is readable")
                .to_string_lossy()
                .into_owned();
            let mut record = serde_json::Map::new();
            let _ = record.insert("kind".to_string(), Value::String("link".to_string()));
            let _ = record.insert("text".to_string(), Value::String(target));
            let _ = records.insert(relative_text, Value::Object(record));
        } else if metadata.is_dir() {
            walk_tree(root, &path, records);
        } else if metadata.is_file() {
            let bytes: Vec<u8> = fs::read(&path).expect("snapshot file is readable");
            let text: String = String::from_utf8_lossy(&bytes).into_owned();
            let mut record = serde_json::Map::new();
            let _ = record.insert("kind".to_string(), Value::String("file".to_string()));
            let _ = record.insert("text".to_string(), Value::String(text));
            let _ = records.insert(relative_text, Value::Object(record));
        }
    }
}
