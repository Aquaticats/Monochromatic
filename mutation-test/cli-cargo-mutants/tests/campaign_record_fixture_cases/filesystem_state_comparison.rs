//! What:
//!  Setup materialization and filesystem state comparison for the fixture driver.
//! Why:
//!  Every captured case asserts the complete files,
//!  directories and observed modes the TypeScript left behind.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // assert files, dirs and modes deep equal
//! ```

/// What:
///  `BTreeMap` owns the observed and expected file maps keyed by normalized path.
///  Its sibling `HashMap` has unordered iteration,
///  which the comparison does not need.
/// Why:
///  File contents compare by normalized path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const files = new Map<string, string>();
/// ```
use std::collections::BTreeMap;
/// What:
///  `fs` supplies setup creation and observed state walking.
/// Why:
///  Both sides of the comparison are filesystem trees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { mkdir, readdir, readFile, writeFile } from 'node:fs/promises';
/// ```
use std::fs;
/// What:
///  `PermissionsExt` reads Unix permission bits from observed directories.
/// Why:
///  Attempt report directories must stay world-writable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // (await stat(path)).mode & 0o777
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
///  `Path` and `PathBuf` name the disposable case root and its observed files.
/// Why:
///  Setup and comparison walk the same directory tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const root = await mkdtempDisposable(...);
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `setup_case(root: &Path, setup: &serde_json::Value)` creates the directories and files a case names.
/// Why:
///  Every inert fixture starts from the same declarative setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // for (const dir of setup.dirs) await mkdir(join(root, dir), { recursive: true });
/// ```
pub fn setup_case(
    root: &Path,
    setup: &serde_json::Value,
) {
    // What: Create every directory listed in the setup.
    // Why:
    //  Fixture directories exist before the operation runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const relative of setup.dirs ?? []) await mkdir(join(root, relative), { recursive: true });
    // ```
    if let Some(dirs) = setup.get("dirs").and_then(serde_json::Value::as_array) {
        for relative in dirs {
            if let Some(relative_text) = relative.as_str() {
                fs::create_dir_all(root.join(relative_text)).expect("setup directory is created");
            }
        }
    }
    // What: Write every file listed in the setup as UTF-8 text.
    // Why:
    //  Fixture files hold lists,
    //  JSON records and stale entries the operation reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [relative, content] of Object.entries(setup.files ?? {})) { await mkdir(dirname(...), { recursive: true }); await writeFile(join(root, relative), content); }
    // ```
    if let Some(files) = setup.get("files").and_then(serde_json::Value::as_object) {
        for (relative, content) in files {
            let path = root.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("setup file parent is created");
            }
            let text = content.as_str().expect("setup file content is a string");
            fs::write(&path, text).expect("setup file is written");
        }
    }
    // What: Apply optional Unix permission modes named by the setup.
    // Why:
    //  A fixture may start from an observable directory mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [relative, mode] of Object.entries(setup.modes ?? {})) await chmod(join(root, relative), mode);
    // ```
    if let Some(modes) = setup.get("modes").and_then(serde_json::Value::as_object) {
        for (relative, mode_value) in modes {
            let path = root.join(relative);
            let mode = mode_value.as_u64().expect("setup mode is a number");
            let permissions = fs::Permissions::from_mode(mode as u32);
            fs::set_permissions(&path, permissions).expect("setup mode is applied");
        }
    }
}

/// What:
///  `collect_files(root: &Path, current: &Path, files: &mut BTreeMap<String, String>)` walks one tree into normalized file contents.
/// Why:
///  Corrected reports and evidence files are compared byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // walk root recursively and record relative path -> file text
/// ```
pub fn collect_files(
    root: &Path,
    current: &Path,
    files: &mut BTreeMap<String, String>,
) {
    // What: Read the current directory entries.
    // Why:
    //  Every entry is either a subdirectory to walk or a file to record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of await readdir(current, { withFileTypes: true })) { ... }
    // ```
    let entries = fs::read_dir(current).expect("observed directory is readable");
    for entry_result in entries {
        let entry = entry_result.expect("observed directory entry is readable");
        let path = entry.path();
        // What: Borrow the observed path relative to the disposable root.
        // Why:
        //  Normalized keys replace the root with `<root>`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const relative = path.relative(root, path);
        // ```
        let relative = path
            .strip_prefix(root)
            .expect("observed path is below root");
        let normalized = format!("<root>/{}", relative.to_string_lossy());
        // What: Check whether the entry is a directory.
        // Why:
        //  Nested directories are walked;
        //  files are read as text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (entry.isDirectory()) collectFiles(...); else files.set(normalized, await readFile(path, 'utf8'));
        // ```
        if path.is_dir() {
            collect_files(root, &path, files);
        } else {
            let bytes = fs::read(&path).expect("observed file is readable");
            let text = String::from_utf8(bytes).expect("observed file is UTF-8");
            files.insert(normalized, text);
        }
    }
}

/// What:
///  `collect_dirs(root: &Path, current: &Path, dirs: &mut Vec<String>)` walks one tree into normalized directory names.
/// Why:
///  Report composition creates or removes directories that fixtures record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // walk root recursively and record every directory path
/// ```
pub fn collect_dirs(
    root: &Path,
    current: &Path,
    dirs: &mut Vec<String>,
) {
    let entries = fs::read_dir(current).expect("observed directory is readable");
    for entry_result in entries {
        let entry = entry_result.expect("observed directory entry is readable");
        let path = entry.path();
        if path.is_dir() {
            let relative = path
                .strip_prefix(root)
                .expect("observed path is below root");
            dirs.push(format!("<root>/{}", relative.to_string_lossy()));
            collect_dirs(root, &path, dirs);
        }
    }
}

/// What:
///  `compare_filesystem(root: &Path, expected: &serde_json::Value, case_id: &str)` compares files,
///  directories and observed modes.
/// Why:
///  Every case asserts the complete filesystem state the TypeScript left behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // assert files, dirs and modes deep equal
/// ```
pub fn compare_filesystem(
    root: &Path,
    expected: &serde_json::Value,
    case_id: &str,
) {
    // What: Collect every file under the disposable root.
    // Why:
    //  Expected file contents are compared byte for byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = new Map();
    // ```
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    collect_files(root, root, &mut files);
    // What: Read the expected file map from the fixture outcome.
    // Why:
    //  Every recorded path and content must match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expectedFiles = expected.files ?? {};
    // ```
    let expected_files = expected
        .get("files")
        .and_then(serde_json::Value::as_object)
        .expect("expected files is an object");
    assert_eq!(
        files.len(),
        expected_files.len(),
        "file count differs in {case_id}: {files:?}"
    );
    for (path, expected_content) in expected_files {
        let expected_text = expected_content
            .as_str()
            .expect("expected file content is a string");
        match files.get(path) {
            Some(actual_text) => {
                assert_eq!(
                    actual_text, expected_text,
                    "file {path} differs in {case_id}"
                );
            }
            None => {
                panic!("case {case_id} did not write {path}");
            }
        }
    }
    // What: Collect every directory under the disposable root and sort the names.
    // Why:
    //  Directory order in the corpus is sorted path order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dirs = [];
    // ```
    let mut dirs: Vec<String> = Vec::new();
    collect_dirs(root, root, &mut dirs);
    dirs.sort();
    // What: Read the expected directory list from the fixture outcome.
    // Why:
    //  A missing or extra directory is a behavior difference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expectedDirs = [...(expected.dirs ?? [])].sort();
    // ```
    let expected_dir_values = expected
        .get("dirs")
        .and_then(serde_json::Value::as_array)
        .expect("expected dirs is an array");
    let mut expected_dirs: Vec<String> = Vec::new();
    for value in expected_dir_values {
        let text = value.as_str().expect("expected directory is a string");
        expected_dirs.push(text.to_owned());
    }
    expected_dirs.sort();
    assert_eq!(dirs, expected_dirs, "directory list differs in {case_id}");
    // What: Compare permission bits for the paths the fixture marks observable.
    // Why:
    //  New attempt report directories must stay world-writable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (expected.modes) for (const [path, mode] of Object.entries(expected.modes)) assert.equal(stat(path).mode & 0o777, mode);
    // ```
    if let Some(modes) = expected.get("modes").and_then(serde_json::Value::as_object) {
        for (path, mode_value) in modes {
            let relative = path
                .strip_prefix("<root>/")
                .expect("observed mode path is normalized");
            let actual_path: PathBuf = root.join(relative);
            let metadata = fs::metadata(&actual_path).expect("observed mode path exists");
            let actual_mode = metadata.permissions().mode() & 0o777;
            let expected_mode = mode_value.as_u64().expect("expected mode is a number");
            assert_eq!(
                u64::from(actual_mode),
                expected_mode,
                "mode of {path} differs in {case_id}"
            );
        }
    }
}
