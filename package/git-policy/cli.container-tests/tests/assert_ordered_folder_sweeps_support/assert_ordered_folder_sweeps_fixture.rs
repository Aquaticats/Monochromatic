//! What:
//!  Materializes one committed assert-ordered-folder-sweeps base and its case overlay.
//! Why:
//!  The corpus keeps inert `.fixture` bytes and external directory metadata,
//!  so tests copy and assemble them only inside a disposable folder under the package target.

/// Import filesystem operations.
use std::fs;
/// Import symlink creation for case links and base metadata.
use std::os::unix::fs::symlink;
/// Import owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import JSON value reading.
use serde_json::Value;
/// Import temporary directories.
use tempfile::TempDir;

/// What:
///  The root of the committed assert-ordered-folder-sweeps fixtures.
///  Its sibling a relative path would depend on the test process's directory.
/// Why:
///  Every case,
///  base and expected snapshot is found beneath this fixture folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(import.meta.dirname, 'fixtures/assert-ordered-folder-sweeps')
/// ```
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/assert-ordered-folder-sweeps");
}

/// What:
///  The package target folder disposable fixtures stand under.
///  Its sibling the system temporary folder would ignore the package's own scratch place.
/// Why:
///  The package keeps its disposable fixture directories under its build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(crateRoot, 'target')
/// ```
pub fn scratch_parent() -> PathBuf {
    // What: The package target directory path.
    // Why: Tempdirs created inside it stay beside the crate's build outputs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = join(crateRoot, 'target');
    // ```
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("package target directory is created");
    return parent;
}

/// What:
///  Read one committed case JSON file under `cases/`.
///  Its sibling embedded fixture text would make the JSON source harder to edit.
/// Why:
///  The committed case file is the durable oracle for one command run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(join(fixtureRoot, 'cases', name + '.json'), 'utf8'));
/// ```
pub fn load_case(case_name: &str) -> Value {
    // What: The case file's path.
    // Why: Every case stands directly under the fixture cases folder by its name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(fixtureRoot, 'cases', `${caseName}.json`);
    // ```
    let path: PathBuf = fixture_root()
        .join("cases")
        .join(format!("{case_name}.json"));
    // What: The case file's whole text.
    // Why: JSON parsing reads the stored bytes without normalization.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(path, 'utf8');
    // ```
    let text: String = fs::read_to_string(path.as_path()).expect("case file is readable");
    return serde_json::from_str(text.as_str()).expect("case file is valid JSON");
}

/// What:
///  Strip the inert `.fixture` suffix from one materialized file name.
///  Its sibling a pattern match would keep the suffix on files without the marker.
/// Why:
///  Rust sources and manifests carry the suffix in the repository and lose it in the disposable copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// name.endsWith('.fixture') ? name.slice(0, -'.fixture'.length) : name
/// ```
fn materialized_name(name: &str) -> String {
    return match name.strip_suffix(".fixture") {
        Some(stem) => stem.to_string(),
        None => name.to_string(),
    };
}

/// What:
///  Copy one fixture tree into a disposable directory,
///  stripping inert suffixes and preserving file bytes.
///  Its sibling copying with a formatter would change the captured fixture bytes.
/// Why:
///  The command tests must read exactly the bytes the corpus committed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// copyTree(source, root);
/// ```
fn copy_tree(
    source: &Path,
    root: &Path,
) {
    // What: The entries in this source directory.
    // Why: Each entry is copied by its own kind and materialized name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of readdirSync(source, { withFileTypes: true })) { ... }
    // ```
    let entries = fs::read_dir(source).expect("fixture directory is readable");
    for entry_result in entries {
        // What: One directory entry of the fixture tree.
        // Why: Its type and name decide how the materialized copy is written.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = ...;
        // ```
        let entry = entry_result.expect("fixture entry is readable");
        // What: The entry's full source path.
        // Why: Regular files are read from this path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = entry.path();
        // ```
        let path: PathBuf = entry.path();
        // What: The entry's own name in the source tree.
        // Why: The name determines whether the inert suffix is stripped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = entry.fileName();
        // ```
        let name: String = entry.file_name().to_string_lossy().into_owned();
        // What: The destination path in the disposable tree.
        // Why: Each copied entry lands under its materialized name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = join(root, materializedName(name));
        // ```
        let target: PathBuf = root.join(materialized_name(name.as_str()));
        // What: The entry's file type without following links.
        // Why: Directories and regular files are copied differently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const type = lstatSync(path);
        // ```
        let file_type = entry.file_type().expect("fixture entry type is readable");
        if file_type.is_dir() {
            fs::create_dir_all(target.as_path()).expect("fixture directory is created");
            copy_tree(path.as_path(), target.as_path());
        } else if file_type.is_symlink() {
            // What: The link's target spelling.
            // Why: A fixture symlink must point to the same relative target after copying.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // symlinkSync(readlinkSync(path), target);
            // ```
            let link_target: PathBuf =
                fs::read_link(path.as_path()).expect("fixture symlink target is readable");
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).expect("fixture link parent directory is created");
            }
            symlink(link_target.as_path(), target.as_path()).expect("fixture symlink is created");
        } else {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).expect("fixture parent directory is created");
            }
            // What: The fixture file's exact bytes.
            // Why: The command tests must see the committed fixture bytes unchanged.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // writeFileSync(target, readFileSync(path));
            // ```
            let bytes: Vec<u8> = fs::read(path.as_path()).expect("fixture file is readable");
            fs::write(target.as_path(), bytes).expect("materialized fixture file is written");
        }
    }
}

/// What:
///  Create the directories and links one base metadata file names.
///  Its sibling ignoring directories would lose empty `uses/` folders a fixture needs.
/// Why:
///  The placement and sweep walkers expect the base's links and folders to exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const link of meta.links ?? []) symlinkSync(link.target, join(root, link.path));
/// for (const dir of meta.directories ?? []) mkdirSync(join(root, dir), { recursive: true });
/// ```
fn create_base_metadata(
    base_name: &str,
    root: &Path,
) {
    // What: The base fixture's external metadata file path.
    // Why: It records links and directories an empty folder cannot carry in Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metaPath = join(fixtureRoot, 'bases', `${baseName}.meta.json`);
    // ```
    let meta_path: PathBuf = fixture_root()
        .join("bases")
        .join(format!("{base_name}.meta.json"));
    // What: The metadata file's text.
    // Why: Its JSON value names each link and directory to create.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(metaPath, 'utf8');
    // ```
    let text: String = fs::read_to_string(meta_path.as_path()).expect("fixture metadata is readable");
    // What: The parsed metadata JSON value.
    // Why: The links and directories lists are read from this object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const meta = JSON.parse(text);
    // ```
    let meta: Value = serde_json::from_str(text.as_str()).expect("fixture metadata is valid JSON");
    create_links(meta.get("links"), root);
    create_directories(meta.get("directories"), root);
}

/// What:
///  Create every symlink a metadata `links` list names.
///  Its sibling creating every link as a file would follow the link target.
/// Why:
///  A fixture can place a relative `uses/` link without copying its target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const link of links) symlink(link.target, join(root, link.path));
/// ```
fn create_links(
    links: Option<&Value>,
    root: &Path,
) {
    let entries = match links.and_then(Value::as_array) {
        Some(found) => found,
        None => return,
    };
    for link in entries {
        // What: The link's relative path under the fixture root.
        // Why: The symlink is created at this materialized path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const relative = link.path;
        // ```
        let relative: &str = link
            .get("path")
            .and_then(Value::as_str)
            .expect("fixture link path is text");
        // What: The target spelling the link points at.
        // Why: Relative targets stay valid after the base is copied.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = link.target;
        // ```
        let target: &str = link
            .get("target")
            .and_then(Value::as_str)
            .expect("fixture link target is text");
        // What: The link's full path in the disposable root.
        // Why: Its parent folder must stand before the symlink is created.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const full = join(root, relative);
        // ```
        let full: PathBuf = root.join(relative);
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).expect("fixture link parent directory is created");
        }
        symlink(target, full.as_path()).expect("fixture symlink is created");
    }
}

/// What:
///  Create every directory a metadata `directories` list names.
///  Its sibling ignoring directories would lose empty fixture folders.
/// Why:
///  Empty `decided/` and `uses/` folders are part of the command's fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const directory of directories) mkdirSync(join(root, directory), { recursive: true });
/// ```
fn create_directories(
    directories: Option<&Value>,
    root: &Path,
) {
    let entries = match directories.and_then(Value::as_array) {
        Some(found) => found,
        None => return,
    };
    for directory in entries {
        // What: One relative directory path the fixture lists.
        // Why: An empty directory cannot be copied from Git without this metadata.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // mkdirSync(join(root, directory), { recursive: true });
        // ```
        let relative: &str = directory
            .as_str()
            .expect("fixture directory path is text");
        fs::create_dir_all(root.join(relative)).expect("fixture directory is created");
    }
}

/// What:
///  Write each overlay file a case names into the disposable fixture root.
///  Its sibling ignoring overlays would lose each case's extra input file.
/// Why:
///  A case reuses one base while adding or replacing the exact files it tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [path, text] of Object.entries(overlay ?? {})) writeFileSync(join(root, path), text);
/// ```
fn apply_overlay(
    case: &Value,
    root: &Path,
) {
    if let Some(overlay) = case.get("overlay").and_then(Value::as_object) {
        for (relative, content) in overlay {
            // What: The overlay file's text.
            // Why: The fixture executes against these exact materialized bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const text = content;
            // ```
            let text: &str = content.as_str().expect("overlay content is text");
            // What: The overlay file's destination path.
            // Why: Overlay paths are relative to the disposable fixture root.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const full = join(root, path);
            // ```
            let full: PathBuf = root.join(relative);
            if let Some(parent) = full.parent() {
                fs::create_dir_all(parent).expect("overlay parent directory is created");
            }
            fs::write(full.as_path(), text).expect("overlay file is written");
        }
    }
}

/// What:
///  Materialize one captured case's base and extras in a fresh disposable folder.
///  Its sibling a shared root would let two tests delete each other's fixtures.
/// Why:
///  Every captured case run owns one folder of its own under the package target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const temp = mkdtemp(join(target, 'assert-ordered-folder-sweeps-'));
/// copyTree(join(fixtureRoot, 'bases', base), temp);
/// createBaseMetadata(base, temp);
/// applyOverlay(case, temp);
/// ```
pub fn materialize_case(case: &Value) -> TempDir {
    // What: The disposable case folder.
    // Why: Its unique prefix and target place keep this case isolated.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const temp = mkdtemp(join(target, 'assert-ordered-folder-sweeps-'));
    // ```
    let temp: TempDir = tempfile::Builder::new()
        .prefix("assert-ordered-folder-sweeps-")
        .tempdir_in(scratch_parent())
        .expect("disposable case directory is created");
    // What: The base fixture's name.
    // Why: The case names which committed base tree it starts from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const baseName = case.base;
    // ```
    let base_name: &str = case
        .get("base")
        .and_then(Value::as_str)
        .expect("case names its base fixture");
    // What: The committed base fixture folder.
    // Why: Its files and metadata are copied into the disposable root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const baseSource = join(fixtureRoot, 'bases', baseName);
    // ```
    let base_source: PathBuf = fixture_root().join("bases").join(base_name);
    copy_tree(base_source.as_path(), temp.path());
    create_base_metadata(base_name, temp.path());
    create_directories(case.get("directories"), temp.path());
    create_links(case.get("symlinks"), temp.path());
    apply_overlay(case, temp.path());
    return temp;
}
