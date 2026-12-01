//! Unit tests of the line `prune --toolchain` says about a copy it keeps for want of a completion marker:
//! a copy no known lock names is named,
//! one a lock names at its version is not,
//! one that carries the marker is not named because it is judged as before,
//! and the line's words are held as their exact text.
//! Every case plants the copy it is about on disk,
//! because the rule reads the copy's finish twice and the second read is the disk's.

/// Imports the two collections the locks and the listing are stated in.
/// Why:
/// The walk reads sorted collections, so a case states them in the same shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import: `Map` and `Set` are built in.
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Imports the calls that write a copy's program, its marker and the directory around them.
/// Why:
/// A copy on disk is what lets a case hold one reason for its answer at a time.
use std::fs;
/// Imports the borrowed root and the owned paths the rule answers with.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the scratch folder the crate's unit tests make,
/// which is beside the build output and never under `/tmp`.
use crate::test_scratch::scratch;
/// Imports the marker the Android route writes last,
/// which is the one form this file's cases need:
/// the form without an archive's digest.
use super::super::archive_staging::write_completion_marker_without_a_digest;
/// Imports the listing of the root,
/// the copies that walk judges,
/// the copies it keeps for want of a marker,
/// and the line about each.
use super::the_version_directories_under_the_toolchain_root::{
    listed_version_directories,
    the_copies_kept_for_want_of_a_marker,
    the_copies_the_walk_judges,
    the_kept_copy_line,
};
/// Imports everything the known locks name,
/// and one tool's copies as those locks describe them.
use super::what_the_known_locks_name::{
    NamedByTheLocks,
    NamedCopies,
};

/// What:
/// Writes one executable file at `path`,
/// the way an install leaves a program.
/// Why:
/// A copy that holds no program a lock declares is kept for that reason,
/// so a case about the marker has to plant the program its lock names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aProgram(path: string): void
/// ```
fn a_program(path: &Path) {
    fs::create_dir_all(path.parent().expect("a program has a folder")).expect("make the folder");
    fs::write(path, "#!/bin/sh\nexit 0\n").expect("write the program");
    // What: the mode an executable file carries, which the walk reads before it counts a program.
    // Why: a file without it is no program, so a copy holding one would be kept for the wrong reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(path, 0o755);
    // ```
    let mut permissions = fs::metadata(path).expect("read the program's mode").permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o755);
    fs::set_permissions(path, permissions).expect("make the program executable");
}

/// What:
/// The copy this line is about:
/// the programs the Android route's packages put in place,
/// the SDK's own record of every package,
/// and no completion marker.
/// Why:
/// That is the state an Android copy an earlier release installed has,
/// and the state a copy whose install was killed before its marker has too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anUnmarkedAndroidCopy(root: string, version: string): string
/// ```
fn an_unmarked_android_copy(
    root: &Path,
    version: &str,
) -> PathBuf {
    let directory: PathBuf = root.join("android-sdk").join(version);
    a_program(&directory.join("cmdline-tools").join(version).join("bin").join("android"));
    a_program(&directory.join("platform-tools").join("adb"));
    fs::write(
        directory.join("platform-tools").join("package.xml"),
        "<package name=\"platform-tools\"/>\n",
    )
    .expect("write the SDK's record of the package");
    return directory;
}

/// What:
/// The locks a case hands the walk:
/// one tool folder named at one version with one program, or none at all.
/// Why:
/// The rule's two reasons turn on whether a lock names the tool and on whether it names the version,
/// so a case states exactly that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aLockNaming(name: string | undefined, version: string, bin: string): NamedByTheLocks
/// ```
fn a_lock_naming(
    folder: Option<&str>,
    version: &str,
    bin: &str,
) -> NamedByTheLocks {
    // What: the tool folders some known lock names, empty when the case names none.
    // Why: a folder no lock names is the state in which this command judges copies no lock vouches for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copies = new Map<string, NamedCopies>();
    // ```
    let mut copies: BTreeMap<String, NamedCopies> = BTreeMap::new();
    if let Some(named_folder) = folder {
        // What: the versions the lock pins for that folder, which is the one version the case names.
        // Why: a copy at that version stays, and a copy at another version is one no lock names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // copies.set(folder, { ids: new Set([folder]), versions: new Set([version]), bins: [bin] });
        // ```
        let mut versions: BTreeSet<String> = BTreeSet::new();
        versions.insert(version.to_string());
        let mut ids: BTreeSet<String> = BTreeSet::new();
        ids.insert(named_folder.to_string());
        copies.insert(
            named_folder.to_string(),
            NamedCopies {
                ids,
                versions,
                bins: vec![bin.to_string()],
            },
        );
    }
    return NamedByTheLocks {
        copies,
        ..Default::default()
    };
}

/// What:
/// The copies the walk judges for one root and one set of locks.
/// Why:
/// Every case asks the rule the same question of the same listing,
/// and the difference between the cases is what stands on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theKeptCopies(root: string, locks: NamedByTheLocks): string[]
/// ```
fn the_kept_copies(
    root: &Path,
    locks: &NamedByTheLocks,
) -> Vec<PathBuf> {
    let listed = listed_version_directories(root).expect("list the toolchain root");
    let judged = the_copies_the_walk_judges(&listed, locks);
    return the_copies_kept_for_want_of_a_marker(&judged);
}

#[test]
fn an_unmarked_copy_no_known_lock_names_is_named() {
    let root: tempfile::TempDir = scratch();
    let copy: PathBuf = an_unmarked_android_copy(root.path(), "23.0");
    assert_eq!(
        the_kept_copies(root.path(), &a_lock_naming(None, "23.0", "android")),
        vec![copy],
        "a copy no known lock names that carries no marker is the one this line is about"
    );
}

#[test]
fn an_unmarked_copy_a_known_lock_names_is_not_named() {
    let root: tempfile::TempDir = scratch();
    an_unmarked_android_copy(root.path(), "23.0");
    assert!(
        the_kept_copies(root.path(), &a_lock_naming(Some("android-sdk"), "23.0", "android")).is_empty(),
        "a version a known lock names stays by the rule this command already had, so no line is owed for it"
    );
}

#[test]
fn an_unmarked_copy_in_a_folder_a_known_lock_names_at_another_version_is_named() {
    let root: tempfile::TempDir = scratch();
    let copy: PathBuf = an_unmarked_android_copy(root.path(), "23.0");
    assert_eq!(
        the_kept_copies(root.path(), &a_lock_naming(Some("android-sdk"), "26.0", "android")),
        vec![copy],
        "a lock that names the folder at another version names this copy at no version, so it is kept and named"
    );
}

#[test]
fn a_copy_that_carries_the_completion_marker_is_not_named() {
    let root: tempfile::TempDir = scratch();
    let copy: PathBuf = root.path().join("android-sdk").join("23.0");
    a_program(&copy.join("cmdline-tools").join("23.0").join("bin").join("android"));
    write_completion_marker_without_a_digest(&copy, "android-sdk", "23.0")
        .expect("write the marker the Android route writes last");
    assert!(
        the_kept_copies(root.path(), &a_lock_naming(None, "23.0", "android")).is_empty(),
        "a marked copy is judged and removed as before, so no line may say it is kept"
    );
}

#[test]
fn a_go_shaped_copy_is_not_named_because_its_route_writes_no_marker() {
    let root: tempfile::TempDir = scratch();
    let copy: PathBuf = root.path().join("goserve").join("1.0.0");
    a_program(&copy.join("bin").join("goserve"));
    assert!(
        the_kept_copies(root.path(), &a_lock_naming(None, "1.0.0", "goserve")).is_empty(),
        "the Go route writes no marker at all, so a missing marker says nothing about its copy"
    );
}

#[test]
fn the_named_copies_are_in_name_order() {
    let root: tempfile::TempDir = scratch();
    an_unmarked_android_copy(root.path(), "26.0");
    an_unmarked_android_copy(root.path(), "23.0");
    assert_eq!(
        the_kept_copies(root.path(), &a_lock_naming(None, "23.0", "android")),
        vec![
            root.path().join("android-sdk").join("23.0"),
            root.path().join("android-sdk").join("26.0"),
        ],
        "the lines follow the folders' names, and not the walk's newest-version-first order"
    );
}

/// The line's words are the whole finding this control holds:
/// it says the copy is kept,
/// that the copy carries no completion marker,
/// and that removing the directory is the person's to do.
#[test]
fn the_line_says_the_copy_is_kept_carries_no_completion_marker_and_is_removed_by_hand() {
    let copy: PathBuf = PathBuf::from("/a/toolchain root/android-sdk/23.0");
    assert_eq!(
        the_kept_copy_line(&copy),
        "mpm-shadow: kept /a/toolchain root/android-sdk/23.0: it carries no completion marker, so nothing \
         shows an install of it finished, and no lock this run reads names it at that version; delete the \
         directory by hand if no lock of yours wants it",
        "the line says it is kept, why, and whose hand removes the folder"
    );
}
