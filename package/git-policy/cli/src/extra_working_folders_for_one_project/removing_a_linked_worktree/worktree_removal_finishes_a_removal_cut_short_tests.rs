//! The late finish of a removal a kill cut short:
//! it takes only what stood there when the removal was allowed,
//! and nothing below somebody.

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
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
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
/// A sight of every program over a table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sightOfAFixtureTable } from './whetherThisServiceSeesEveryProgram';
/// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::whether_this_service_sees_every_program::sight_of_a_fixture_table;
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
/// The list of what stood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keepWhatStands, listOf } from './whatStood';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_what_stood_when_it_was_allowed::{
    keep_what_stands,
    list_of,
};
/// The record read back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recordsAKillLeft } from './finishesWhatGitLeft';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_what_git_left::records_a_kill_left;
/// The end of the service that reads a queued record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { deleteSubvolumeOfWith } from './serviceRemoval';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_removal::delete_subvolume_of_with;
/// The pointer written again,
/// the record that a removal began and the identity it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { putBackThePointer, recordBegun, readRemovalIdentity } from './removal';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_puts_back_the_pointer_git_deleted::{
    put_back_the_pointer_git_deleted,
    write_the_pointer,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_begun_record::record_begun;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::read_removal_identity;

/// An owner no kernel gives out,
/// which stands for a command that was killed.
const DEAD_OWNER: &str = "2147483646:0";

/// Long enough for a later change to get a later change time than what came before it.
const A_MOMENT: std::time::Duration = std::time::Duration::from_millis(40);

/// One planted removal cut short.
struct Planted {
    /// The fixture's folder.
    root: PathBuf,
    /// The repository's common Git directory.
    common: PathBuf,
    /// The worktree's folder.
    target: PathBuf,
}

/// A worktree folder with a read-only folder and one file under two names,
/// the record a killed removal leaves,
/// and,
/// with `listed`,
/// the list written before the first deletion.
fn planted(
    label: &str,
    listed: bool,
) -> Planted {
    let root: PathBuf = fixture(label);
    let common: PathBuf = root.join("repo/.git");
    std::fs::create_dir_all(common.join("monochromatic-git-policy-cli/removals-handed-to-git"))
        .expect("the records' folder");
    let target: PathBuf = root.join("linked");
    std::fs::create_dir_all(target.join("built")).expect("the worktree's folder");
    std::fs::write(target.join("built/file"), b"built\n").expect("a file");
    std::fs::hard_link(target.join("built/file"), target.join("second-name"))
        .expect("its second name");
    std::fs::set_permissions(
        target.join("built"),
        std::os::unix::fs::PermissionsExt::from_mode(0o555),
    )
    .expect("a folder without the write bit");
    let held: std::fs::File = open_root(target.as_path()).expect("the folder opens");
    let record: PathBuf = common.join("monochromatic-git-policy-cli/removals-handed-to-git/linked");
    std::thread::sleep(A_MOMENT);
    std::fs::write(
        record.as_path(),
        record_bytes(
            &identity_of(&held).expect("its identity"),
            target.as_path(),
            Some(DEAD_OWNER),
        ),
    )
    .expect("the record");
    if listed {
        keep_what_stands(record.as_path(), target.as_path()).expect("the list");
    }
    std::thread::sleep(A_MOMENT);
    return Planted {
        root,
        common,
        target,
    };
}

/// Finish the planted removal as the service does,
/// with a process table that holds nobody.
fn finish(planted: &Planted) -> Late {
    let table: PathBuf = planted.root.join("proc");
    std::fs::create_dir_all(table.as_path()).expect("an empty process table");
    let records = records_a_kill_left(planted.common.as_path());
    return finish_one_late(
        planted.common.as_path(),
        &records[0],
        &sight_of_a_fixture_table(table.as_path()),
    );
}

#[test]
fn a_file_written_after_the_list_stays() {
    let planted: Planted = planted("late-new-file", true);
    std::fs::write(planted.target.join("mine"), b"mine\n").expect("a later file");
    assert!(matches!(finish(&planted), Late::Newer(path) if path.ends_with("mine")));
    assert!(planted.target.join("mine").exists() && planted.target.join("second-name").exists());
    remove(planted.root.as_path());
}

/// The record of the planted removal.
fn record_of(planted: &Planted) -> PathBuf {
    return planted
        .common
        .join("monochromatic-git-policy-cli/removals-handed-to-git/linked");
}

/// Write the planted list anew with `moment` as the newest instant it saw,
/// or with none.
/// No program can set a change time,
/// so the list moves to the instant of the file and not the file to that of the list.
fn move_the_list_to(
    planted: &Planted,
    moment: Option<(i64, i64)>,
) {
    let list: PathBuf = list_of(record_of(planted).as_path());
    let written: String = std::fs::read_to_string(list.as_path()).expect("the list");
    let mut text: String = match moment {
        Some((seconds, nanoseconds)) => format!("t {seconds} {nanoseconds}\n"),
        None => String::new(),
    };
    for line in written.lines() {
        if !line.starts_with("t ") {
            text.push_str(format!("{line}\n").as_str());
        }
    }
    std::fs::write(list.as_path(), text).expect("the list written anew");
}

#[test]
fn a_file_of_the_newest_instant_that_the_list_does_not_name_stays() {
    use std::os::unix::fs::MetadataExt as _;
    let planted: Planted = planted("late-same-instant", true);
    std::fs::write(planted.target.join("mine"), b"mine\n").expect("a later file");
    let facts: std::fs::Metadata =
        std::fs::symlink_metadata(planted.target.join("mine")).expect("its facts");
    move_the_list_to(&planted, Some((facts.ctime(), facts.ctime_nsec())));
    assert!(matches!(finish(&planted), Late::Newer(path) if path.ends_with("mine")));
    assert!(planted.target.join("mine").exists());
    remove(planted.root.as_path());
}

#[test]
fn a_file_of_the_newest_instant_that_stood_goes_with_the_rest() {
    let planted: Planted = planted("late-newest-stood", false);
    std::fs::write(planted.target.join("last"), b"last\n").expect("the last file before the list");
    keep_what_stands(record_of(&planted).as_path(), planted.target.as_path()).expect("the list");
    assert!(matches!(finish(&planted), Late::Finished));
    assert!(!planted.target.exists());
    remove(planted.root.as_path());
}

#[test]
fn a_list_whose_newest_instant_is_torn_keeps_the_folder() {
    let planted: Planted = planted("late-torn-instant", true);
    move_the_list_to(&planted, None);
    assert!(matches!(finish(&planted), Late::Newer(_)));
    assert!(planted.target.join("second-name").exists());
    remove(planted.root.as_path());
}

#[test]
fn a_file_written_after_the_record_stays_where_no_list_was_written() {
    let planted: Planted = planted("late-new-file-no-list", false);
    std::fs::write(planted.target.join("mine"), b"mine\n").expect("a later file");
    assert!(matches!(finish(&planted), Late::Newer(_)));
    assert!(planted.target.join("mine").exists());
    remove(planted.root.as_path());
}

#[test]
fn a_folder_that_came_after_the_list_stays_with_its_old_files() {
    let planted: Planted = planted("late-moved-folder", true);
    let outside: PathBuf = planted.root.join("kept");
    std::fs::create_dir(outside.as_path()).expect("a folder of the person's");
    std::fs::write(outside.join("old"), b"old\n").expect("its file");
    std::fs::rename(outside.as_path(), planted.target.join("kept")).expect("moved in");
    assert!(matches!(finish(&planted), Late::Newer(_)));
    assert!(planted.target.join("kept/old").exists());
    remove(planted.root.as_path());
}

#[test]
fn what_the_deletion_itself_changed_does_not_stop_a_second_try() {
    let planted: Planted = planted("late-own-traces", true);
    // A first try gave the folder its write bit and deleted one of the file's two names before it was killed.
    std::fs::set_permissions(
        planted.target.join("built"),
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("the write bit the deletion gives");
    std::fs::remove_file(planted.target.join("second-name")).expect("one name deleted");
    assert!(matches!(finish(&planted), Late::Finished));
    assert!(!planted.target.exists());
    remove(planted.root.as_path());
}

#[test]
fn a_program_in_the_folder_keeps_it_and_is_told_of_once() {
    let planted: Planted = planted("late-program-inside", true);
    // The table is the control's own, with one program that stands in the folder: the machine's own table belongs to
    // another process namespace in a container.
    let table: PathBuf = planted.root.join("proc");
    std::fs::create_dir_all(table.join("4242")).expect("a process entry");
    std::os::unix::fs::symlink(planted.target.join("built"), table.join("4242/cwd"))
        .expect("the working folder of the program");
    let common: &Path = planted.common.as_path();
    let sight = sight_of_a_fixture_table(table.as_path());
    let first = finish_the_cut_short_removal(common, planted.target.as_path(), &sight);
    let notices: PathBuf = common.join("monochromatic-git-policy-cli/leftover-removed-notices");
    let told: usize = std::fs::read_dir(notices.as_path()).map_or(0, |found| return found.count());
    std::fs::remove_dir_all(notices.as_path()).expect("the notice is shown and gone");
    let second = finish_the_cut_short_removal(common, planted.target.as_path(), &sight);
    assert!(matches!(first, Some(Verdict::Skipped(_))), "{first:?}");
    assert!(matches!(second, Some(Verdict::Skipped(_))), "{second:?}");
    assert!(
        planted.target.join("built/file").exists(),
        "nothing is deleted below a program"
    );
    assert_eq!(told, 1);
    assert!(!notices.exists(), "told once");
    remove(planted.root.as_path());
}

#[test]
fn the_services_own_removal_finishes_what_a_kill_left() {
    let planted: Planted = planted("late-service", true);
    let item = worktree_removal_item(
        planted.common.as_path(),
        planted.target.as_path(),
        planted.common.join("worktrees/linked").as_path(),
    );
    let table: PathBuf = planted.root.join("proc");
    std::fs::create_dir_all(table.as_path()).expect("an empty process table");
    let verdict: Verdict =
        remove_the_worktree_of(None, &item, &sight_of_a_fixture_table(table.as_path()));
    assert!(matches!(verdict, Verdict::Done), "{verdict:?}");
    assert!(!planted.target.exists(), "the folder is gone");
    remove(planted.root.as_path());
}

/// Give the planted worktree a registration that still names it,
/// as a removal killed inside Git's deletion leaves.
fn register(planted: &Planted) {
    let registration: PathBuf = planted.common.join("worktrees/linked");
    std::fs::create_dir_all(registration.as_path()).expect("the registration");
    std::fs::write(
        registration.join("gitdir"),
        format!("{}\n", planted.target.join(".git").display()),
    )
    .expect("its back-link");
}

#[test]
fn a_record_whose_registration_stands_is_dropped_and_waits_for_no_sight() {
    let planted: Planted = planted("late-registered", false);
    register(&planted);
    let records = records_a_kill_left(planted.common.as_path());
    let item = item_of(planted.common.as_path(), &records[0]).expect("a queued record");
    // A process table of another user namespace: a service that cannot see every program.
    let table: PathBuf = planted.root.join("container-proc");
    std::fs::create_dir_all(table.join("self/ns")).expect("the namespace folder");
    std::os::unix::fs::symlink("user:[4026532392]", table.join("self/ns/user")).expect("its link");
    let verdict: Verdict = delete_subvolume_of_with(None, &item, table.as_path());
    assert!(matches!(verdict, Verdict::Done), "{verdict:?}");
    assert!(
        records_a_kill_left(planted.common.as_path()).is_empty(),
        "the record is dropped"
    );
    assert!(
        planted.target.join("built/file").exists(),
        "and nothing is deleted"
    );
    remove(planted.root.as_path());
}

#[test]
fn a_command_queues_nothing_where_the_registration_stands() {
    let planted: Planted = planted("late-registered-command", false);
    register(&planted);
    assert!(!queue_what_a_kill_left(planted.common.as_path()));
    assert!(records_a_kill_left(planted.common.as_path()).is_empty());
    remove(planted.root.as_path());
}

#[test]
fn a_pointer_git_deleted_is_written_again_only_for_the_removal_that_began() {
    let planted: Planted = planted("late-pointer", false);
    register(&planted);
    let pointer: PathBuf = planted.target.join(".git");
    put_back_the_pointer_git_deleted(
        planted.common.as_path(),
        "never-began",
        planted.target.as_path(),
    )
    .expect("nothing failed");
    assert!(!pointer.exists(), "no removal began, so nothing is written");
    let registration: PathBuf = planted.common.join("worktrees/linked");
    let identity =
        read_removal_identity(planted.target.as_path(), registration.as_path()).expect("identity");
    record_begun(planted.common.as_path(), "another", "another worktree");
    put_back_the_pointer_git_deleted(
        planted.common.as_path(),
        "another",
        planted.target.as_path(),
    )
    .expect("nothing failed");
    assert!(
        !pointer.exists(),
        "a removal of another worktree writes nothing"
    );
    record_begun(planted.common.as_path(), "began", identity.current.as_str());
    put_back_the_pointer_git_deleted(planted.common.as_path(), "began", planted.target.as_path())
        .expect("nothing failed");
    assert_eq!(
        std::fs::read_to_string(pointer.as_path()).expect("the pointer"),
        format!("gitdir: {}\n", registration.display())
    );
    remove(planted.root.as_path());
}

/// A removal that began on the planted worktree,
/// with the back-link of its registration spelled as `spelled`.
fn the_pointer_is_written_again_for_a_back_link(
    label: &str,
    spelled: fn(&Planted) -> PathBuf,
) {
    let planted: Planted = planted(label, false);
    register(&planted);
    let registration: PathBuf = planted.common.join("worktrees/linked");
    let back_link: PathBuf = spelled(&planted);
    std::fs::write(
        registration.join("gitdir"),
        format!("{}\n", back_link.display()),
    )
    .expect("its back-link");
    let identity =
        read_removal_identity(planted.target.as_path(), registration.as_path()).expect("identity");
    record_begun(planted.common.as_path(), "began", identity.current.as_str());
    put_back_the_pointer_git_deleted(planted.common.as_path(), "began", planted.target.as_path())
        .expect("nothing failed");
    assert_eq!(
        std::fs::read_to_string(planted.target.join(".git")).expect("the pointer"),
        format!(
            "gitdir: {}\n",
            std::fs::canonicalize(registration)
                .expect("resolved")
                .display()
        )
    );
    remove(planted.root.as_path());
}

#[test]
fn a_relative_back_link_names_the_worktree() {
    the_pointer_is_written_again_for_a_back_link("late-pointer-relative", |_planted| {
        // From `repo/.git/worktrees/linked` to the worktree beside `repo`.
        return PathBuf::from("../../../../linked/.git");
    });
}

#[test]
fn a_back_link_through_a_symbolic_link_names_the_worktree() {
    the_pointer_is_written_again_for_a_back_link("late-pointer-symlinked", |planted| {
        let through: PathBuf = planted.root.join("through");
        std::os::unix::fs::symlink(planted.root.as_path(), through.as_path()).expect("a link");
        return through.join("linked/.git");
    });
}

#[test]
fn a_pointer_somebody_put_there_meanwhile_is_not_replaced() {
    let planted: Planted = planted("late-pointer-somebody", false);
    std::fs::write(planted.target.join(".git"), b"theirs\n").expect("somebody's pointer");
    write_the_pointer(planted.target.as_path(), b"gitdir: ours\n").expect("nothing to report");
    assert_eq!(
        std::fs::read(planted.target.join(".git")).expect("it stands"),
        b"theirs\n"
    );
    let names: usize = std::fs::read_dir(planted.target.as_path())
        .expect("the worktree")
        .flatten()
        .filter(|entry| return entry.file_name().to_string_lossy().starts_with(".git."))
        .count();
    assert_eq!(names, 0, "nothing of the writing stays");
    remove(planted.root.as_path());
}
