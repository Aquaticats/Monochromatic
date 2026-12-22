//! What:
//!  Disposable copies of the committed fixture trees and the captured
//!  TypeScript outputs.
//! Why:
//!  Every case reads its own temporary tree,
//!  strips `.fixture` from committed sample names,
//!  and compares against the capture made from the TypeScript run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixture = await mkdtemp(join(homedir(), 'temp', 'agent', 'fixture-'));
//! ```

use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// The root holding every committed fixture tree of this package.
fn fixtures_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
}

/// The committed fixture folder of this suite.
pub fn new_fixture(name: &str) -> PathBuf {
    return fixtures_root().join("assert-library-autonomy").join(name);
}

/// One committed repair base used by the captured source-layout cases.
pub fn source_layout_base(name: &str) -> PathBuf {
    return fixtures_root().join("source-layout").join("bases").join(name);
}

/// The scratch parent under the package build folder.
fn scratch_parent() -> PathBuf {
    // What: The folder disposable copies are made under.
    // Why:  Fixtures never write to `/tmp` or any shared host folder.
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("assert-library-autonomy");
    fs::create_dir_all(parent.as_path()).expect("fixture scratch parent is created");
    return parent;
}

// Copy one fixture folder into a disposable tree, stripping the `.fixture`
// ending from every copied file or folder name.
//
// In TS you'd write (pseudocode):
// ```ts
// await copyTree(source, target, { stripSuffix: '.fixture' });
// ```
fn copy_fixture_tree(
    from: &Path,
    to: &Path,
) {
    fs::create_dir_all(to).expect("fixture target folder is created");
    let entries = fs::read_dir(from).expect("fixture source folder is readable");
    for listed in entries {
        // What: One entry of the committed fixture folder.
        // Why:  Its type decides whether the copy recurses or copies bytes.
        let entry = listed.expect("fixture entry is readable");
        // What: The entry name before suffix stripping.
        // Why:  Only names ending in `.fixture` lose that ending.
        let name: String = entry.file_name().to_string_lossy().into_owned();
        // What: The materialized entry name.
        // Why:  Sample sources become their real file names in the copy.
        let target_name: String = match name.strip_suffix(".fixture") {
            Some(stripped) => stripped.to_string(),
            None => name,
        };
        // What: The source and target paths of this entry.
        // Why:  The bytes and folder shape are copied unchanged apart from the name.
        let source_path: PathBuf = entry.path();
        let target_path: PathBuf = to.join(target_name.as_str());
        let kind = entry.file_type().expect("fixture entry type is readable");
        if kind.is_dir() {
            copy_fixture_tree(source_path.as_path(), target_path.as_path());
            continue;
        }
        if kind.is_file() {
            let _ = fs::copy(source_path.as_path(), target_path.as_path())
                .expect("fixture file is copied");
        }
    }
}

/// Copy one committed fixture tree into a disposable folder with its own name.
pub fn materialize_fixture(
    from: &Path,
    prefix: &str,
) -> (tempfile::TempDir, PathBuf) {
    // What: The disposable folder holding this case's tree.
    // Why:  Each test mutates only the tree it owns.
    let temporary: tempfile::TempDir = tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(scratch_parent())
        .expect("disposable fixture folder is created");
    // What: The tree root inside that folder.
    // Why:  Readers take the repository root, not the temp wrapper.
    let root: PathBuf = temporary.path().to_path_buf();
    copy_fixture_tree(from, root.as_path());
    return (temporary, root);
}

/// Read the TypeScript capture of the fixture readings.
fn expected_from_typescript() -> Value {
    // What: The committed capture file's path.
    // Why:  Every fixture expectation is compared against this one oracle.
    let path: PathBuf = new_fixture("expected-from-typescript.json");
    // What: The capture file's text.
    // Why:  serde_json parses it into the compared JSON values.
    let text: String = fs::read_to_string(path.as_path()).expect("capture file is readable");
    return serde_json::from_str(text.as_str()).expect("capture file is valid JSON");
}

/// One captured TypeScript fixture outcome by section and case name.
pub fn expected_entry(
    section: &str,
    case_name: &str,
) -> Value {
    // What: The whole capture document.
    // Why:  The requested entry is one member nested below section and case.
    let capture: Value = expected_from_typescript();
    let entry: &Value = &capture[section][case_name];
    assert!(
        !entry.is_null(),
        "the TypeScript capture holds {section}/{case_name}"
    );
    return entry.clone();
}
