//! What:
//!  Disposable fixture-tree helpers for the split scan and linter corpus.
//! Why:
//!  Every tree case copies its committed base and overlay into a folder of its own,
//!  strips `.fixture` from sample names and applies the recorded removals,
//!  directories,
//!  unreadable modes and symbolic links.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const root = await materializeTree(caseName);
//! ```

/// Import JSON values for case records.
use serde_json::Value;
/// Import filesystem operations for fixture copies.
use std::fs;
/// Import filesystem permission bits for unreadable samples.
use std::os::unix::fs::PermissionsExt;
/// Import path types for roots and relative files.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The root holding the committed split scan and linter fixtures.
/// Why:
///  Tests read only this repository fixture folder at run time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(manifestDir, 'fixtures/split-scan-and-linter-rounds');
/// ```
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/split-scan-and-linter-rounds");
}

/// What:
///  The package build directory where disposable trees are made.
/// Why:
///  Scratch trees live beside the package's build output and never under `/tmp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(manifestDir, 'target');
/// ```
pub fn scratch_parent() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("split-scan-and-linter-rounds-fixtures");
    fs::create_dir_all(parent.as_path()).expect("fixture scratch parent is created");
    return parent;
}

/// What:
///  Read one captured fixture JSON file.
/// Why:
///  Case records,
///  pure cases and the index are compared as parsed JSON values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile(join(fixtureRoot, relative), 'utf8'));
/// ```
pub fn read_fixture_json(relative: &str) -> Value {
    let full: PathBuf = fixture_root().join(relative);
    let text: String = fs::read_to_string(full.as_path()).expect("fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is valid JSON");
}

/// What:
///  Read one string array field of a JSON record.
/// Why:
///  Removals,
///  directories,
///  links and unreadable paths are recorded as arrays of strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (value as string[]).map(String)
/// ```
pub fn string_list(value: Option<&Value>) -> Vec<String> {
    // The strings found so far.
    let mut out: Vec<String> = Vec::new();
    let Some(items) = value.and_then(Value::as_array) else {
        return out;
    };
    for item in items {
        if let Some(found) = item.as_str() {
            out.push(found.to_owned());
        }
    }
    return out;
}

/// What:
///  Copy one fixture folder into a disposable folder,
///  stripping `.fixture` from sample names.
/// Why:
///  Stored samples keep their bytes untouched in the repository,
///  while the materialized tree has the names the readers expect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// copyTree(from, to, { strip: '.fixture' });
/// ```
fn copy_tree(
    from: &Path,
    to: &Path,
) {
    fs::create_dir_all(to).expect("fixture target folder is created");
    let entries = fs::read_dir(from).expect("fixture directory is readable");
    for entry_result in entries {
        let entry = entry_result.expect("fixture entry is readable");
        let name: String = entry.file_name().to_string_lossy().into_owned();
        // What: `target_name` is the name with the stored sample suffix removed.
        // Why:  `Cargo.toml.fixture` becomes `Cargo.toml` in the disposable tree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const targetName = name.endsWith('.fixture') ? name.slice(0, -'.fixture'.length) : name;
        // ```
        let target_name: String = match name.strip_suffix(".fixture") {
            Some(stripped) => stripped.to_owned(),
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

/// What:
///  Remove one recorded path from a disposable tree,
///  doing nothing when it stands nowhere.
/// Why:
///  A case can remove a base's file or folder before the reading runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rm(join(root, path), { recursive: true, force: true });
/// ```
fn remove_path(path: &Path) {
    let metadata = match fs::metadata(path) {
        Ok(found) => found,
        Err(_missing) => return,
    };
    if metadata.is_dir() {
        fs::remove_dir_all(path).expect("fixture directory is removed");
    } else {
        fs::remove_file(path).expect("fixture file is removed");
    }
}

/// What:
///  Apply the recorded removals,
///  directories,
///  links and unreadable modes to one materialized tree.
/// Why:
///  The committed case record is the whole request,
///  and every test materializes the same tree the capture used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// applyRequest(record, root);
/// ```
fn apply_request(
    record: &Value,
    root: &Path,
) {
    for relative in string_list(record.get("remove")) {
        remove_path(root.join(relative.as_str()).as_path());
    }
    for relative in string_list(record.get("directories")) {
        fs::create_dir_all(root.join(relative.as_str())).expect("fixture directory is made");
    }
    if let Some(links) = record.get("links").and_then(Value::as_array) {
        for link in links {
            let at: &str = link["at"].as_str().expect("link path is a string");
            let to: &str = link["to"].as_str().expect("link target is a string");
            let link_path: PathBuf = root.join(at);
            if let Some(parent) = link_path.parent() {
                fs::create_dir_all(parent).expect("link parent folder is created");
            }
            std::os::unix::fs::symlink(to, link_path.as_path()).expect("fixture link is created");
        }
    }
    for relative in string_list(record.get("unreadable")) {
        let target: PathBuf = root.join(relative.as_str());
        let permissions = fs::Permissions::from_mode(0o000);
        fs::set_permissions(target.as_path(), permissions).expect("fixture mode is set");
    }
}

/// What:
///  Create one disposable tree for a case and apply its recorded changes.
/// Why:
///  Each test owns its tree so no case can see another case's edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const temporary = await mkdtempDisposable(join(scratchParent, prefix));
/// await materializeCase(caseDir, temporary.path, record);
/// ```
pub fn materialize_case(
    case_dir: &Path,
    record: &Value,
) -> (tempfile::TempDir, PathBuf) {
    let temporary: tempfile::TempDir = tempfile::Builder::new()
        .prefix("split-scan-and-linter-rounds-")
        .tempdir_in(scratch_parent())
        .expect("disposable fixture directory is created");
    let root: PathBuf = temporary.path().to_path_buf();
    if let Some(base) = record.get("base").and_then(Value::as_str) {
        copy_tree(
            fixture_root().join("bases").join(base).as_path(),
            root.as_path(),
        );
    }
    let overlay: PathBuf = case_dir.join("files");
    if overlay.is_dir() {
        copy_tree(overlay.as_path(), root.as_path());
    }
    apply_request(record, root.as_path());
    return (temporary, root);
}

/// What:
///  Restore the modes of a case's unreadable paths after its operation ran.
/// Why:
///  A disposable tree's owner can then remove it cleanly after the assertions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const path of record.unreadable ?? []) await chmod(join(root, path), 0o600);
/// ```
pub fn restore_unreadable(
    root: &Path,
    record: &Value,
) {
    for relative in string_list(record.get("unreadable")) {
        let target: PathBuf = root.join(relative.as_str());
        if target.exists() {
            let permissions = fs::Permissions::from_mode(0o600);
            fs::set_permissions(target.as_path(), permissions).expect("fixture mode is restored");
        }
    }
}

// Collect every regular file under one folder as a relative slash path.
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

/// What:
///  Every regular file below one folder,
///  as relative slash paths in sorted order.
/// Why:
///  The index test checks that the committed corpus lists every data file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await walkFiles(root)).sort();
/// ```
pub fn all_files_under(root: &Path) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    collect_files(root, root, &mut found);
    found.sort();
    return found;
}
