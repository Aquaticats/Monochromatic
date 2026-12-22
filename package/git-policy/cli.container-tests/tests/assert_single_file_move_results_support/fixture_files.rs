//! What:
//!  Loads one committed single-file-move fixture case and materializes its base tree.
//! Why:
//!  The capture stores inert `.fixture` files and symlink metadata,
//!  so each test copies them into a disposable folder under the package target.

/// Import filesystem operations and Unix symlink creation.
use std::fs;
/// Import Unix symlink calls.
use std::os::unix::fs::symlink;
/// Import path types.
use std::path::Path;
use std::path::PathBuf;
/// Import JSON value reading.
use serde_json::Value;
/// Import temporary directories.
use tempfile::TempDir;

/// What:
///  One replayed case with every compared outcome and its disposable root kept alive.
/// Why:
///  Tests read files from the root after the comparison,
///  and dropping the temporary directory early would remove them.
pub struct ReplayedCase {
    /// The disposable fixture root kept alive for later file assertions.
    pub _temp: TempDir,
    /// The disposable root as text.
    pub root: String,
    /// The normalized outcome the Rust run produced.
    pub outcome: Value,
    /// The committed case JSON including its expected outcome.
    pub case: Value,
}

/// The root of the committed single-file-move result fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(import.meta.dirname, 'fixtures/assert-single-file-move-results')
/// ```
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/assert-single-file-move-results");
}

/// The package target directory disposable fixtures stand under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(crateRoot, 'target')
/// ```
pub fn scratch_parent() -> PathBuf {
    // The package target folder.
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("package target directory is created");
    return parent;
}

/// Read the stand-in Git hash recorded in the fixture manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAND_IN_HASH = '0123456789abcdef0123456789abcdef01234567';
/// ```
pub fn stand_in_hash() -> String {
    // The manifest text.
    let text: String = fs::read_to_string(fixture_root().join("fixture.json"))
        .expect("fixture manifest is readable");
    // The manifest JSON value.
    let manifest: Value = serde_json::from_str(text.as_str()).expect("fixture manifest is valid JSON");
    return manifest
        .get("standInHash")
        .and_then(Value::as_str)
        .expect("fixture manifest names the stand-in hash")
        .to_string();
}

/// Read one committed case JSON file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile(join(fixtureRoot, 'cases', name, 'case.json'), 'utf8'));
/// ```
pub fn load_case(case_name: &str) -> Value {
    // The case file's path.
    let path: PathBuf = fixture_root().join("cases").join(case_name).join("case.json");
    // The case file's text.
    let text: String = fs::read_to_string(path).expect("case file is readable");
    return serde_json::from_str(text.as_str()).expect("case file is valid JSON");
}

/// Strip the inert `.fixture` suffix from one materialized file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// name.endsWith('.fixture') ? name.slice(0, -'.fixture'.length) : name;
/// ```
fn materialized_name(name: &str) -> String {
    return match name.strip_suffix(".fixture") {
        Some(stem) => stem.to_string(),
        None => name.to_string(),
    };
}

/// Copy one base fixture file under its materialized name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFile(dest, readFile(source));
/// ```
fn copy_fixture_file(
    source: &Path,
    dest: &Path,
) {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).expect("fixture parent directory is created");
    }
    // The fixture bytes copied unchanged.
    let bytes: Vec<u8> = fs::read(source).expect("fixture file is readable");
    fs::write(dest, bytes).expect("materialized fixture file is written");
}

/// Copy one base fixture tree into a disposable root,
/// skipping its link metadata and stripping inert suffixes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// copyTree(join(fixtureRoot, 'bases', baseName), root);
/// ```
fn copy_base_tree(
    source: &Path,
    root: &Path,
) {
    // The directory entries of this base folder.
    let entries = fs::read_dir(source).expect("fixture directory is readable");
    for entry_result in entries {
        // One directory entry.
        let entry = entry_result.expect("fixture entry is readable");
        // The entry's own source path.
        let path: PathBuf = entry.path();
        // The entry's own file name.
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name == "meta.json.fixture" {
            continue;
        }
        // The materialized entry name.
        let target_name: String = materialized_name(name.as_str());
        // The destination path in the disposable tree.
        let dest: PathBuf = root.join(target_name);
        if entry
            .file_type()
            .expect("fixture entry type is readable")
            .is_dir()
        {
            fs::create_dir_all(dest.as_path()).expect("fixture directory is created");
            copy_base_tree(path.as_path(), dest.as_path());
        } else {
            copy_fixture_file(path.as_path(), dest.as_path());
        }
    }
}

/// Create the symlinks named by one base fixture's metadata file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const link of meta.links) symlink(link.target, join(root, link.path), 'dir');
/// ```
fn create_base_links(
    base: &Path,
    root: &Path,
) {
    // The metadata file's text.
    let text: String = fs::read_to_string(base.join("meta.json.fixture"))
        .expect("fixture link metadata is readable");
    // The metadata JSON value.
    let meta: Value = serde_json::from_str(text.as_str()).expect("fixture metadata is valid JSON");
    if let Some(links) = meta.get("links").and_then(Value::as_array) {
        for link in links {
            // The link's path under the fixture root.
            let path: &str = link
                .get("path")
                .and_then(Value::as_str)
                .expect("link path is text");
            // The link's target spelling.
            let target: &str = link
                .get("target")
                .and_then(Value::as_str)
                .expect("link target is text");
            // The link's full path in the disposable root.
            let full: PathBuf = root.join(path);
            if let Some(parent) = full.parent() {
                fs::create_dir_all(parent).expect("link parent directory is created");
            }
            symlink(target, full.as_path()).expect("fixture symlink is created");
        }
    }
}

/// Write one overlay file's text with its parent folders created.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdir(dirname(join(root, path)), { recursive: true }); writeFile(join(root, path), text);
/// ```
fn write_overlay_file(
    root: &Path,
    path: &str,
    text: &str,
) {
    // The overlay file's destination path.
    let full: PathBuf = root.join(path);
    if let Some(parent) = full.parent() {
        fs::create_dir_all(parent).expect("overlay parent directory is created");
    }
    fs::write(full.as_path(), text).expect("overlay file is written");
}

/// Create one disposable folder under the package target directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join(target, prefix));
/// ```
pub fn disposable_temp(prefix: &str) -> TempDir {
    return tempfile::Builder::new()
        .prefix(&format!("assert-single-file-move-results-{prefix}-"))
        .tempdir_in(scratch_parent())
        .expect("disposable fixture directory is created");
}

/// Materialize one base fixture and apply the case's overlay files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = mkdtemp(...); copyBaseTree(base, root); applyOverlay(case, root);
/// ```
pub fn materialize_case(case: &Value) -> (TempDir, String) {
    // The disposable case folder.
    let temp: TempDir = tempfile::Builder::new()
        .prefix("assert-single-file-move-results-")
        .tempdir_in(scratch_parent())
        .expect("disposable case directory is created");
    // The base fixture's name.
    let base_name: &str = case
        .get("fixture")
        .and_then(Value::as_str)
        .expect("case names its base fixture");
    // The committed base folder.
    let base: PathBuf = fixture_root().join("bases").join(base_name);
    copy_base_tree(base.as_path(), temp.path());
    create_base_links(base.as_path(), temp.path());
    if let Some(overlay) = case.get("overlay").and_then(Value::as_object) {
        for (path, content) in overlay {
            // The overlay file's text.
            let text: &str = content.as_str().expect("overlay content is text");
            write_overlay_file(temp.path(), path.as_str(), text);
        }
    }
    // The disposable root as text.
    let root: String = temp.path().to_string_lossy().into_owned();
    return (temp, root);
}
