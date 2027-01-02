//! What:
//!  Controls of the shared rule library:
//!  the same folder and library file for a repeated run,
//!  a separate target folder for a run beside another,
//!  one library build for all of them,
//!  and another library path when a source file of the rule changes.
//! Why:
//!  The shared folder must be warm for later runs and independent for parallel runs,
//!  while a changed rule must never load an old build.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a changed rule source changes the library path', () => { ... });
//! ```

use super::{
    SharedRun,
    prepare_shared_run,
};
use crate::closure::closure_shared_hash::library_content_hash;
use crate::closure::closure_stub_support::{
    Scenario,
    scenario,
};
use crate::test_scratch::scratch_root;
use std::{
    ffi::OsStr,
    path::PathBuf,
    sync::atomic::{
        AtomicU64,
        Ordering,
    },
    time::{
        Duration,
        SystemTime,
        UNIX_EPOCH,
    },
};

/// A process-wide sequence for unique fixture directory names.
static SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// What:
///  A directory holding one library package with a source file.
/// Why:
///  The hash covers the manifest and source files,
///  and each case removes its own tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Fixture { readonly path: Path; }
/// ```
struct Fixture {
    /// The root directory of this case.
    path: PathBuf,
}

impl Fixture {
    /// Create the root and its library package.
    fn new() -> Fixture {
        let sequence: u64 = SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let path: PathBuf = scratch_root().join(format!(
            "closure shared library {}-{sequence}",
            std::process::id()
        ));
        std::fs::create_dir_all(path.join("library").join("src"))
            .expect("the library fixture folder is made");
        std::fs::write(path.join("library").join("Cargo.toml"), "[package]\n")
            .expect("the library manifest is written");
        std::fs::write(
            path.join("library").join("src").join("lib.rs"),
            "pub fn one() {}\n",
        )
        .expect("the library source is written");
        return Fixture {
            path,
        };
    }
}

impl Drop for Fixture {
    /// Remove this case's root,
    /// also after a failed assertion.
    fn drop(&mut self) {
        let _removed: std::io::Result<()> = std::fs::remove_dir_all(&self.path);
    }
}

/// What:
///  One fixed clock reading for the folder calls.
/// Why:
///  The folder choice takes the time as an input so no test waits a real day.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOW = new Date(1_000_000_000 * 1000);
/// ```
fn now() -> SystemTime {
    return UNIX_EPOCH + Duration::from_secs(1_000_000_000);
}

/// What:
///  Prepare one shared run against the stub cargo.
/// Why:
///  The same call shape as the closure step uses is what these controls measure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepare(fixture: Fixture, stub: Scenario, root: Path): SharedRun;
/// ```
fn prepare(
    fixture: &Fixture,
    stub: &Scenario,
    root: &std::path::Path,
) -> SharedRun {
    return prepare_shared_run(
        root,
        stub.cargo.as_path(),
        fixture.path.join("library").as_path(),
        "nightly-fixture",
        OsStr::new(""),
        now(),
    )
    .expect("the shared run is prepared");
}

/// What:
///  Repeated runs share a target folder and one built library,
///  and a run beside another takes the next target folder.
/// Why:
///  That is the whole result of the change:
///  the warm folder is reused in turn,
///  side-by-side runs do not wait on one folder,
///  and the library is built once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('runs share a warm folder and build the library once', () => { ... });
/// ```
#[test]
fn runs_share_a_warm_folder_and_build_the_library_once() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&[]);
    let root: PathBuf = fixture.path.join("closure");
    let first: SharedRun = prepare(&fixture, &stub, root.as_path());
    let second: SharedRun = prepare(&fixture, &stub, root.as_path());
    assert_eq!(first.target_folder, root.join("nightly-fixture").join("0"));
    assert_eq!(second.target_folder, root.join("nightly-fixture").join("1"));
    assert_eq!(first.library_path, second.library_path);
    assert!(first.library_path.is_file());
    let library_name: String = first
        .library_path
        .file_name()
        .expect("the library has a file name")
        .to_string_lossy()
        .into_owned();
    assert!(library_name.contains("@nightly-fixture"), "{library_name}");
    let builds: usize = stub
        .calls()
        .iter()
        .filter(|call| return call.starts_with("build|"))
        .count();
    assert_eq!(builds, 1, "{:?}", stub.calls());
    let library_path: PathBuf = second.library_path.clone();
    drop(first);
    drop(second);
    let again: SharedRun = prepare(&fixture, &stub, root.as_path());
    assert_eq!(again.target_folder, root.join("nightly-fixture").join("0"));
    assert_eq!(again.library_path, library_path);
    let builds_after: usize = stub
        .calls()
        .iter()
        .filter(|call| return call.starts_with("build|"))
        .count();
    assert_eq!(builds_after, 1, "{:?}", stub.calls());
}

/// What:
///  A changed source file of the rule gives another library path.
/// Why:
///  The hash is in the folder name,
///  so a changed rule cannot be answered by the old build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a changed rule file gives another library path', () => { ... });
/// ```
#[test]
fn a_changed_rule_file_gives_another_library_path() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&[]);
    let root: PathBuf = fixture.path.join("closure");
    let first: SharedRun = prepare(&fixture, &stub, root.as_path());
    let first_path: PathBuf = first.library_path.clone();
    drop(first);
    std::fs::write(
        fixture.path.join("library").join("src").join("lib.rs"),
        "pub fn two() {}\n",
    )
    .expect("the changed source is written");
    let second: SharedRun = prepare(&fixture, &stub, root.as_path());
    assert_ne!(first_path, second.library_path);
    assert_ne!(
        first_path.parent(),
        second.library_path.parent(),
        "the library folders differ by the hash"
    );
    assert!(second.library_path.is_file());
    assert!(first_path.is_file(), "nothing deletes the old build");
}

/// What:
///  The hash ignores a file of the package that never goes into its build.
/// Why:
///  Editing a test or README of the rule must not force a new library folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a test file of the rule does not change the hash', () => { ... });
/// ```
#[test]
fn a_non_build_file_does_not_change_the_hash() {
    let fixture: Fixture = Fixture::new();
    let library: PathBuf = fixture.path.join("library");
    let before: String = library_content_hash(library.as_path()).expect("the first hash");
    std::fs::create_dir_all(library.join("tests")).expect("the tests folder");
    std::fs::write(library.join("tests").join("ui.rs"), "fn test() {}\n")
        .expect("the test file is written");
    let after: String = library_content_hash(library.as_path()).expect("the second hash");
    assert_eq!(before, after);
}
