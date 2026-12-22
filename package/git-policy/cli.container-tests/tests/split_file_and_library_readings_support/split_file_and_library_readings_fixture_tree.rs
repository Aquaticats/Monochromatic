//! What:
//!  Disposable fixture trees for the split file and library readings corpus.
//! Why:
//!  Each case materializes only its committed base and overlay,
//!  strips `.fixture` from stored samples and applies recorded removals and
//!  folders,
//!  so tests never read the host checkout or Node.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { temporary, root, caseRecord } = materializeCase(caseName);
//! ```

/// Import JSON values for case records.
use serde_json::Value;
/// Import filesystem operations.
use std::fs;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The root holding the committed split file and library readings fixtures.
/// Why:
///  Tests resolve every fixture path from the package folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(manifestDir, 'fixtures/split-file-and-library-readings');
/// ```
pub(super) fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/split-file-and-library-readings");
}

/// What:
///  The package build directory where disposable trees are made.
/// Why:
///  Scratch trees live beside the package's build output and never under
///  `/tmp` or a shared folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(manifestDir, 'target/split-file-and-library-readings-cases');
/// ```
pub(super) fn scratch_parent() -> PathBuf {
    // The package build folder that holds each case's disposable tree.
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("split-file-and-library-readings-cases");
    fs::create_dir_all(parent.as_path()).expect("fixture scratch parent is created");
    return parent;
}

/// What:
///  Read one captured fixture JSON file.
/// Why:
///  Case requests,
///  outcomes and the index are JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(fs.readFileSync(join(fixtureRoot, relative), 'utf8'));
/// ```
pub(super) fn read_fixture_json(relative: &str) -> Value {
    // The absolute path of the fixture JSON file.
    let full: PathBuf = fixture_root().join(relative);
    // The file's whole text.
    let text: String =
        fs::read_to_string(full.as_path()).expect("fixture JSON file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture JSON file is valid JSON");
}

// Copy one fixture folder into a disposable folder, stripping `.fixture`.
fn copy_tree(
    from: &Path,
    to: &Path,
) {
    fs::create_dir_all(to).expect("fixture target folder is created");
    // The entries of the source folder.
    let entries = fs::read_dir(from).expect("fixture folder is readable");
    for listed in entries {
        // One readable directory entry.
        let entry = listed.expect("fixture entry is readable");
        // The stored name before the fixture suffix is removed.
        let name: String = entry.file_name().to_string_lossy().into_owned();
        // The materialized name without `.fixture`.
        let target_name: String = match name.strip_suffix(".fixture") {
            Some(stripped) => stripped.to_string(),
            None => name,
        };
        // The source path of this entry.
        let source_path: PathBuf = entry.path();
        // The destination path of this entry.
        let target_path: PathBuf = to.join(target_name.as_str());
        // The entry's kind, which decides whether to recurse.
        let kind = entry.file_type().expect("fixture entry type is readable");
        if kind.is_dir() {
            copy_tree(source_path.as_path(), target_path.as_path());
            continue;
        }
        if kind.is_file() {
            // The stored file's bytes, copied unchanged.
            let bytes: Vec<u8> =
                fs::read(source_path.as_path()).expect("fixture file is readable");
            fs::write(target_path.as_path(), bytes).expect("fixture file is written");
        }
    }
}

// Remove one path, doing nothing when it already stands nowhere.
fn remove_path(path: &Path) {
    // The path's metadata, absent when it already stands nowhere.
    let metadata = match fs::metadata(path) {
        Ok(found) => found,
        Err(_) => return,
    };
    if metadata.is_dir() {
        fs::remove_dir_all(path).expect("fixture directory is removed");
        return;
    }
    fs::remove_file(path).expect("fixture file is removed");
}

// The strings of one JSON array, in asked order.
pub(super) fn string_list(value: &Value) -> Vec<String> {
    // The strings collected so far.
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

/// What:
///  Materialize one captured case tree into a disposable folder.
/// Why:
///  Tests run only against this fresh tree and never the host checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { temporary, root, caseRecord } = materializeCase(caseName);
/// ```
pub(super) fn materialize_case(
    case_name: &str
) -> (tempfile::TempDir, PathBuf, Value) {
    // The committed case folder.
    let case_root: PathBuf = fixture_root().join("cases").join(case_name);
    // The case file's whole text.
    let case_text: String = fs::read_to_string(case_root.join("case.json"))
        .expect("case file is readable");
    // The parsed case record.
    let case: Value =
        serde_json::from_str(case_text.as_str()).expect("case file is valid JSON");
    // The request record the case holds.
    let request: &Value = &case["request"];
    // The disposable directory holding the materialized tree.
    let temporary: tempfile::TempDir = tempfile::Builder::new()
        .prefix("split-file-and-library-readings-")
        .tempdir_in(scratch_parent())
        .expect("disposable fixture directory is created");
    // The materialized tree's root.
    let root: PathBuf = temporary.path().to_path_buf();
    if let Some(base) = request["base"].as_str() {
        // The committed base folder this case names.
        let base_path: PathBuf = fixture_root().join("bases").join(base);
        if base_path.is_dir() {
            copy_tree(base_path.as_path(), root.as_path());
        }
    }
    // The case's overlay folder, absent when the case writes no overlay.
    let overlay: PathBuf = case_root.join("files");
    if overlay.is_dir() {
        copy_tree(overlay.as_path(), root.as_path());
    }
    for relative in string_list(&request["remove"]) {
        remove_path(root.join(relative.as_str()).as_path());
    }
    for relative in string_list(&request["directories"]) {
        fs::create_dir_all(root.join(relative.as_str()).as_path())
            .expect("fixture directory is created");
    }
    return (temporary, root, case);
}

/// What:
///  Every regular file below one folder as relative slash paths in sorted
///  order.
/// Why:
///  The index control checks the corpus lists every committed data file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// walkFiles(root).sort();
/// ```
pub(super) fn all_files_under(root: &Path) -> Vec<String> {
    // The relative paths collected so far.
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
    // The entries of the walked folder.
    let entries = fs::read_dir(folder).expect("fixture folder is readable");
    for listed in entries {
        // One readable directory entry.
        let entry = listed.expect("fixture entry is readable");
        // The entry's full path.
        let path: PathBuf = entry.path();
        // The entry's kind.
        let kind = entry.file_type().expect("fixture entry type is readable");
        if kind.is_dir() {
            collect_files(root, path.as_path(), found);
            continue;
        }
        if kind.is_file() {
            // The path relative to the fixture root.
            let relative = path
                .strip_prefix(root)
                .expect("walked file is below the root");
            // The slash-separated relative path.
            let text: String = relative
                .components()
                .map(|part| return part.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<String>>()
                .join("/");
            found.push(text);
        }
    }
}
