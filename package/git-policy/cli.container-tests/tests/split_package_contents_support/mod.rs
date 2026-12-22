//! What:
//!  Disposable fixture materialization and outcome normalization for the split package contents
//!  corpus.
//! Why:
//!  Every captured TypeScript case runs against a fresh tree of its own,
//!  strips `.fixture` from stored samples and compares one typed outcome.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixture = await materializeCase({ name });
//! ```

/// Import JSON value and object types for captured outcomes.
use serde_json::{
    Map,
    Value,
};
/// Import filesystem operations for fixture copies.
use std::fs;
/// Import path types for roots and relative files.
use std::path::{
    Path,
    PathBuf,
};

mod split_package_contents_outcome;

pub use split_package_contents_outcome::run_case;

/// What:
///  The root holding the committed split package contents fixtures.
/// Why:
///  Tests read only this repository fixture folder at run time.
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/split-package-contents");
}

/// What:
///  The package build directory where disposable trees are made.
/// Why:
///  Scratch trees live beside the package's build output and never under `/tmp`.
pub fn scratch_parent() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("package target directory is created");
    return parent;
}

/// What:
///  Build a JSON object from key and value pairs without an unwrapping macro.
/// Why:
///  Outcomes carry stable field names and the test avoids `serde_json::json!`.
pub fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        let _ = map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

/// What:
///  The captured success outcome object.
/// Why:
///  Every corpus case records either a success value or an error object.
pub fn success_outcome(value: Value) -> Value {
    return object_of(vec![("ok", Value::Bool(true)), ("value", value)]);
}

/// What:
///  The captured error outcome object.
/// Why:
///  The unreadable folder case rejects with an error name and message.
pub fn error_outcome(
    name: &str,
    message: &str
) -> Value {
    return object_of(vec![
        ("ok", Value::Bool(false)),
        (
            "error",
            object_of(vec![
                ("name", Value::String(name.to_string())),
                ("message", Value::String(message.to_string())),
            ]),
        ),
    ]);
}

/// What:
///  The strings of one JSON array field.
/// Why:
///  Requests store lists of libraries,
///  packages and relative source paths.
pub fn string_list(value: &Value) -> Vec<String> {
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

// Copy one directory tree into a disposable folder,
// stripping `.fixture` from each stored file name.
fn copy_tree(
    from: &Path,
    to: &Path
) {
    fs::create_dir_all(to).expect("fixture target folder is created");
    let entries = fs::read_dir(from).expect("fixture directory is readable");
    for entry_result in entries {
        let entry = entry_result.expect("fixture entry is readable");
        let path: PathBuf = entry.path();
        let target: PathBuf = if path.extension().is_some_and(|ext| return ext == "fixture") {
            to.join(path.file_stem().expect("fixture stem exists"))
        } else {
            to.join(entry.file_name())
        };
        let file_type = entry.file_type().expect("fixture entry type is readable");
        if file_type.is_dir() {
            copy_tree(path.as_path(), target.as_path());
        } else if file_type.is_file() {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).expect("fixture parent is created");
            }
            let bytes = fs::read(path.as_path()).expect("fixture file is readable");
            fs::write(target.as_path(), bytes).expect("fixture file is written");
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

// Make one fixture folder unreadable so its listing rejects.
fn make_unreadable(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let permissions = fs::Permissions::from_mode(0o000);
    fs::set_permissions(path, permissions).expect("fixture mode is set");
}

// Restore one fixture folder so its disposable tree can be removed.
fn make_readable(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let permissions = fs::Permissions::from_mode(0o755);
    fs::set_permissions(path, permissions).expect("fixture mode is restored");
}

// Materialize a case's base tree and overlay into a disposable folder.
fn materialize_case(case_name: &str) -> (tempfile::TempDir, PathBuf, Value) {
    // The committed case folder and its case record.
    let case_root: PathBuf = fixture_root().join("cases").join(case_name);
    let case_text: String =
        fs::read_to_string(case_root.join("case.json")).expect("case file is readable");
    let case: Value = serde_json::from_str(case_text.as_str()).expect("case file is valid JSON");
    // The request object whose base and overlay fields build the tree.
    let request: &Value = &case["request"];
    // The disposable folder and its materialized root.
    let temp = tempfile::Builder::new()
        .prefix("split-package-contents-")
        .tempdir_in(scratch_parent())
        .expect("disposable fixture folder is created");
    let root: PathBuf = temp.path().to_path_buf();
    if let Some(base) = request["base"].as_str() {
        let base_path: PathBuf = fixture_root().join("bases").join(base);
        if base_path.is_dir() {
            copy_tree(base_path.as_path(), root.as_path());
        }
    }
    for rel in string_list(&request["remove"]) {
        remove_path(root.join(rel.as_str()).as_path());
    }
    if request["files"].as_str() == Some("files") {
        let overlay: PathBuf = case_root.join("files");
        if overlay.is_dir() {
            copy_tree(overlay.as_path(), root.as_path());
        }
    }
    for rel in string_list(&request["unreadable"]) {
        make_unreadable(root.join(rel.as_str()).as_path());
    }
    return (temp, root, case);
}

/// What:
///  Every regular file below one folder as relative slash paths in sorted order.
/// Why:
///  The index control checks the committed corpus lists every fixture file.
pub fn all_files_under(root: &Path) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    collect_files(root, root, &mut found);
    found.sort();
    return found;
}

// Walk one folder and record each regular file's relative slash path.
fn collect_files(
    root: &Path,
    folder: &Path,
    found: &mut Vec<String>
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
