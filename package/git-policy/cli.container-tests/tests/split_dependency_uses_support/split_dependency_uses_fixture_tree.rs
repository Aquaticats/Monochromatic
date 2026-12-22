//! What:
//!  Disposable fixture-tree materialization for the split dependency uses
//!  corpus.
//! Why:
//!  Every tree case copies its committed base into a folder of its own,
//!  strips the `.fixture` suffix from sample Rust and manifest files,
//!  and applies the recorded unreadable mode.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { temporary, root, caseRecord } = materializeCase(caseName);
//! ```

/// Import JSON values for case records.
use serde_json::Value;
/// Import filesystem operations for fixture copies and permissions.
use std::fs;
/// Import Unix permission bits for unreadable fixture files.
use std::os::unix::fs::PermissionsExt;
/// Import path types for fixture roots and relative files.
use std::path::{
    Path,
    PathBuf,
};

/// The root holding the committed split dependency uses fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(manifestDir, 'fixtures/split-dependency-uses');
/// ```
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/split-dependency-uses");
}

// The package build directory where disposable trees are made.
//
// In TS you'd write (pseudocode):
// ```ts
// join(manifestDir, 'target', 'split-dependency-uses-fixtures');
// ```
fn scratch_parent() -> PathBuf {
    // What: The scratch parent beside the package build output.
    // Why:  Disposable trees never use `/tmp` or a shared host folder.
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("split-dependency-uses-fixtures");
    fs::create_dir_all(parent.as_path()).expect("fixture scratch parent is created");
    return parent;
}

/// Read one committed fixture JSON file as a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile(join(fixtureRoot, relative), 'utf8'));
/// ```
pub fn read_fixture_json(relative: &str) -> Value {
    // What: The committed fixture file's full path.
    // Why:  Every case and index file is read from this repository fixture folder only.
    let full: PathBuf = fixture_root().join(relative);
    // What: The fixture file's text.
    // Why:  serde_json parses the captured document from this text.
    let text: String = fs::read_to_string(full.as_path()).expect("fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is valid JSON");
}

// Copy one fixture folder into a disposable folder, stripping `.fixture` from
// every file and folder name.
//
// In TS you'd write (pseudocode):
// ```ts
// copyTree({ from, to, strip: '.fixture' });
// ```
fn copy_tree(
    from: &Path,
    to: &Path,
) {
    fs::create_dir_all(to).expect("fixture target folder is created");
    let entries = fs::read_dir(from).expect("fixture directory is readable");
    for entry_result in entries {
        // What: One directory entry of the fixture base.
        // Why:  Its file or folder type decides whether to copy or recurse.
        let entry = entry_result.expect("fixture entry is readable");
        // What: The stored entry name before suffix stripping.
        // Why:  A `.fixture` suffix is removed only from the copied name.
        let name: String = entry.file_name().to_string_lossy().into_owned();
        // What: The materialized entry name.
        // Why:  Sample Rust and manifest files become their real names in the disposable tree.
        let target_name: String = match name.strip_suffix(".fixture") {
            Some(stripped) => stripped.to_string(),
            None => name,
        };
        // What: The source entry's path.
        // Why:  Its bytes are copied without modification.
        let source_path: PathBuf = entry.path();
        // What: The destination entry's path.
        // Why:  All copied files stay under this case's disposable root.
        let target_path: PathBuf = to.join(target_name.as_str());
        // What: The source entry's file type.
        // Why:  Folders recurse while regular files copy.
        let file_type = entry.file_type().expect("fixture entry type is readable");
        if file_type.is_dir() {
            copy_tree(source_path.as_path(), target_path.as_path());
        } else if file_type.is_file() {
            // What: The fixture file's raw bytes.
            // Why:  Bytes stay unchanged through the materialization.
            let bytes: Vec<u8> = fs::read(source_path.as_path()).expect("fixture file is readable");
            fs::write(target_path.as_path(), bytes).expect("fixture file is written");
        }
    }
}

// The strings of one JSON array field.
//
// In TS you'd write (pseudocode):
// ```ts
// (value as string[]) ?? [];
// ```
pub fn string_list(value: &Value) -> Vec<String> {
    // What: The strings found so far.
    // Why:  Each request array is read in committed order.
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

// Set one fixture file to a mode no read may pass.
//
// In TS you'd write (pseudocode):
// ```ts
// await chmod(path, 0o000);
// ```
fn make_unreadable(path: &Path) {
    // What: The zero permission bits.
    // Why:  A standing manifest with unreadable bytes reaches the rejection path.
    let permissions = fs::Permissions::from_mode(0o000);
    fs::set_permissions(path, permissions).expect("fixture mode is set");
}

// Restore a fixture file so its disposable folder can be removed.
//
// In TS you'd write (pseudocode):
// ```ts
// await chmod(path, 0o600);
// ```
fn restore_one_readable(path: &Path) {
    // What: The readable owner permission bits.
    // Why:  Cleanup must be able to remove the unreadable fixture file.
    let permissions = fs::Permissions::from_mode(0o600);
    fs::set_permissions(path, permissions).expect("fixture mode is restored");
}

/// Restore every unreadable path a case request recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const path of request.unreadable ?? []) await chmod(root + path, 0o600);
/// ```
pub fn restore_unreadable(
    case: &Value,
    root: &Path,
) {
    for relative in string_list(&case["request"]["unreadable"]) {
        // What: The materialized file whose mode was changed.
        // Why:  Only an existing file is restored.
        let target: PathBuf = root.join(relative.as_str());
        if target.is_file() {
            restore_one_readable(target.as_path());
        }
    }
}

/// Materialize one case name into a disposable folder.
///
/// What:
///  copies the case request's base tree and applies its unreadable paths.
/// Why:
///  Tests run the Rust port against the same tree shape the TypeScript
///  capture used,
///  never the host checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { temporary, root, caseRecord } = materializeCase(caseName);
/// ```
pub fn materialize_case(case_name: &str) -> (tempfile::TempDir, PathBuf, Value) {
    // What: The disposable folder this case owns.
    // Why:  It is removed when the test case ends.
    let temporary: tempfile::TempDir = tempfile::Builder::new()
        .prefix("split-dependency-uses-")
        .tempdir_in(scratch_parent())
        .expect("disposable fixture directory is created");
    // What: The materialized tree's root path.
    // Why:  Every request path is relative to this disposable root.
    let root: PathBuf = temporary.path().to_path_buf();
    // What: The committed case record.
    // Why:  Its request and expected answer drive the comparison.
    let case: Value = read_fixture_json(format!("cases/{case_name}.json").as_str());
    let request: &Value = &case["request"];
    if let Some(base) = request["base"].as_str() {
        // What: The committed base tree for this request.
        // Why:  The whole base is copied before any reading runs.
        let base_path: PathBuf = fixture_root().join("bases").join(base);
        copy_tree(base_path.as_path(), root.as_path());
    }
    for relative in string_list(&request["unreadable"]) {
        make_unreadable(root.join(relative.as_str()).as_path());
    }
    return (temporary, root, case);
}
