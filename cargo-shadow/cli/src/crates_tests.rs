//! The unit tests of the crate-root discovery:
//! which folders of a catalog repository hold a crate root,
//! and the lockfile snapshots taken of them.

use std::fs;
use std::path::PathBuf;

use crate::constants::{
    LOCKFILE_NAME,
    MANIFEST_NAME,
};
use crate::crates::{
    CATALOG_ROOT_CRATE_DIR,
    LockSnapshot,
    first_without_a_manifest,
    locked_crate_dirs,
    read_locks,
    restore_locks,
};
use crate::test_scratch::scratch;

/// The manifest text every fixture writes;
/// the discovery reads the manifest's presence and never its contents.
const MANIFEST: &str = "[package]\nname = \"fixture\"\nversion = \"0.0.0\"\n";

/// The lockfile text of the crate at the catalog root,
/// and the text a restore puts back there.
const LOCK: &str = "# satisfied\nversion = 4\n";

/// The crate the folder `package/a/one` holds.
const TWO_LEVEL: &str = "package/a/one";

/// The crate the folder `package/a/one/sub` holds.
const THREE_LEVEL: &str = "package/a/one/sub";

/// A lockfile one level below `package/`,
/// which is no crate root because the walk reads two and three levels and not one.
const ONE_LEVEL_LOCK: &str = "package/a/Cargo.lock";

/// A lockfile two levels below `package/` whose folder the walk never enters.
const IN_A_SKIPPED_DIRECTORY_LOCK: &str = "package/target/two/Cargo.lock";

/// The lockfile of one crate root below `package/`,
/// whose text names the crate it came from.
fn lockfile_at(crate_dir: &str) -> (String, String) {
    return (
        format!("{crate_dir}/{LOCKFILE_NAME}"),
        format!("# the lockfile of {crate_dir}\nversion = 4\n"),
    );
}

/// A repository holding exactly the named files,
/// each at a path relative to the repository's top,
/// inside a scratch folder of its own.
fn repository(files: &[(String, String)]) -> tempfile::TempDir {
    let root = scratch();
    for (path, text) in files {
        let file: PathBuf = root.path().join(path);
        fs::create_dir_all(file.parent().expect("a named file inside the fixture"))
            .expect("make the folder of a named file");
        fs::write(&file, text).expect("write a named file");
    }
    return root;
}

/// A catalog root that holds both a manifest and a lockfile is one crate root,
/// whose repo-relative path is `.`,
/// so the repository-wide commands check that crate like any other.
#[test]
fn a_catalog_root_holding_a_manifest_and_a_lockfile_is_a_crate_root() {
    let root = repository(&[
        (MANIFEST_NAME.to_string(), MANIFEST.to_string()),
        (LOCKFILE_NAME.to_string(), LOCK.to_string()),
    ]);

    let found: Vec<String> = locked_crate_dirs(root.path()).expect("the discovery reads the tree");

    assert_eq!(found, vec![CATALOG_ROOT_CRATE_DIR.to_string()]);
}

/// The crate at the catalog root is snapshotted and restored like one below `package/`:
/// the lockfile text is read from the repository's top,
/// and a restore writes it back there.
#[test]
fn the_lockfile_at_the_catalog_root_is_snapshotted_and_restored() {
    let root = repository(&[
        (MANIFEST_NAME.to_string(), MANIFEST.to_string()),
        (LOCKFILE_NAME.to_string(), LOCK.to_string()),
    ]);
    let found: Vec<String> = locked_crate_dirs(root.path()).expect("the discovery reads the tree");

    let snapshots: Vec<LockSnapshot> = read_locks(root.path(), &found).expect("the lockfiles read");

    assert_eq!(
        snapshots,
        vec![LockSnapshot {
            crate_dir: CATALOG_ROOT_CRATE_DIR.to_string(),
            source: LOCK.to_string(),
        }]
    );
    fs::write(
        root.path().join(LOCKFILE_NAME),
        "# cargo wrote something else\n",
    )
    .expect("write a changed lockfile");
    restore_locks(root.path(), &snapshots).expect("the lockfile is put back");
    assert_eq!(
        fs::read_to_string(root.path().join(LOCKFILE_NAME)).expect("read the lockfile back"),
        LOCK
    );
}

/// A manifest at the catalog root without a lockfile is no crate root:
/// there is no lockfile there for the commands to hold to the policy.
#[test]
fn a_catalog_root_holding_a_manifest_alone_is_not_a_crate_root() {
    let root = repository(&[(MANIFEST_NAME.to_string(), MANIFEST.to_string())]);

    assert_eq!(
        locked_crate_dirs(root.path()).expect("the discovery reads the tree"),
        Vec::<String>::new()
    );
}

/// A lockfile at the catalog root without a manifest is no crate root:
/// a lockfile that no manifest of that folder describes is not a crate's lockfile.
#[test]
fn a_catalog_root_holding_a_lockfile_alone_is_not_a_crate_root() {
    let root = repository(&[(LOCKFILE_NAME.to_string(), LOCK.to_string())]);

    assert_eq!(
        locked_crate_dirs(root.path()).expect("the discovery reads the tree"),
        Vec::<String>::new()
    );
}

/// A catalog root holding neither file is no crate root.
#[test]
fn a_catalog_root_holding_neither_file_is_not_a_crate_root() {
    let root = repository(&[]);

    assert_eq!(
        locked_crate_dirs(root.path()).expect("the discovery reads the tree"),
        Vec::<String>::new()
    );
}

/// The crates two and three levels below `package/` are found as before beside a crate at the catalog root:
/// the root crate comes first,
/// the two levels follow,
/// a folder one level below `package/` that holds a lockfile is not a crate root,
/// and a lockfile under a directory the walk never enters is not found.
#[test]
fn crates_under_package_are_found_at_two_and_three_levels_beside_a_catalog_root_crate() {
    let root = repository(&[
        (MANIFEST_NAME.to_string(), MANIFEST.to_string()),
        (LOCKFILE_NAME.to_string(), LOCK.to_string()),
        lockfile_at(TWO_LEVEL),
        lockfile_at(THREE_LEVEL),
        (ONE_LEVEL_LOCK.to_string(), LOCK.to_string()),
        (IN_A_SKIPPED_DIRECTORY_LOCK.to_string(), LOCK.to_string()),
    ]);

    let found: Vec<String> = locked_crate_dirs(root.path()).expect("the discovery reads the tree");

    assert_eq!(
        found,
        vec![
            CATALOG_ROOT_CRATE_DIR.to_string(),
            TWO_LEVEL.to_string(),
            THREE_LEVEL.to_string(),
        ]
    );
}

/// The same two and three levels are found identically when the catalog root is no crate root,
/// which is the discovery every repository had before the root crate was added.
#[test]
fn crates_under_package_are_found_at_two_and_three_levels_without_a_catalog_root_crate() {
    let root = repository(&[
        (MANIFEST_NAME.to_string(), MANIFEST.to_string()),
        lockfile_at(TWO_LEVEL),
        lockfile_at(THREE_LEVEL),
    ]);

    let found: Vec<String> = locked_crate_dirs(root.path()).expect("the discovery reads the tree");

    assert_eq!(found, vec![TWO_LEVEL.to_string(), THREE_LEVEL.to_string()]);
}

/// The order is the same on every read,
/// and no crate root is listed twice:
/// two reads of one repository answer the same list,
/// which is sorted.
#[test]
fn the_discovered_crates_come_back_sorted_and_once_each() {
    let root = repository(&[
        (MANIFEST_NAME.to_string(), MANIFEST.to_string()),
        (LOCKFILE_NAME.to_string(), LOCK.to_string()),
        lockfile_at(THREE_LEVEL),
        lockfile_at(TWO_LEVEL),
    ]);

    let first: Vec<String> = locked_crate_dirs(root.path()).expect("the discovery reads the tree");
    let second: Vec<String> = locked_crate_dirs(root.path()).expect("the discovery reads the tree");

    assert_eq!(first, second);
    let mut sorted: Vec<String> = first.clone();
    sorted.sort();
    assert_eq!(first, sorted);
}

/// The first named folder without a manifest is found,
/// whether the folder is gone or only holds something else,
/// and a crate is never named.
#[test]
fn a_named_folder_without_a_manifest_is_found() {
    let root = repository(&[
        (format!("{TWO_LEVEL}/{MANIFEST_NAME}"), MANIFEST.to_string()),
        lockfile_at(THREE_LEVEL),
    ]);
    let a_crate: String = TWO_LEVEL.to_string();
    let only_a_lock: String = THREE_LEVEL.to_string();
    let gone: String = String::from("package/a/gone");
    assert_eq!(
        first_without_a_manifest(root.path(), std::slice::from_ref(&a_crate)),
        None
    );
    assert_eq!(
        first_without_a_manifest(root.path(), &[a_crate.clone(), gone.clone()]),
        Some(&gone)
    );
    assert_eq!(
        first_without_a_manifest(root.path(), &[a_crate, only_a_lock.clone(), gone]),
        Some(&only_a_lock)
    );
}
