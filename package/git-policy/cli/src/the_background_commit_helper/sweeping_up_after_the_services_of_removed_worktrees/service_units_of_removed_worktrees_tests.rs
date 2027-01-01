//! Controls for the services of worktrees that no longer exist:
//! the note,
//! the test of a gone worktree,
//! the survey and the sweep.
//! The service of this release is a process a command starts,
//! so its records are files;
//! the one control that asks a manager is the service's own stop of its socket,
//! which an earlier release loaded.

use super::*;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_files_of_a_stopped_instance_note_beside_socket::NOTES_FOLDER;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_files_of_a_stopped_instance_note_beside_socket::note_path;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_files_of_a_stopped_instance_note_beside_socket::record_worktree;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::{
    socket_path,
    socket_unit_instance,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_instance_fixture_test_support::{
    Machine,
    age_a_journal,
    machine,
};
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_instances_with_units_and_their_survey::Survey;
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_instances_with_units_and_their_survey::survey;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_journal_folder_of_an_instance::state_dir_of_journal;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_own_worktree_gone_and_the_stop_of_its_socket::{
    own_worktree_gone,
    stop_own_socket_of_a_gone_worktree,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::finding_which_worktree_each_commit_service_instance_belongs_to::service_unit_folders_and_the_worktree_of_an_instance::UnitFolders;
use crate::pushing_after_a_commit_and_pushing_by_hand::finding_which_worktree_each_commit_service_instance_belongs_to::service_unit_folders_and_the_worktree_of_an_instance::UnitWorktree;
use crate::pushing_after_a_commit_and_pushing_by_hand::finding_which_worktree_each_commit_service_instance_belongs_to::service_unit_folders_and_the_worktree_of_an_instance::worktree_is_gone;
use crate::pushing_after_a_commit_and_pushing_by_hand::finding_which_worktree_each_commit_service_instance_belongs_to::service_unit_folders_and_the_worktree_of_an_instance::worktree_of;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_unit_manager_recorder_test_support::Recorder;
use crate::names_kept_from_the_earlier_release::talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left::the_earlier_releases_unit_files_and_their_markers::{
    LOADED_TEXTS_ENDING,
    runtime_unit_dir,
};
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_identity::digest_of_bytes;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  An instance whose note names no process this program can prove is refused,
///  with words that say what was missing.
/// Why:
///   The note is the one record that says which process serves the instance,
/// and a note whose identity this platform cannot read as a start tick names no process a descriptor can be made for:
/// a caller that read it as ended would report a service stopped while it may be running.
#[test]
fn an_instance_whose_note_names_no_process_is_refused_with_its_reason() {
    let machine: Machine = machine("units-refused-no-note");
    let instance: &str = "0000000000000000000000000000000a";
    // The note of a service this program cannot prove: a number and an identity of another platform's spelling.
    let note: PathBuf = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::path(
        machine.runtime.join(SOCKET_DIRECTORY).as_path(),
        instance,
    );
    std::fs::create_dir_all(note.parent().expect("the note's folder")).expect("the notes folder");
    std::fs::write(note.as_path(), "1 not-a-birth-tick\n")
        .expect("a note this platform cannot read");
    let refused: Result<(), String> = stop_units(&machine.folders(), instance);
    let Err(reason) = refused else {
        panic!("a note this program cannot prove is no service it ended")
    };
    assert!(
        reason.contains("no note"),
        "the reason names what was missing: {reason}"
    );
    remove(machine.root.as_path());
}

/// What:
///  An instance nothing of is there any more is ended already,
///  which is the answer a sweep of a killed service acts on.
/// Why:
///   A note that names no living process is what a killed service leaves,
/// so a sweep that found one must be able to report it as ended and not as a failure.
#[test]
fn an_instance_a_killed_service_left_is_ended_already() {
    let machine: Machine = machine("units-ended-already");
    let gone: PathBuf = machine.linked("gone", false);
    let instance: String = instance_of(gone.as_path());
    machine.a_killed_services_socket_of(instance.as_str());
    // The note of a service killed at any instruction: its number with another birth identity, in this boot,
    // which is the shape this release writes and the one the sweep proves before it ends anything.
    let note: PathBuf = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::path(
        machine.runtime.join(SOCKET_DIRECTORY).as_path(),
        instance.as_str(),
    );
    std::fs::write(
        note.as_path(),
        format!(
            "1 {}\n",
            crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::identity_of_birth("linux:000000")
        ),
    )
    .expect("a killed service's note");
    assert_eq!(
        stop_units(&machine.folders(), instance.as_str()),
        Ok(()),
        "nothing of the instance is there, so nothing is left to end"
    );
    remove(machine.root.as_path());
}

/// The state directory the service's journal sits in is read from the journal path the unit passes,
/// so the service can tell whose units these are from the records of its own journal too;
/// a journal of another shape names none.
#[test]
fn the_state_directory_is_read_from_the_journal_the_unit_passes() {
    let state: PathBuf = PathBuf::from("/state");
    let instance: &str = "3f9a3f9a3f9a3f9a3f9a3f9a3f9a3f9a";
    let journal: PathBuf = state
        .join(crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SERVICE_UNIT.current)
        .join("service")
        .join(instance);
    assert_eq!(
        state_dir_of_journal(journal.as_path(), instance),
        Some(state)
    );
    assert_eq!(
        state_dir_of_journal(Path::new("/elsewhere/journal"), instance),
        None
    );
    assert_eq!(
        state_dir_of_journal(journal.as_path(), "ffffffffffffffffffffffffffffffff"),
        None,
        "a journal of another instance names no state directory"
    );
}

/// A worktree is gone only when its Git directory is missing while the place that holds it is still there:
/// a repository on a drive that is not mounted proves nothing.
#[test]
fn a_linked_worktree_is_gone_when_its_directory_is_missing_under_a_common_directory_that_is_there()
{
    let machine: Machine = machine("units-gone-linked");
    let present: PathBuf = machine.linked("kept", true);
    let removed: PathBuf = machine.linked("removed", false);
    assert!(!worktree_is_gone(present.as_path()));
    assert!(worktree_is_gone(removed.as_path()));
    remove(machine.root.as_path());
}

/// What:
///  A worktree whose whole repository was deleted is gone:
///  the Git directory is missing,
///  the directory that held it is missing too,
///  and the directory above that one holds other entries.
/// Why:
///   This is the state a throwaway repository is left in when a proof deletes it:
/// on 2026-11-11 a deleted `/tmp/lfs-login-proof-*/repository-a` kept its units listening and its service retrying pushes,
/// because a missing place read as one a drive may still fill.
#[test]
fn a_worktree_whose_whole_repository_was_deleted_is_gone() {
    let machine: Machine = machine("units-gone-repository-deleted");
    let holder: PathBuf = machine.root.join("work");
    let repository: PathBuf = holder.join("repository-a");
    let git_dir: PathBuf = repository.join(".git");
    std::fs::create_dir_all(git_dir.as_path()).expect("the Git directory of a repository");
    std::fs::write(holder.join("kept.txt"), "another entry").expect("an entry beside it");
    assert!(
        !worktree_is_gone(git_dir.as_path()),
        "a repository that is there is not gone"
    );
    std::fs::remove_dir_all(repository.as_path()).expect("the repository is deleted");
    assert!(
        worktree_is_gone(git_dir.as_path()),
        "the directory that held the repository holds other entries, so the repository was deleted and nothing is left to serve"
    );
    remove(machine.root.as_path());
}

/// What:
///  A worktree in a repository that cannot be reached is not gone:
///  its mount point is there and holds nothing,
///  as a drive that is not mounted leaves it.
/// Why:
///   The proof that a repository is gone rests on the nearest directory above the Git directory that exists
///  (`unreachable_git_dir_proven_gone.rs`):
/// an empty one may be waiting for a drive,
/// and a directory holding other entries is one a repository was deleted from.
#[test]
fn a_worktree_in_a_repository_that_cannot_be_reached_is_not_gone() {
    let machine: Machine = machine("units-gone-unreachable");
    // The mount point is there and empty, as it is when a drive was not mounted: every path below it is missing.
    std::fs::create_dir_all(machine.root.join("drive-not-mounted")).expect("mount point");
    let unreachable: PathBuf = machine
        .root
        .join("drive-not-mounted/repository/.git/worktrees/topic");
    assert!(!worktree_is_gone(unreachable.as_path()));
    remove(machine.root.as_path());
}

#[test]
fn a_main_checkout_is_gone_when_its_git_directory_is_missing_beside_a_checkout_that_is_there() {
    let machine: Machine = machine("units-gone-main");
    std::fs::create_dir_all(machine.root.join("checkout")).expect("checkout");
    // A checkout folder that holds nothing at all is how the mount point of a drive that is not mounted looks.
    assert!(!worktree_is_gone(
        machine.root.join("checkout/.git").as_path()
    ));
    std::fs::write(machine.root.join("checkout/a-file"), b"").expect("a file of the checkout");
    assert!(worktree_is_gone(
        machine.root.join("checkout/.git").as_path()
    ));
    std::fs::create_dir_all(machine.root.join("checkout/.git")).expect("git directory");
    assert!(!worktree_is_gone(
        machine.root.join("checkout/.git").as_path()
    ));
    remove(machine.root.as_path());
}

/// The note makes an instance's worktree known,
/// and a note whose text does not hash to the instance names nothing.
#[test]
fn the_note_written_at_provisioning_maps_the_instance_to_its_worktree() {
    let machine: Machine = machine("units-note");
    let removed: PathBuf = machine.linked("removed", false);
    let instance: String = instance_of(removed.as_path());
    record_worktree(
        machine.runtime.as_path(),
        instance.as_str(),
        removed.as_path(),
    )
    .expect("note written");
    assert_eq!(
        worktree_of(&machine.folders(), instance.as_str()),
        UnitWorktree::Known(removed.clone())
    );
    // Written again with the same text, it stays.
    record_worktree(
        machine.runtime.as_path(),
        instance.as_str(),
        removed.as_path(),
    )
    .expect("note written again");
    let other: String = instance_of(machine.linked("another", false).as_path());
    std::fs::write(
        note_path(machine.runtime.as_path(), other.as_str()),
        removed.to_string_lossy().as_bytes(),
    )
    .expect("a note of another worktree");
    assert_eq!(
        worktree_of(&machine.folders(), other.as_str()),
        UnitWorktree::Unmapped
    );
    remove(machine.root.as_path());
}

/// What:
///  The note of a worktree whose Git directory is not text still maps its instance to that directory.
/// Why:
///   The note is read back and its path is hashed to find the instance it belongs to,
/// so a note that lost the path's bytes names no instance,
/// and the units of a removed worktree are never stopped (the survey says "unmapped").
#[test]
fn the_note_of_a_directory_that_is_not_text_maps_its_instance() {
    if !in_a_fixture_root_taking_any_name(
        "the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_units_of_removed_worktrees::tests::the_note_of_a_directory_that_is_not_text_maps_its_instance",
    ) {
        return;
    }
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let machine: Machine = machine("units-note-bytes");
    let removed: PathBuf = machine
        .linked("removed", false)
        .join(OsStr::from_bytes(b"c\xffmmon"));
    std::fs::create_dir_all(removed.as_path()).expect("Git directory");
    let instance: String = instance_of(removed.as_path());
    record_worktree(
        machine.runtime.as_path(),
        instance.as_str(),
        removed.as_path(),
    )
    .expect("note written");
    assert_eq!(
        worktree_of(&machine.folders(), instance.as_str()),
        UnitWorktree::Known(removed)
    );
    remove(machine.root.as_path());
}

/// What:
///  A note an earlier release wrote for a worktree whose Git directory ends with a line break names that worktree.
/// Why:
///   That release wrote the text and nothing after it,
/// so trimming one line break from the note names the sibling directory,
/// whose text hashes to another instance,
/// and the units of the removed worktree are never found again.
#[test]
fn a_note_of_an_earlier_release_whose_path_ends_with_a_line_break_names_that_worktree() {
    let machine: Machine = machine("units-note-line-break");
    let removed: PathBuf = machine.linked("topic\n", false);
    let sibling: PathBuf = machine.linked("topic", false);
    std::fs::create_dir_all(sibling.as_path()).expect("the sibling's Git directory");
    let instance: String = instance_of(removed.as_path());
    let note: PathBuf = note_path(machine.runtime.as_path(), instance.as_str());
    std::fs::create_dir_all(note.parent().expect("parent")).expect("the note folder");
    std::fs::write(note.as_path(), removed.to_string_lossy().as_bytes()).expect("an earlier note");
    assert_eq!(
        worktree_of(&machine.folders(), instance.as_str()),
        UnitWorktree::Known(removed),
        "the note names the worktree it was written for"
    );
    remove(machine.root.as_path());
}

/// What:
///  A note written by a release that spelled the directory as plain text is still read.
/// Why:
///   An upgrade must not lose the units it can already name,
/// so the older form has to keep mapping.
#[test]
fn a_note_of_plain_text_is_still_read() {
    let machine: Machine = machine("units-note-plain");
    let removed: PathBuf = machine.linked("removed", false);
    let instance: String = instance_of(removed.as_path());
    let note: PathBuf = note_path(machine.runtime.as_path(), instance.as_str());
    std::fs::create_dir_all(note.parent().expect("parent")).expect("the note folder");
    std::fs::write(note.as_path(), removed.to_string_lossy().as_bytes()).expect("an earlier note");
    assert_eq!(
        worktree_of(&machine.folders(), instance.as_str()),
        UnitWorktree::Known(removed)
    );
    remove(machine.root.as_path());
}

/// What:
///  An instance with no note is mapped by the `gitdirHex=` line of a record in its service journal.
/// Why:
///   The service writes the bytes beside the plain text in its records,
/// and that line is what names a directory whose path is not text.
#[test]
fn an_instance_is_mapped_by_the_bytes_in_its_journal_records() {
    if !in_a_fixture_root_taking_any_name(
        "the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_units_of_removed_worktrees::tests::an_instance_is_mapped_by_the_bytes_in_its_journal_records",
    ) {
        return;
    }
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let machine: Machine = machine("units-journal-bytes");
    let removed: PathBuf = machine
        .linked("removed", false)
        .join(OsStr::from_bytes(b"c\xffmmon"));
    std::fs::create_dir_all(removed.as_path()).expect("Git directory");
    let instance: String = instance_of(removed.as_path());
    let journal: PathBuf = machine
        .state
        .join("monochromatic-git-policy-cli/service")
        .join(instance.as_str());
    std::fs::create_dir_all(&journal).expect("journal");
    let bytes: String = crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path(removed.as_path());
    std::fs::write(
        journal.join("1.done"),
        format!("seq=1\ngitdirHex={bytes}\n"),
    )
    .expect("record");
    assert_eq!(
        worktree_of(&machine.folders(), instance.as_str()),
        UnitWorktree::Known(removed)
    );
    remove(machine.root.as_path());
}

/// An instance with no note is mapped by the `gitdir=` line of a record in its service journal,
/// when that line's text hashes to the instance.
#[test]
fn an_instance_without_a_note_is_mapped_by_its_journal_records() {
    let machine: Machine = machine("units-journal");
    let removed: PathBuf = machine.linked("removed", false);
    let instance: String = instance_of(removed.as_path());
    let journal: PathBuf = machine
        .state
        .join("monochromatic-git-policy-cli/service")
        .join(instance.as_str());
    std::fs::create_dir_all(&journal).expect("journal");
    std::fs::write(
        journal.join("1.done"),
        format!("seq=1\ngitdir={}\n", removed.display()),
    )
    .expect("record");
    assert_eq!(
        worktree_of(&machine.folders(), instance.as_str()),
        UnitWorktree::Known(removed)
    );
    let stranger: String = String::from("ffffffffffffffffffffffffffffffff");
    let stranger_journal: PathBuf = machine
        .state
        .join("monochromatic-git-policy-cli/service")
        .join(stranger.as_str());
    std::fs::create_dir_all(&stranger_journal).expect("journal");
    std::fs::write(
        stranger_journal.join("1.done"),
        format!("gitdir={}\n", machine.root.join("somewhere").display()),
    )
    .expect("record");
    assert_eq!(
        worktree_of(&machine.folders(), stranger.as_str()),
        UnitWorktree::Unmapped
    );
    remove(machine.root.as_path());
}

/// The survey sorts the instances that have a socket or a note.
#[test]
fn the_survey_names_the_gone_the_unmapped_and_counts_the_present() {
    let machine: Machine = machine("units-survey");
    let kept: PathBuf = machine.linked("kept", true);
    let gone: PathBuf = machine.linked("gone", false);
    let kept_instance: String = instance_of(kept.as_path());
    let gone_instance: String = instance_of(gone.as_path());
    let unknown: String = String::from("00000000000000000000000000000001");
    for (instance, git_dir) in [(&kept_instance, &kept), (&gone_instance, &gone)] {
        record_worktree(
            machine.runtime.as_path(),
            instance.as_str(),
            git_dir.as_path(),
        )
        .expect("note");
        machine.a_killed_services_socket_of(instance.as_str());
    }
    machine.a_killed_services_socket_of(unknown.as_str());
    let found: Survey = survey(&machine.folders());
    assert_eq!(
        found,
        Survey {
            gone: vec![gone_instance],
            unmapped: vec![unknown.clone()],
            journals_without_units: Vec::new(),
            present: 1
        }
    );
    remove(machine.root.as_path());
}

/// Where the record of the unit texts an earlier release left for one instance stands:
/// the notes folder of the runtime unit directory,
/// under the name that release gave it.
/// Why:
///  The sweep reads this path from the release's own parts,
///  so a record written where that release wrote it is removed there,
///  and a record of a live worktree is left where the fixture put it.
fn record_of(
    runtime_dir: &Path,
    instance: &str,
) -> PathBuf {
    return runtime_unit_dir(runtime_dir)
        .join(NOTES_FOLDER)
        .join(format!("{instance}{LOADED_TEXTS_ENDING}"));
}

/// Only the service of a gone worktree is ended,
/// and its note goes with it;
/// a present worktree's and an unmapped instance's files are never touched.
#[test]
fn the_sweep_stops_the_units_of_gone_worktrees_only() {
    let machine: Machine = machine("units-sweep");
    let kept: PathBuf = machine.linked("kept", true);
    let gone: PathBuf = machine.linked("gone", false);
    let kept_instance: String = instance_of(kept.as_path());
    let gone_instance: String = instance_of(gone.as_path());
    let unknown: String = String::from("00000000000000000000000000000001");
    for (instance, git_dir) in [(&kept_instance, &kept), (&gone_instance, &gone)] {
        record_worktree(
            machine.runtime.as_path(),
            instance.as_str(),
            git_dir.as_path(),
        )
        .expect("note");
        machine.a_killed_services_socket_of(instance.as_str());
    }
    machine.a_killed_services_socket_of(unknown.as_str());
    // What: the record of the texts the manager was told about, as an earlier release left it for each worktree.
    // Why:  no release since this one writes one, so the fixture writes what that release left,
    //       and the sweep of a gone worktree is the one thing that removes it.
    for instance in [kept_instance.as_str(), gone_instance.as_str()] {
        let record: PathBuf = record_of(machine.runtime.as_path(), instance);
        let digest: String = digest_of_bytes(instance.as_bytes());
        std::fs::create_dir_all(record.parent().expect("the notes folder"))
            .expect("the notes folder");
        std::fs::write(record.as_path(), format!("{digest}\n"))
            .expect("the record an earlier release left");
    }
    let outcome: SweepOutcome = stop_units_of_gone_worktrees(&machine.folders());
    assert_eq!(outcome.stopped, vec![gone_instance.clone()]);
    assert!(outcome.failed.is_empty(), "{:?}", outcome.failed);
    assert_eq!(outcome.survey.unmapped, vec![unknown.clone()]);
    assert!(
        outcome.survey.journals_without_units.is_empty(),
        "a socket file stands beside this instance, so a service of it could be running"
    );
    assert!(
        !note_path(machine.runtime.as_path(), gone_instance.as_str()).exists(),
        "the stopped instance's note is removed"
    );
    assert!(
        !socket_path(machine.runtime.as_path(), gone_instance.as_str()).exists(),
        "the stopped instance's socket file is removed, so it is not counted or stopped again"
    );
    assert!(
        socket_path(machine.runtime.as_path(), kept_instance.as_str()).exists(),
        "a present worktree's socket file stays"
    );
    assert_eq!(
        survey(&machine.folders()),
        Survey {
            gone: Vec::new(),
            unmapped: vec![unknown.clone()],
            journals_without_units: Vec::new(),
            present: 1
        }
    );
    assert!(
        note_path(machine.runtime.as_path(), kept_instance.as_str()).exists(),
        "a present worktree's note stays"
    );
    assert!(
        !record_of(machine.runtime.as_path(), gone_instance.as_str()).exists(),
        "the record of the unit texts an earlier release left for the stopped instance is removed with its note"
    );
    assert!(
        record_of(machine.runtime.as_path(), kept_instance.as_str()).exists(),
        "a present worktree's record of those texts stays"
    );
    remove(machine.root.as_path());
}

/// What:
///  A service that starts for a worktree that is gone stops its own socket and serves nothing:
///  the socket goes first so no connection starts it again,
///  and the service unit is never asked to stop,
///  because the service's own end is what stops it.
/// Why:
///   The journal is not removed here,
/// because this process is still one of its writers;
/// the note and the socket file stay so the sweep that asks the manager whether the service is gone
/// finds the instance and removes the journal then.
#[test]
fn a_service_whose_worktree_is_gone_stops_its_own_socket_and_serves_nothing() {
    let machine: Machine = machine("units-own-gone");
    let removed: PathBuf = machine.linked("gone", false);
    let instance: String = instance_of(removed.as_path());
    record_worktree(
        machine.runtime.as_path(),
        instance.as_str(),
        removed.as_path(),
    )
    .expect("note");
    machine.a_killed_services_socket_of(instance.as_str());
    let mut recorder: Recorder = Recorder::default();
    let gone: Option<PathBuf> =
        stop_own_socket_of_a_gone_worktree(&machine.folders(), instance.as_str(), &mut recorder)
            .expect("stopped");
    assert_eq!(gone, Some(removed));
    assert_eq!(
        recorder.stops(),
        vec![format!(
            "stop-alone {}",
            socket_unit_instance(instance.as_str())
        )]
    );
    assert!(
        note_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "the note stays, so the sweep that follows this process's exit finds the instance"
    );
    assert!(
        socket_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "the socket file stays with the note, and a later sweep removes both"
    );
    remove(machine.root.as_path());
}

/// A worktree on a device that is simply not mounted is not gone,
/// so the service that starts for it serves instead of stopping:
/// the missing administrative directory proves nothing while the repository that held it is missing too.
#[test]
fn a_service_whose_worktree_is_on_a_device_that_is_not_mounted_serves() {
    let machine: Machine = machine("units-own-unmounted");
    // The mount point is there and empty, as it is when a drive was not mounted: every path below it is missing.
    std::fs::create_dir_all(machine.root.join("drive-not-mounted")).expect("mount point");
    let unmounted: PathBuf = machine
        .root
        .join("drive-not-mounted/repository/.git/worktrees/topic");
    let instance: String = instance_of(unmounted.as_path());
    record_worktree(
        machine.runtime.as_path(),
        instance.as_str(),
        unmounted.as_path(),
    )
    .expect("note");
    machine.a_killed_services_socket_of(instance.as_str());
    assert_eq!(
        own_worktree_gone(&machine.folders(), instance.as_str()),
        None
    );
    let mut recorder: Recorder = Recorder::default();
    let gone: Option<PathBuf> =
        stop_own_socket_of_a_gone_worktree(&machine.folders(), instance.as_str(), &mut recorder)
            .expect("nothing stopped");
    assert_eq!(gone, None);
    assert!(recorder.stops().is_empty(), "{:?}", recorder.stops());
    assert!(
        note_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "the note of a worktree on an unmounted device stays"
    );
    remove(machine.root.as_path());
}

/// An instance that maps to nothing and one whose worktree is still there are both served:
/// a wrong guess would cut the units of a live worktree.
#[test]
fn a_service_whose_worktree_cannot_be_told_serves() {
    let machine: Machine = machine("units-own-unknown");
    let kept: PathBuf = machine.linked("kept", true);
    let kept_instance: String = instance_of(kept.as_path());
    record_worktree(
        machine.runtime.as_path(),
        kept_instance.as_str(),
        kept.as_path(),
    )
    .expect("note");
    machine.a_killed_services_socket_of(kept_instance.as_str());
    let unknown: String = String::from("00000000000000000000000000000001");
    machine.a_killed_services_socket_of(unknown.as_str());
    assert_eq!(
        own_worktree_gone(&machine.folders(), kept_instance.as_str()),
        None
    );
    assert_eq!(
        own_worktree_gone(&machine.folders(), unknown.as_str()),
        None
    );
    let mut recorder: Recorder = Recorder::default();
    assert_eq!(
        stop_own_socket_of_a_gone_worktree(
            &machine.folders(),
            kept_instance.as_str(),
            &mut recorder
        ),
        Ok(None)
    );
    assert_eq!(
        stop_own_socket_of_a_gone_worktree(&machine.folders(), unknown.as_str(), &mut recorder),
        Ok(None)
    );
    assert!(recorder.stops().is_empty(), "{:?}", recorder.stops());
    remove(machine.root.as_path());
}

/// A journal as a service of a worktree that committed long ago leaves it,
/// with one plan of a push waiting for a new try.
/// Why:
///   A journal younger than `A_FINISHED_RECORD_IS_READ` is kept for the client that may still read its landed batches,
/// so a control that judges what happens to a journal once those records may go needs one older than that,
/// and the plan is then the only entry that keeps it at all.
/// The journal is aged after the plan is written into it,
/// because writing that entry is a write to the journal's own folder.
fn a_journal_with_a_plan(
    machine: &Machine,
    instance: &str,
    git_dir: &Path,
    repository: &Path,
    oid: &str,
) -> PathBuf {
    let journal: PathBuf = machine.settled_journal_of(instance);
    let plan: crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan =
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan {
            git_dir: git_dir.to_path_buf(),
            item: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem {
                kind: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Push,
                repository: repository.to_path_buf(),
                git_dir: git_dir.to_path_buf(),
                branch_ref: String::from("refs/heads/main"),
                oid: String::from(oid),
                parent: String::from("fedcba9876543210fedcba9876543210fedcba98"),
                created: String::from("2026-11-11T08:55:00.000-05:00"),
                tries: 148,
                transport: false,
            },
            attempt: 149,
        };
    crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::save(
        journal
            .join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY)
            .as_path(),
        &plan,
    )
    .expect("the plan is kept");
    age_a_journal(journal.as_path());
    return journal;
}

/// One repository that is then deleted,
/// beside an entry that keeps the directory that held it holding something.
fn a_deleted_repository_under(
    machine: &Machine,
    name: &str,
) -> (PathBuf, PathBuf) {
    let holder: PathBuf = machine.root.join("work");
    let repository: PathBuf = holder.join(name);
    let git_dir: PathBuf = repository.join(".git");
    std::fs::create_dir_all(git_dir.as_path()).expect("the Git directory of a repository");
    std::fs::write(holder.join("kept.txt"), "another entry").expect("an entry beside it");
    std::fs::remove_dir_all(repository.as_path()).expect("the repository is deleted");
    return (git_dir, repository);
}

/// What:
///  The pushes a service kept for a repository that is gone end with it,
///  and the journal stays for the sweep that follows the service's own end.
/// Why:
///   A plan that stayed would be read by a service of this instance started later,
/// which would spend a try on a directory nothing can reach.
/// The journal is not removed here,
/// because the service that stops its own socket is still one of its writers:
/// its after-commit work publishes records on a thread of its own,
/// and a record published between a listing and a removal goes with the tree
/// (`service_files_of_a_stopped_instance.rs`).
/// The sweep proves the service gone before it removes the journal,
/// so the records of landed batches no client may still read are removed later and never discarded now.
#[test]
fn a_service_of_a_gone_worktree_ends_the_plan_of_that_repository_and_keeps_the_journal_for_the_sweep()
 {
    let machine: Machine = machine("units-own-gone-plans");
    let (git_dir, repository) = a_deleted_repository_under(&machine, "repository-a");
    let instance: String = instance_of(git_dir.as_path());
    record_worktree(
        machine.runtime.as_path(),
        instance.as_str(),
        git_dir.as_path(),
    )
    .expect("note");
    machine.a_killed_services_socket_of(instance.as_str());
    let journal: PathBuf = a_journal_with_a_plan(
        &machine,
        instance.as_str(),
        git_dir.as_path(),
        repository.as_path(),
        "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
    );
    let mut recorder: Recorder = Recorder::default();
    let gone: Option<PathBuf> =
        stop_own_socket_of_a_gone_worktree(&machine.folders(), instance.as_str(), &mut recorder)
            .expect("stopped");
    assert_eq!(gone, Some(git_dir.clone()));
    assert!(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_loaded::load(
            journal
                .join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY)
                .as_path()
        )
        .is_empty(),
        "the plan of the gone repository ended"
    );
    assert!(
        journal.exists(),
        "the journal stays, because this service is still one of its writers"
    );
    assert!(
        note_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "the note stays, so the sweep that follows this process's end finds the instance"
    );
    assert!(
        socket_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "the socket file stays with the note, and the sweep removes both"
    );
    // The sweep is a later process, and it reads the records this one left, which is what lets the journal go.
    let swept: SweepOutcome = stop_units_of_gone_worktrees(&machine.folders());
    assert_eq!(swept.stopped, vec![instance.clone()]);
    assert!(swept.journals_kept.is_empty(), "{:?}", swept.journals_kept);
    assert!(
        !journal.exists(),
        "the sweep removed the journal once the service was gone"
    );
    assert!(
        !note_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "and the note went with it"
    );
    remove(machine.root.as_path());
}

/// What:
///  A plan of a repository that is still there keeps the journal,
///  and the plan of the gone repository beside it ends.
/// Why:
///   A commit a person made is never discarded on a guess:
/// the journal of an instance may hold the work of a repository that exists,
/// and that work stays and is named.
#[test]
fn a_journal_that_keeps_a_plan_of_a_repository_that_is_there_stays() {
    let machine: Machine = machine("units-own-gone-plans-kept");
    let (git_dir, repository) = a_deleted_repository_under(&machine, "repository-a");
    let alive_repository: PathBuf = machine.root.join("alive");
    let alive_git_dir: PathBuf = alive_repository.join(".git");
    std::fs::create_dir_all(alive_git_dir.as_path()).expect("a repository that is there");
    let instance: String = instance_of(git_dir.as_path());
    record_worktree(
        machine.runtime.as_path(),
        instance.as_str(),
        git_dir.as_path(),
    )
    .expect("note");
    machine.a_killed_services_socket_of(instance.as_str());
    let journal: PathBuf = a_journal_with_a_plan(
        &machine,
        instance.as_str(),
        git_dir.as_path(),
        repository.as_path(),
        "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
    );
    let kept_plan: crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan =
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan {
            git_dir: alive_git_dir.clone(),
            item: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem {
                kind: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Push,
                repository: alive_repository.clone(),
                git_dir: alive_git_dir.clone(),
                branch_ref: String::from("refs/heads/main"),
                oid: String::from("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
                parent: String::new(),
                created: String::from("2026-11-11T08:55:00.000-05:00"),
                tries: 0,
                transport: false,
            },
            attempt: 1,
        };
    crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::save(
        journal
            .join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY)
            .as_path(),
        &kept_plan,
    )
    .expect("the plan of a repository that is there");
    let mut recorder: Recorder = Recorder::default();
    let gone: Option<PathBuf> =
        stop_own_socket_of_a_gone_worktree(&machine.folders(), instance.as_str(), &mut recorder)
            .expect("stopped");
    assert_eq!(gone, Some(git_dir));
    assert!(
        journal.exists(),
        "the plan of a repository that is there keeps the journal"
    );
    let plans: Vec<crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan> =
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_loaded::load(
            journal
                .join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY)
                .as_path(),
        );
    assert_eq!(
        plans.len(),
        1,
        "only the plan of the gone repository ended: {plans:?}"
    );
    assert_eq!(
        plans[0].git_dir, alive_git_dir,
        "the plan that stays is the one of the repository that is there"
    );
    remove(machine.root.as_path());
}

/// What a removal Git runs with the wrapper replaced leaves behind (`git worktree remove --force` through a foreign Git):
/// the note and the socket of that worktree,
/// and the sweep stops them once the administrative directory is gone.
#[test]
fn a_foreign_git_removal_leaves_units_that_the_sweep_stops() {
    let machine: Machine = machine("units-foreign-removal");
    let main: PathBuf = repository(machine.root.as_path(), "repository");
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../worktree"],
    );
    let admin: PathBuf = std::fs::canonicalize(main.join(".git/worktrees/worktree"))
        .expect("canonical administrative directory");
    let instance: String = instance_of(admin.as_path());
    record_worktree(
        machine.runtime.as_path(),
        instance.as_str(),
        admin.as_path(),
    )
    .expect("note written by provisioning");
    machine.a_killed_services_socket_of(instance.as_str());
    // Real Git, with no wrapper in front of it: the removal's own stop of the units never runs.
    git(
        main.as_path(),
        &["worktree", "remove", "--force", "../worktree"],
    );
    assert!(
        !admin.exists(),
        "the removal takes the administrative directory"
    );
    let outcome: SweepOutcome = stop_units_of_gone_worktrees(&machine.folders());
    assert_eq!(outcome.stopped, vec![instance.clone()]);
    assert!(outcome.failed.is_empty(), "{:?}", outcome.failed);
    assert_eq!(
        survey(&machine.folders()),
        Survey::default(),
        "nothing is left for the doctor to count"
    );
    remove(machine.root.as_path());
}

/// A refused ending is reported with its instance and keeps the note,
/// so that the next sweep tries again.
/// Why:
///   The address answers and no note names a process this command could end,
/// which is the state an earlier release's service leaves:
/// the sweep says so instead of reporting the instance stopped
/// (the review of `b896c60d97`,
/// finding 1).
#[test]
fn a_refused_stop_is_reported_and_its_note_kept_for_the_next_sweep() {
    let machine: Machine = machine("units-sweep-refused");
    let gone: PathBuf = machine.linked("gone", false);
    let gone_instance: String = instance_of(gone.as_path());
    record_worktree(
        machine.runtime.as_path(),
        gone_instance.as_str(),
        gone.as_path(),
    )
    .expect("note");
    // A service that takes connections and greets nothing, held by this control.
    let _listening: std::os::unix::net::UnixListener = machine.listening_on(gone_instance.as_str());
    let outcome: SweepOutcome = stop_units_of_gone_worktrees(&machine.folders());
    assert!(outcome.stopped.is_empty());
    assert_eq!(outcome.failed.len(), 1);
    assert_eq!(outcome.failed[0].0, gone_instance);
    assert!(
        outcome.failed[0].1.contains("still answers"),
        "the reason says the service was not ended: {:?}",
        outcome.failed[0].1
    );
    assert!(note_path(machine.runtime.as_path(), gone_instance.as_str()).exists());
    remove(machine.root.as_path());
}

/// What:
///  The survey keeps an instance that maps to nothing and still has a socket file apart from a journal that has nothing
///  beside it.
/// Why:
///   A socket file or a note is what makes a unit possible,
/// so an instance that has neither cannot be a unit that could not be matched:
/// only its journal is left,
/// and only a person can clear it
///  (M1 of the alpha.46 commit,
/// push and LFS release pass).
#[test]
fn the_survey_counts_a_journal_without_units_apart_from_an_instance_it_could_not_match() {
    let machine: Machine = machine("units-survey-journal-without-units");
    let with_a_unit: String = String::from("00000000000000000000000000000001");
    let journal_only: String = String::from("00000000000000000000000000000002");
    machine.a_killed_services_socket_of(with_a_unit.as_str());
    machine.journal_of(journal_only.as_str());
    let found: Survey = survey(&machine.folders());
    assert_eq!(
        found.unmapped,
        vec![with_a_unit],
        "a unit could be running for the instance a socket file stands beside"
    );
    assert_eq!(
        found.journals_without_units,
        vec![journal_only],
        "no unit of the second can exist"
    );
    assert_eq!(
        found.present, 0,
        "neither instance maps to a worktree that is there: {found:?}"
    );
    remove(machine.root.as_path());
}

/// A note that is a named pipe names nobody,
/// at the bound,
/// so a sweep of a removed worktree's units ends instead of waiting for a writer (issue 6415).
#[test]
fn a_note_that_is_a_named_pipe_names_nobody_at_once() {
    let machine: Machine = machine("units-note-named-pipe");
    let instance: &str = "0123456789abcdef";
    let note: PathBuf = note_path(machine.runtime.as_path(), instance);
    std::fs::create_dir_all(note.parent().expect("the note's folder")).expect("the notes folder");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::make_fifo(
        note.as_path(),
        0o600,
    )
    .expect("a named pipe where a note goes");
    let answered = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::finished_within({
        let runtime: PathBuf = machine.runtime.clone();
        let state: PathBuf = machine.state.clone();
        let named: String = String::from(instance);
        move || {
            return worktree_of(
                &UnitFolders {
                    runtime_dir: runtime.as_path(),
                    state_dir: Some(state.as_path()),
                },
                named.as_str(),
            );
        }
    });
    let Some(found) = answered else {
        panic!("a note that is a named pipe held the sweep")
    };
    assert_eq!(found, UnitWorktree::Unmapped, "a pipe names no worktree");
    remove(machine.root.as_path());
}

/// The variable that carries the runtime directory a stand-in service serves in.
const STAND_IN_DIRECTORY: &str = "CLI_GIT_TEST_STAND_IN_DIRECTORY";

/// The variable that carries the instance a stand-in service serves.
const STAND_IN_INSTANCE: &str = "CLI_GIT_TEST_STAND_IN_INSTANCE";

/// What:
///  The stand-in a control starts as a service of one instance:
///  it binds the address,
///  writes the note a service writes,
///  and takes connections without a word.
/// Why:
///   The state a sweep has to end is a live process at an address that greets nothing,
/// and only a process of its own can be at one:
/// the note names the process that wrote it,
/// and the kernel's handle for that process is what ends it.
///  It is `#[ignore]`d,
///  so a plain run of this module never starts it.
#[test]
#[ignore = "started by another control as a stand-in service of one instance"]
fn the_stand_in_service_binds_its_address_and_says_nothing() {
    let Some(directory) = std::env::var_os(STAND_IN_DIRECTORY) else {
        return;
    };
    let Some(named) = std::env::var_os(STAND_IN_INSTANCE) else {
        return;
    };
    // The instance this stand-in serves, as a name.
    let instance: String = named.to_string_lossy().into_owned();
    // The runtime directory it serves in.
    let runtime: PathBuf = PathBuf::from(directory);
    let folder: PathBuf = runtime.join(SOCKET_DIRECTORY);
    std::fs::create_dir_all(folder.as_path()).expect("the instance's folder");
    // The listener a service holds at this instance's address.
    let listener = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_instance_fixture_test_support::bind_the_address(
        &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::socket_address_of(
            runtime.as_path(),
            instance.as_str(),
        ),
    );
    // The note a service writes once it listens: this process and its birth identity.
    let note: PathBuf = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::path(
        folder.as_path(),
        instance.as_str(),
    );
    let pid: i32 = i32::try_from(std::process::id()).expect("a process number");
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::write(note.as_path(), pid)
        .expect("the note of this service");
    // What: Every connection this address takes, held open and never written to.
    // Why:  a service that takes connections and greets nothing is the state this control is about,
    //       and a client that waits for an answer must find none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (;;) { const [stream] = accept(listener); held.push(stream); }
    // ```
    let mut held: Vec<std::os::unix::net::UnixStream> = Vec::new();
    while let Ok((stream, _peer)) = listener.accept() {
        held.push(stream);
    }
}

/// What:
///  The sweep ends a service that takes connections and greets nothing,
///  and the process the note named is gone.
/// Why:
///   A sweep that answered "nothing serves here" and then let a live note block every removal
/// reported the instance stopped while the service kept running
/// (the review of `b896c60d97`,
///  finding 1):
/// the note is what proves which process to end,
/// and the address is what says whether it ended.
#[test]
fn the_sweep_ends_a_service_that_takes_connections_and_greets_nothing() {
    use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::{
        ChildTest,
        started,
    };
    let machine: Machine = machine("units-sweep-silent");
    let gone: PathBuf = machine.linked("gone", false);
    let instance: String = instance_of(gone.as_path());
    record_worktree(machine.runtime.as_path(), instance.as_str(), gone.as_path())
        .expect("the note of the worktree");
    // The stand-in service, which binds the address and writes its own note.
    let child: std::process::Child = started(ChildTest {
        exact_test: "the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_units_of_removed_worktrees::tests::the_stand_in_service_binds_its_address_and_says_nothing",
        environment: &[
            (STAND_IN_DIRECTORY, machine.runtime.as_os_str()),
            (STAND_IN_INSTANCE, std::ffi::OsStr::new(instance.as_str())),
        ],
        ignored: true,
        standard_output: std::process::Stdio::null(),
        ..ChildTest::default()
    });
    // The note the stand-in writes once it listens.
    let note: PathBuf = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::path(
        machine.runtime.join(SOCKET_DIRECTORY).as_path(),
        instance.as_str(),
    );
    // The instant this control gives up at, which is ten times the sweep's own wait for one address.
    let began: std::time::Instant = std::time::Instant::now();
    while !note.exists() {
        assert!(
            began.elapsed() < std::time::Duration::from_secs(20),
            "the stand-in service wrote no note, so nothing serves the instance"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(
        crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_is_gone_after_a_stop::address_state(
            &machine.address_of(instance.as_str())
        ),
        crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_is_gone_after_a_stop::AddressState::Serves,
        "the premise: the stand-in takes connections"
    );
    let outcome: SweepOutcome = stop_units_of_gone_worktrees(&machine.folders());
    assert_eq!(
        outcome.stopped,
        vec![instance.clone()],
        "the sweep ended the service it found: {:?}",
        outcome.failed
    );
    assert!(
        outcome.failed.is_empty(),
        "and it reported no instance it could not end: {:?}",
        outcome.failed
    );
    // What: The end of the stand-in, waited for with a bound of its own.
    // Why:  the signal is taken before the kernel ends the process, and a control that read the note before that
    //       would answer for a process that is still there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // waitWithin(child, 20_000).isOk()
    // ```
    let ended: Result<std::process::ExitStatus, std::io::Error> =
        monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
            child,
            std::time::Duration::from_secs(20),
        );
    assert!(
        ended.is_ok(),
        "the process the note named is gone: {:?}",
        ended.err()
    );
    assert!(
        service_is_gone(machine.runtime.as_path(), instance.as_str()),
        "and nothing of the instance is there any more"
    );
    assert!(
        !note_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "the sweep removed the note with the address"
    );
    remove(machine.root.as_path());
}

/// What:
///  A worktree that was made again while a survey was being worked through keeps its service.
/// Why:
///   The instance name is a hash of the Git directory,
/// so a worktree removed and re-added at the same path is the same instance:
/// the sweep asked the live service of a worktree that existed to leave,
/// on a survey taken before it existed
/// (the review of `b896c60d97`,
///  finding 4).
#[test]
fn a_worktree_that_came_back_keeps_its_service() {
    let machine: Machine = machine("units-interrupted-survey");
    // The worktree's Git directory, which is there: it was made again.
    let git_dir: PathBuf = machine.linked("topic", true);
    let instance: String = instance_of(git_dir.as_path());
    record_worktree(
        machine.runtime.as_path(),
        instance.as_str(),
        git_dir.as_path(),
    )
    .expect("the note of the worktree");
    // The live service of that worktree: an address that answers.
    let _listening: std::os::unix::net::UnixListener = machine.listening_on(instance.as_str());
    assert_eq!(
        stop_units_of_a_gone_worktree(&machine.folders(), instance.as_str()),
        Ok(false),
        "the worktree is there again, so nothing was done"
    );
    assert!(
        socket_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "and the live service's address is untouched"
    );
    assert!(
        note_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "and so is its note"
    );
    remove(machine.root.as_path());
}

/// The variable that tells the inner half of the drive folder control that it runs in a mount namespace of its own.
const DRIVE_FOLDER_SIDE: &str = "CLI_GIT_TEST_DRIVE_FOLDER_SIDE";

/// Mounts a tmpfs on `/run`,
/// which only the inner half does,
/// in its own mount namespace.
fn a_run_folder_of_this_namespace() -> bool {
    let mut command: std::process::Command = std::process::Command::new("mount");
    command.args(["-t", "tmpfs", "tmpfs", "/run"]);
    return monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound(&mut command, std::time::Duration::from_secs(60))
        .is_ok_and(|output| return output.status.success());
}

/// What:
///  A repository whose mount point went with its drive is not gone when the folder above is one drives are mounted in,
///  asked of `worktree_is_gone` itself,
///  and the same question beside an ordinary folder answers that it is gone.
/// Why:
///   `udisks` removes a mount point when its drive goes,
///  so the folder of the account under `/run/media` then looks like the folder of a deleted repository.
#[test]
fn a_repository_under_a_folder_drives_are_mounted_in_is_not_gone() {
    if std::env::var_os(DRIVE_FOLDER_SIDE).is_none() {
        let mut probe: std::process::Command = std::process::Command::new("unshare");
        probe.args([
            "--user",
            "--map-root-user",
            "--mount",
            "--propagation",
            "private",
            "mount",
            "-t",
            "tmpfs",
            "tmpfs",
            "/run",
        ]);
        let answered = monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound(&mut probe, std::time::Duration::from_secs(60))
            .expect("unshare runs");
        if !answered.status.success() {
            eprintln!(
                "skipped: this host lets no unprivileged process mount in a namespace of its own"
            );
            return;
        }
        let environment: [(&str, &std::ffi::OsStr); 1] =
            [(DRIVE_FOLDER_SIDE, std::ffi::OsStr::new("1"))];
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::passed(monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
            exact_test: "the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_units_of_removed_worktrees::tests::a_repository_under_a_folder_drives_are_mounted_in_is_not_gone",
            environment: environment.as_slice(),
            running_program: Some(monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ProgramRunningTheTest {
                program: "unshare",
                arguments_before_the_test_binary: &["--user", "--map-root-user", "--mount", "--propagation", "private"],
            }),
            ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
        });
        return;
    }
    assert!(
        a_run_folder_of_this_namespace(),
        "the inner half mounts its own /run"
    );
    std::fs::create_dir_all("/run/media/someone/another-disk").expect("the account's mount points");
    std::fs::create_dir_all("/run/ordinary/another-entry")
        .expect("an ordinary folder with an entry");
    assert!(
        worktree_is_gone(std::path::Path::new("/run/ordinary/repository/.git")),
        "the positive control: a repository deleted beside other entries is gone"
    );
    assert!(
        !worktree_is_gone(std::path::Path::new(
            "/run/media/someone/disk/repository/.git"
        )),
        "its mount point went with the drive"
    );
}

/// What:
///  A service of a worktree on a drive that is not mounted is never touched by the sweep:
///  its note,
///  socket file and journal all stay.
/// Why:
///  The missing directory under an empty mount point may come back,
///  so the worktree is not proven gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sweep(); expect(unmountedNote).toExist(); expect(unmountedSocket).toExist(); expect(unmountedJournal).toExist();
/// ```
#[test]
fn the_sweep_leaves_a_service_on_a_drive_not_mounted_alone() {
    let machine: Machine = machine("units-sweep-unmounted");
    let mount_point: PathBuf = machine.root.join("drive-not-mounted");
    std::fs::create_dir_all(mount_point.as_path()).expect("the empty mount point");
    let git_dir: PathBuf = mount_point.join("repository/.git/worktrees/topic");
    let instance: String = instance_of(git_dir.as_path());
    let journal: PathBuf = machine.aged_settled_journal_of(instance.as_str());
    record_worktree(
        machine.runtime.as_path(),
        instance.as_str(),
        git_dir.as_path(),
    )
    .expect("the note of the unmounted worktree");
    machine.a_killed_services_socket_of(instance.as_str());
    let outcome: SweepOutcome = stop_units_of_gone_worktrees(&machine.folders());
    assert!(outcome.stopped.is_empty(), "{outcome:?}");
    assert!(
        note_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "the unmounted worktree's note stays"
    );
    assert!(
        socket_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "the unmounted worktree's socket file stays"
    );
    assert!(journal.exists(), "its journal stays");
    remove(machine.root.as_path());
}

/// What:
///  The sweep ends the service of a gone worktree in one repository
///  and leaves a living repository's service,
///  note and journal untouched.
/// Why:
///  The sweep looks at every instance of the account,
///  and a living worktree's service is never its to touch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sweep(); expect(goneJournal).not.toExist(); expect(liveNote).toExist(); expect(liveSocket).toExist(); expect(liveJournal).toExist();
/// ```
#[test]
fn the_sweep_leaves_the_service_of_another_repository_that_lives_alone() {
    let machine: Machine = machine("units-sweep-other-repository");
    let gone: PathBuf = machine.linked("gone", false);
    let gone_instance: String = instance_of(gone.as_path());
    let gone_journal: PathBuf = machine.aged_settled_journal_of(gone_instance.as_str());
    record_worktree(
        machine.runtime.as_path(),
        gone_instance.as_str(),
        gone.as_path(),
    )
    .expect("the gone worktree's note");
    machine.a_killed_services_socket_of(gone_instance.as_str());
    let live_git_dir: PathBuf = machine.root.join("other-repository/.git/worktrees/live");
    std::fs::create_dir_all(live_git_dir.as_path()).expect("the other repository's worktree");
    let live_instance: String = instance_of(live_git_dir.as_path());
    let live_journal: PathBuf = machine.aged_settled_journal_of(live_instance.as_str());
    record_worktree(
        machine.runtime.as_path(),
        live_instance.as_str(),
        live_git_dir.as_path(),
    )
    .expect("the living repository's note");
    machine.a_killed_services_socket_of(live_instance.as_str());
    let outcome: SweepOutcome = stop_units_of_gone_worktrees(&machine.folders());
    assert_eq!(outcome.stopped, vec![gone_instance.clone()]);
    assert!(!gone_journal.exists(), "the gone worktree's journal went");
    assert!(
        note_path(machine.runtime.as_path(), live_instance.as_str()).exists(),
        "the living repository's note stays"
    );
    assert!(
        socket_path(machine.runtime.as_path(), live_instance.as_str()).exists(),
        "the living repository's socket file stays"
    );
    assert!(
        live_journal.exists(),
        "the living repository's journal stays"
    );
    remove(machine.root.as_path());
}

/// What:
///  A stale snapshot whose claimed push names no living process does not keep a gone worktree's service.
/// Why:
///  A snapshot of a worktree that was not removed can hold a claimed push whose push arrived long ago,
///  and the sweep must not read the file alone as a push still running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeStaleSnapshotClaim(gone); expect(stopUnitsOfGoneWorktrees().stopped).toContain(gone);
/// ```
#[test]
fn a_stale_snapshot_claim_does_not_keep_a_gone_worktrees_service() {
    let machine: Machine = machine("units-stale-snapshot");
    let gone: PathBuf = machine.linked("gone", false);
    let instance: String = instance_of(gone.as_path());
    record_worktree(machine.runtime.as_path(), instance.as_str(), gone.as_path()).expect("note");
    machine.a_killed_services_socket_of(instance.as_str());
    let work: PathBuf = machine
        .root
        .join("repository/.git")
        .join(crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_rescue::SNAPSHOT_DIRECTORY)
        .join(instance.as_str())
        .join("work");
    std::fs::create_dir_all(work.as_path()).expect("the snapshot's work folder");
    std::fs::write(
        work.join("claimed-push-d74238715b9d4239426b900873f7bfbaae9d6111-a37388cab120ba68"),
        b"{}",
    )
    .expect("a stale claimed push copy");
    let outcome: SweepOutcome = stop_units_of_gone_worktrees(&machine.folders());
    assert_eq!(
        outcome.stopped,
        vec![instance.clone()],
        "the stale snapshot did not keep the service: {:?}",
        outcome.failed
    );
    assert!(
        !note_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "the gone instance's note goes with its service"
    );
    assert!(
        !socket_path(machine.runtime.as_path(), instance.as_str()).exists(),
        "the gone instance's socket goes with its service"
    );
    remove(machine.root.as_path());
}

/// The service that runs the sweep ends no pass by ending itself:
/// its own worktree can go while it works,
/// and it stops by itself then.
#[test]
fn the_sweep_leaves_the_service_that_runs_it_alone() {
    let machine: Machine = machine("units-sweep-itself");
    let gone: PathBuf = machine.linked("gone", false);
    let instance: String = instance_of(gone.as_path());
    record_worktree(machine.runtime.as_path(), instance.as_str(), gone.as_path())
        .expect("the note of the worktree");
    machine.a_killed_services_socket_of(instance.as_str());
    let own: PathBuf = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::path(
        machine.runtime.join(SOCKET_DIRECTORY).as_path(),
        instance.as_str(),
    );
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_pid_note_of_an_instance::write(
        own.as_path(),
        i32::try_from(std::process::id()).expect("a process number"),
    )
    .expect("the note that names this process");
    let outcome: SweepOutcome = stop_units_of_gone_worktrees(&machine.folders());
    assert_eq!(outcome.survey.gone, vec![instance.clone()]);
    assert!(outcome.stopped.is_empty(), "{:?}", outcome.stopped);
    assert!(outcome.failed.is_empty(), "{:?}", outcome.failed);
    assert!(
        note_path(machine.runtime.as_path(), instance.as_str()).exists() && own.exists(),
        "its notes stay for the sweep of another service"
    );
    remove(machine.root.as_path());
}
