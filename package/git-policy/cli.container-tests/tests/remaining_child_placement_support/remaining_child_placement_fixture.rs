//! What:
//!  Read the captured JSON fixtures of the remaining child placement tests and
//!  materialize their disposable fixture trees.
//! Why:
//!  Every case reads only committed JSON data and a fresh tree under the
//!  package build directory,
//!  never the host checkout's TypeScript or source tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixture = JSON.parse(await readFile(join(fixtureRoot, name), 'utf8'));
//! ```

/// Import JSON values for fixture records.
use serde_json::Value;
/// Import filesystem operations for disposable fixture trees.
use std::fs;
/// Import path types for roots and relative files.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The root holding the committed remaining child placement fixtures.
/// Why:
///  Tests resolve every fixture path from the package folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(manifestDir, 'tests/remaining_child_placement_support/fixtures/assert-split-child-placement');
/// ```
pub(super) fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("remaining_child_placement_support")
        .join("fixtures")
        .join("assert-split-child-placement");
}

/// What:
///  The package build directory where disposable fixture trees are made.
/// Why:
///  Scratch trees live beside the package's build output and never under
///  `/tmp` or a shared folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(manifestDir, 'target/remaining-child-placement-cases');
/// ```
pub(super) fn scratch_parent() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("remaining-child-placement-cases");
    fs::create_dir_all(parent.as_path()).expect("fixture scratch parent is created");
    return parent;
}

/// What:
///  Read one captured fixture JSON file.
/// Why:
///  The fixture trees and their captured TypeScript outputs are JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile(join(fixtureRoot, relative), 'utf8'));
/// ```
pub(super) fn read_fixture_json(relative: &str) -> Value {
    let full: PathBuf = fixture_root().join(relative);
    let text: String = fs::read_to_string(full.as_path()).expect("fixture JSON file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture JSON file is valid JSON");
}

/// What:
///  Materialize one fixture tree into a disposable folder.
/// Why:
///  Tests run only against this fresh tree and never the host checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { temporary, root } = materializeTree('declared_child_tree.json');
/// ```
pub(super) fn materialize_tree(fixture_name: &str) -> (tempfile::TempDir, PathBuf) {
    let temporary: tempfile::TempDir = tempfile::Builder::new()
        .prefix("remaining-child-placement-")
        .tempdir_in(scratch_parent())
        .expect("disposable fixture directory is created");
    let root: PathBuf = temporary.path().to_path_buf();
    let fixture: Value = read_fixture_json(fixture_name);
    let files = fixture["files"]
        .as_object()
        .expect("fixture files are an object");
    for (relative, value) in files {
        let text: &str = value.as_str().expect("fixture file text is a string");
        let full: PathBuf = root.join(relative.as_str());
        if let Some(parent) = full.parent() {
            fs::create_dir_all(parent).expect("fixture file directory is created");
        }
        fs::write(full.as_path(), text.as_bytes()).expect("fixture file is written");
    }
    return (temporary, root);
}

/// What:
///  The repository root this checkout holds.
/// Why:
///  The two TypeScript controls read this checkout's own allow list and links
///  rather than a fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REPOSITORY_ROOT = join(import.meta.dirname, '..', '..', '..', '..');
/// ```
pub(super) fn repository_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("..");
}

/// What:
///  The strings of one JSON array field in order.
/// Why:
///  Captured fixture entries and module chains compare as string lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.map((one) => String(one));
/// ```
pub(super) fn string_list(value: &Value) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if let Some(items) = value.as_array() {
        for item in items {
            out.push(
                item.as_str()
                    .expect("captured list item is text")
                    .to_string(),
            );
        }
    }
    return out;
}
