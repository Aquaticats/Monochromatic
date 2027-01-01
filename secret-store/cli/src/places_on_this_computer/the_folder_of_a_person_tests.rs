//! What:
//! Recognising the right folder.
//! Why:
//! Whoever can swap it can send every secret to a stranger.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the folder of a person', () => {});
//! ```

/// What:
/// The standard library's files,
/// links and permissions.
/// Why:
/// The tests swap folders as an attacker would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmod, mkdir, rename, symlink } from 'node:fs/promises';
/// ```
use std::{
    fs,
    os::unix::fs::{
        PermissionsExt,
        symlink,
    },
    path::{
        Path,
        PathBuf,
    },
};

/// What:
/// A function that makes a folder for one test,
/// which is deleted when the test ends.
/// Why:
/// Every test has files of its own,
/// and they are in the build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// The types under test.
/// Why:
/// Every test opens a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderProblem, TheFolder } from './the_folder_of_a_person.ts';
/// ```
use super::{
    FolderProblem,
    TheFolder,
};

/// What:
/// The number of the person who runs the tests.
/// Why:
/// It stands in for the administrator.
fn me() -> u32 {
    return rustix::process::getuid().as_raw();
}

/// What:
/// Makes a folder with rules in it that say from whom they are.
/// Why:
/// The tests can then tell two folders apart.
fn folder_with_rules(
    path: &Path,
    rules: &str,
) {
    fs::create_dir(path).expect("makes a folder");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("can be set");
    fs::write(path.join("rules.jsonc"), rules).expect("writes");
}

/// The folder from the installation is opened,
/// and files in it are found.
#[test]
fn the_right_folder_is_used() {
    let path: PathBuf = fixture("right-folder").join("secret");
    folder_with_rules(&path, "mine");
    let number: u64 = TheFolder::open(&path, me(), None)
        .expect("is mine")
        .number();
    let folder = TheFolder::open(&path, me(), Some(number)).expect("is the same");
    assert_eq!(
        fs::read_to_string(folder.at("rules.jsonc")).expect("is there"),
        "mine"
    );
}

/// A folder that was put in its place is refused,
/// even when it belongs to the administrator.
/// So is a link to the right one.
#[test]
fn a_swapped_folder_is_refused() {
    let around: PathBuf = fixture("swapped-folder");
    let path: PathBuf = around.join("secret");
    folder_with_rules(&path, "mine");
    let number: u64 = TheFolder::open(&path, me(), None)
        .expect("is mine")
        .number();
    fs::rename(&path, around.join("moved-away")).expect("can be moved");
    folder_with_rules(&path, "from a thief");
    let swapped = TheFolder::open(&path, me(), Some(number)).expect_err("is another one");
    assert!(
        matches!(swapped, FolderProblem::AnotherOne(_)),
        "{swapped:?}"
    );
    fs::remove_dir_all(&path).expect("can be removed");
    symlink(around.join("moved-away"), &path).expect("links");
    let link = TheFolder::open(&path, me(), Some(number)).expect_err("is a link");
    assert!(matches!(link, FolderProblem::CannotOpen { .. }), "{link:?}");
}

/// A folder of somebody else is refused,
/// and so is one that others can write to.
#[test]
fn only_the_administrator_may_own_it() {
    let path: PathBuf = fixture("others-folder").join("secret");
    folder_with_rules(&path, "mine");
    let foreign = TheFolder::open(&path, me() + 1, None).expect_err("belongs to me");
    assert!(
        matches!(foreign, FolderProblem::NotOnlyByTheAdministrator(_)),
        "{foreign:?}"
    );
    fs::set_permissions(&path, fs::Permissions::from_mode(0o775)).expect("can be set");
    let open_to_others = TheFolder::open(&path, me(), None).expect_err("others can write");
    assert!(
        matches!(open_to_others, FolderProblem::NotOnlyByTheAdministrator(_)),
        "{open_to_others:?}"
    );
}

/// What was opened stays the same,
/// also when its name leads elsewhere a moment later.
#[test]
fn nothing_can_be_swapped_afterwards() {
    let around: PathBuf = fixture("swapped-later");
    let path: PathBuf = around.join("secret");
    folder_with_rules(&path, "mine");
    let folder = TheFolder::open(&path, me(), None).expect("is mine");
    fs::rename(&path, around.join("moved-away")).expect("can be moved");
    folder_with_rules(&path, "from a thief");
    assert_eq!(
        fs::read_to_string(folder.at("rules.jsonc")).expect("is there"),
        "mine"
    );
}
