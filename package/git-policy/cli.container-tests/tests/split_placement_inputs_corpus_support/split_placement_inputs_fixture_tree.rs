//! What:
//!  Disposable fixture-tree helpers for the split placement input corpus.
//! Why:
//!  Every tree case copies its committed files into a folder of its own,
//!  strips `.fixture` from stored samples and creates the recorded links,
//!  so tests never read the host checkout's TypeScript or source tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixture = await materializeTree({ caseName });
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
///  The root holding the committed split-placement-input fixtures.
/// Why:
///  Tests read only this repository fixture folder at run time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(manifestDir, 'fixtures/split-placement-inputs');
/// ```
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/split-placement-inputs");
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
pub fn scratch_parent() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("package target directory is created");
    return parent;
}

/// What:
///  Read one captured fixture JSON file.
/// Why:
///  Pure cases and index checks compare parsed JSON values.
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

/// Copy one fixture folder into a disposable folder,
/// stripping `.fixture` from stored samples and skipping the top case file.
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
        let target_path: PathBuf = to.join(target_name.as_str());
        let file_type = entry.file_type().expect("fixture entry type is readable");
        if file_type.is_dir() {
            copy_tree(source_path.as_path(), target_path.as_path(), false);
        } else if file_type.is_file() {
            let bytes: Vec<u8> = fs::read(source_path.as_path()).expect("fixture file is readable");
            fs::write(target_path.as_path(), bytes).expect("fixture file is written");
        }
    }
}

/// What:
///  Create one disposable tree and its recorded symbolic links.
/// Why:
///  Tests run the Rust readers against the same tree shape the TypeScript
///  capture used,
///  with links created from the case record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { tempDir, root, caseRecord } = await materializeTree(caseName);
/// ```
pub fn materialize_tree(case_name: &str) -> (tempfile::TempDir, PathBuf, Value) {
    // The disposable directory and its root path.
    let temporary: tempfile::TempDir =
        tempfile::tempdir_in(scratch_parent()).expect("disposable fixture directory is created");
    let root: PathBuf = temporary.path().to_path_buf();
    // The committed case folder and its case record.
    let case_directory: PathBuf = fixture_root().join("trees").join(case_name);
    let case: Value = read_fixture_json(format!("trees/{case_name}/case.json").as_str());
    copy_tree(case_directory.as_path(), root.as_path(), true);
    // The symbolic links the case records, relative to their parent folder.
    if let Some(links) = case["links"].as_array() {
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
pub fn all_files_under(root: &Path) -> Vec<String> {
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
