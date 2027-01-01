//! The guards of the deletion after Git:
//! it runs only for a removal whose writer is gone,
//! whose registration is gone,
//! and whose folder is the very one the record names.

/// The module under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as subject from './subject';
/// ```
use super::*;
/// The identity of an open folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { identityOf } from './folderIdentity';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of;
/// The opener of a folder by a path with no link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openRoot } from './openBeneath';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
/// The fixture folder of one test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture } from './gitFixtures';
/// ```
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
/// The removal of that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remove } from './disposableTestFolders';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
/// The writer of a record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recordBytes } from './interruptedDestroy';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_interrupted_destroy::record_bytes;

/// An owner no kernel gives out,
/// which stands for a command that was killed.
const DEAD_OWNER: &str = "2147483646:0";

/// A fixture with a common Git directory,
/// a worktree folder with a read-only folder in it,
/// and the record a killed removal of it leaves,
/// written with `owner`.
fn planted(
    label: &str,
    owner: Option<&str>,
) -> (PathBuf, PathBuf, PathBuf) {
    let root: PathBuf = fixture(label);
    let common: PathBuf = root.join("repo/.git");
    std::fs::create_dir_all(common.as_path()).expect("the common directory");
    let target: PathBuf = root.join("linked");
    std::fs::create_dir_all(target.join("built")).expect("the worktree's folder");
    std::fs::write(target.join("built/file"), b"built\n").expect("a file");
    std::fs::set_permissions(
        target.join("built"),
        std::os::unix::fs::PermissionsExt::from_mode(0o555),
    )
    .expect("a folder without the write bit");
    let held: std::fs::File = open_root(target.as_path()).expect("the folder opens");
    let records: PathBuf = common.join(RECORD_FOLDER);
    std::fs::create_dir_all(records.as_path()).expect("the records' folder");
    std::fs::write(
        records.join("linked"),
        record_bytes(
            &identity_of(&held).expect("its identity"),
            target.as_path(),
            owner,
        ),
    )
    .expect("the record");
    return (root, common, target);
}

/// Look after Git at every record whose writer is gone.
fn look(common: &Path) {
    for handed in records_a_kill_left(common) {
        let _left: WhatGitLeft = after_git_removed(common, &handed);
    }
}

#[test]
fn a_folder_nothing_registers_is_deleted() {
    let (root, common, target) = planted("git-left-finished", Some(DEAD_OWNER));
    look(common.as_path());
    assert!(!target.exists(), "the folder is gone");
    assert!(
        records_a_kill_left(common.as_path()).is_empty(),
        "and its record"
    );
    remove(root.as_path());
}

#[test]
fn a_removal_that_still_runs_is_left_alone() {
    // `None` writes this process as the owner.
    let (root, common, target) = planted("git-left-running", None);
    assert!(records_a_kill_left(common.as_path()).is_empty());
    assert!(target.join("built/file").exists());
    remove(root.as_path());
}

#[test]
fn another_folder_that_took_the_path_is_left_alone() {
    let (root, common, target) = planted("git-left-replaced", Some(DEAD_OWNER));
    std::fs::rename(target.as_path(), root.join("moved")).expect("the folder moves away");
    std::fs::create_dir(target.as_path()).expect("another folder takes the path");
    std::fs::write(target.join("mine"), b"mine\n").expect("its file");
    look(common.as_path());
    assert!(target.join("mine").exists(), "it is not this removal's");
    remove(root.as_path());
}

#[test]
fn a_repository_made_at_the_path_is_left_alone() {
    let (root, common, target) = planted("git-left-new-repository", Some(DEAD_OWNER));
    std::fs::create_dir(target.join(".git")).expect("a repository of its own");
    look(common.as_path());
    assert!(target.join("built/file").exists(), "nothing is deleted");
    remove(root.as_path());
}

#[test]
fn a_worktree_that_is_still_registered_is_left_alone() {
    let (root, common, target) = planted("git-left-registered", Some(DEAD_OWNER));
    let registration: PathBuf = common.join("worktrees/linked");
    std::fs::create_dir_all(registration.as_path()).expect("the registration");
    std::fs::write(
        registration.join("gitdir"),
        format!("{}\n", target.join(".git").display()),
    )
    .expect("its back-link");
    std::fs::write(
        target.join(".git"),
        format!("gitdir: {}\n", registration.display()),
    )
    .expect("the pointer");
    look(common.as_path());
    assert!(
        target.join("built/file").exists(),
        "Git ended no registration, so nothing is deleted"
    );
    remove(root.as_path());
}
