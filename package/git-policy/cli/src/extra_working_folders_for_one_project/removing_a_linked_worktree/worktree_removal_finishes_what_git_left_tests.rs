//! The guards of the deletion after Git:
//! it runs only for a removal whose writer is gone,
//! whose registration is gone,
//! and whose folder is the very one the record names.

/// The module under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as subject from './worktreeRemovalFinishesWhatGitLeft';
/// ```
use super::*;
/// The identity of an open folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { identityOf } from './folderIdentity';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of;
/// The fixture folder of one test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture } from './gitFixtures';
/// ```
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
/// The removal of that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remove } from './disposableTestFolders';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
/// The record the commit service queues for one removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { worktreeRemovalItem } from './queueAndWake';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::worktree_removal_item;
/// The end of the service that reads that record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeTheWorktreeOf } from './serviceRemoval';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_removal::remove_the_worktree_of;
/// A sight of every program over a table the test made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sightOfAFixtureTable } from './whetherThisServiceSeesEveryProgram';
/// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::whether_this_service_sees_every_program::sight_of_a_fixture_table;
/// How a queued item ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Verdict } from './workItemKinds';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;

/// An owner no kernel gives out,
/// which stands for a command that was killed.
const DEAD_OWNER: &str = "2147483646:0";

/// A fixture with a common Git directory,
/// a worktree folder with a read-only folder in it,
/// and the record a killed
/// removal of it leaves,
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
    write_the_record(
        common.join(RECORD_FOLDER).join("linked").as_path(),
        &identity_of(&held).expect("its identity"),
        target.as_path(),
        owner,
    )
    .expect("the record");
    return (root, common, target);
}

#[test]
fn a_record_whose_writer_is_gone_is_finished() {
    let (root, common, target) = planted("git-left-finished", Some(DEAD_OWNER));
    let answers: Vec<(PathBuf, WhatGitLeft)> = finish_what_a_kill_left(common.as_path());
    assert!(matches!(answers.as_slice(), [(_, WhatGitLeft::Finished)]));
    assert!(!target.exists(), "the folder is gone");
    remove(root.as_path());
}

#[test]
fn a_removal_that_still_runs_is_left_alone() {
    // `None` writes this process as the owner.
    let (root, common, target) = planted("git-left-running", None);
    assert!(finish_what_a_kill_left(common.as_path()).is_empty());
    assert!(target.join("built/file").exists(), "nothing is deleted");
    remove(root.as_path());
}

#[test]
fn another_folder_that_took_the_path_is_left_alone() {
    let (root, common, target) = planted("git-left-replaced", Some(DEAD_OWNER));
    std::fs::rename(target.as_path(), root.join("moved")).expect("the folder moves away");
    std::fs::create_dir(target.as_path()).expect("another folder takes the path");
    std::fs::write(target.join("mine"), b"mine\n").expect("its file");
    let _answers = finish_what_a_kill_left(common.as_path());
    assert!(target.join("mine").exists(), "it is not this removal's");
    remove(root.as_path());
}

#[test]
fn a_repository_made_at_the_path_is_left_alone() {
    let (root, common, target) = planted("git-left-new-repository", Some(DEAD_OWNER));
    std::fs::create_dir(target.join(".git")).expect("a repository of its own");
    let _answers = finish_what_a_kill_left(common.as_path());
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
    let _answers = finish_what_a_kill_left(common.as_path());
    assert!(
        target.join("built/file").exists(),
        "Git ended no registration, so nothing is deleted"
    );
    remove(root.as_path());
}

#[test]
fn the_services_own_removal_finishes_what_a_kill_left() {
    let (root, common, target) = planted("git-left-service", Some(DEAD_OWNER));
    let item = worktree_removal_item(
        common.as_path(),
        target.as_path(),
        common.join("worktrees/linked").as_path(),
    );
    let table: PathBuf = root.join("proc");
    std::fs::create_dir_all(table.as_path()).expect("an empty process table");
    let sight = sight_of_a_fixture_table(table.as_path());
    let verdict: Verdict = remove_the_worktree_of(None, &item, &sight);
    assert!(matches!(verdict, Verdict::Done), "{verdict:?}");
    assert!(!target.exists(), "the folder is gone");
    remove(root.as_path());
}
