//! What:
//!  Disposable fixture-tree helpers for the split placement tree corpus.
//! Why:
//!  Every tree case copies its committed files into a folder of its own,
//!  strips `.fixture` from stored samples and applies the recorded overlay,
//!  so tests never read the host checkout's TypeScript or source tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { temporary, root, caseRecord } = materializeTree(caseName);
//! ```

/// Import JSON values for case records.
use serde_json::Value;
/// Import filesystem operations for fixture copies.
use std::fs;
/// Import path types for roots and relative files.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The root holding the committed split placement tree fixtures.
/// Why:
///  Tests read only this repository fixture folder at run time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(manifestDir, 'fixtures/split-placement-tree');
/// ```
pub(super) fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/split-placement-tree");
}

/// What:
///  The package build directory where disposable trees are made.
/// Why:
///  Scratch trees live beside the package's build output and never under
///  `/tmp` or a shared folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(manifestDir, 'target');
/// ```
pub(super) fn scratch_parent() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("package target directory is created");
    return parent;
}

/// What:
///  Read one captured fixture JSON file.
/// Why:
///  Cases and index checks compare parsed JSON values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile(join(fixtureRoot, relative), 'utf8'));
/// ```
pub(super) fn read_fixture_json(relative: &str) -> Value {
    let full: PathBuf = fixture_root().join(relative);
    let text: String = fs::read_to_string(full.as_path()).expect("fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is valid JSON");
}

// Copy one fixture folder into a disposable folder, stripping `.fixture`.
fn copy_tree(
    from: &Path,
    to: &Path,
) {
    fs::create_dir_all(to).expect("fixture target folder is created");
    let entries = fs::read_dir(from).expect("fixture directory is readable");
    for entry_result in entries {
        let entry = entry_result.expect("fixture entry is readable");
        let name: String = entry.file_name().to_string_lossy().into_owned();
        let target_name: String = match name.strip_suffix(".fixture") {
            Some(stripped) => stripped.to_string(),
            None => name,
        };
        let source_path: PathBuf = entry.path();
        let target_path: PathBuf = to.join(target_name.as_str());
        let file_type = entry.file_type().expect("fixture entry type is readable");
        if file_type.is_dir() {
            copy_tree(source_path.as_path(), target_path.as_path());
        } else if file_type.is_file() {
            let bytes: Vec<u8> = fs::read(source_path.as_path()).expect("fixture file is readable");
            fs::write(target_path.as_path(), bytes).expect("fixture file is written");
        }
    }
}

// Remove one fixture path, doing nothing when it already stands nowhere.
fn remove_path(path: &Path) {
    let metadata = match fs::metadata(path) {
        Ok(found) => found,
        Err(_) => return,
    };
    if metadata.is_dir() {
        fs::remove_dir_all(path).expect("fixture directory is removed");
    } else {
        fs::remove_file(path).expect("fixture file is removed");
    }
}

// The strings of one JSON array field.
pub(super) fn string_list(value: &Value) -> Vec<String> {
    // The strings found so far.
    let mut out: Vec<String> = Vec::new();
    if let Some(items) = value.as_array() {
        for item in items {
            if let Some(text) = item.as_str() {
                out.push(text.to_string());
            }
        }
    }
    return out;
}

// Apply the request's removals and created directories to one tree.
fn apply_request(
    request: &Value,
    root: &Path,
) {
    for relative in string_list(&request["remove"]) {
        remove_path(root.join(relative.as_str()).as_path());
    }
    for relative in string_list(&request["directories"]) {
        fs::create_dir_all(root.join(relative.as_str())).expect("fixture directory is made");
    }
}

/// What:
///  Create one disposable tree and its recorded fixture case.
/// Why:
///  Tests run the Rust readers against the same tree shape the TypeScript
///  capture used,
///  never the host checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { temporary, root, caseRecord } = materializeTree(caseName);
/// ```
pub(super) fn materialize_tree(case_name: &str) -> (tempfile::TempDir, PathBuf, Value) {
    // The disposable directory and its root path.
    let temporary: tempfile::TempDir =
        tempfile::Builder::new()
            .prefix("split-placement-tree-")
            .tempdir_in(scratch_parent())
            .expect("disposable fixture directory is created");
    let root: PathBuf = temporary.path().to_path_buf();
    // The committed case folder and its case record.
    let case_directory: PathBuf = fixture_root().join("trees").join(case_name);
    let case: Value = read_fixture_json(format!("trees/{case_name}/case.json").as_str());
    let base_name: &str = case["request"]["base"]
        .as_str()
        .expect("case base is a string");
    let base_path: PathBuf = fixture_root().join("bases").join(base_name);
    copy_tree(base_path.as_path(), root.as_path());
    let overlay: PathBuf = case_directory.join("files");
    if overlay.is_dir() {
        copy_tree(overlay.as_path(), root.as_path());
    }
    apply_request(&case["request"], root.as_path());
    return (temporary, root, case);
}

/// What:
///  Every regular file below one folder,
///  as relative slash paths in sorted order.
/// Why:
///  The index test checks the committed corpus lists every data file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await walkFiles(root)).sort();
/// ```
pub(super) fn all_files_under(root: &Path) -> Vec<String> {
    // Files found so far, relative to the root.
    let mut found: Vec<String> = Vec::new();
    collect_files(root, root, &mut found);
    found.sort();
    return found;
}

// Walk one folder and record each regular file's relative slash path.
fn collect_files(
    root: &Path,
    folder: &Path,
    found: &mut Vec<String>,
) {
    let entries = fs::read_dir(folder).expect("fixture folder is readable");
    for entry_result in entries {
        let entry = entry_result.expect("fixture entry is readable");
        let path: PathBuf = entry.path();
        let file_type = entry.file_type().expect("fixture entry type is readable");
        if file_type.is_dir() {
            collect_files(root, path.as_path(), found);
        } else if file_type.is_file() {
            let relative = path
                .strip_prefix(root)
                .expect("walked file is below the root");
            let text: String = relative
                .components()
                .map(|part| return part.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<String>>()
                .join("/");
            found.push(text);
        }
    }
}
