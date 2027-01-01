//! Controls for the end of a removed worktree's service:
//! the instance is read from the registration before the removal,
//! the service is ended only once the Git directory is gone,
//! and a refused removal leaves it alone.
//! The service is ended through the note that names its process,
//! so the controls hold addresses rather than a manager.

use super::*;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_files_of_a_stopped_instance_note_beside_socket::{
    note_path,
    record_worktree,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::socket_path;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;

/// A repository with one linked worktree whose instance has a socket,
/// and the runtime and state directories that hold it.
struct Fixture {
    root: PathBuf,
    runtime: PathBuf,
    state: PathBuf,
    common: PathBuf,
    worktree: PathBuf,
}

fn fixture_with_units(name: &str) -> Fixture {
    let root: PathBuf = fixture(name);
    let main: PathBuf = repository(root.as_path(), "main");
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../wt"],
    );
    // The runtime directory, short enough that a control can bind an address in it.
    let runtime: PathBuf =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_instance_fixture_test_support::a_short_runtime_directory();
    let state: PathBuf = root.join("state");
    std::fs::create_dir_all(&state).expect("state directory");
    let worktree: PathBuf = std::fs::canonicalize(root.join("wt")).expect("canonical worktree");
    let common: PathBuf =
        std::fs::canonicalize(main.join(".git")).expect("canonical common directory");
    return Fixture {
        root,
        runtime,
        state,
        common,
        worktree,
    };
}

impl Fixture {
    fn plan(&self) -> RemovePlan {
        return RemovePlan {
            target: self.worktree.clone(),
            operand: self.worktree.clone().into_os_string(),
            force: false,
        };
    }

    fn folders(&self) -> UnitFolders<'_> {
        return UnitFolders {
            runtime_dir: self.runtime.as_path(),
            state_dir: Some(self.state.as_path()),
        };
    }

    /// The service journal of an instance,
    /// as the unit's `--journal` names it,
    /// holding the records a service that committed leaves,
    /// all of them older than any client of them can look.
    fn journal_of(
        &self,
        instance: &str,
    ) -> PathBuf {
        let wrapper_state: PathBuf = self
            .state
            .join(crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SERVICE_UNIT.current);
        let journal: PathBuf = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_journal_folder_of_an_instance::journal_of(
            wrapper_state.as_path(),
            instance,
        );
        std::fs::create_dir_all(journal.join("busy")).expect("journal folder");
        std::fs::write(journal.join("1.done"), b"seq=1\n").expect("a finished batch");
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_instance_fixture_test_support::age_a_journal(journal.as_path());
        return journal;
    }
}

/// The instance comes from the registration the removal deletes,
/// the same text `instance_of` gives that Git directory.
#[test]
fn the_instance_is_read_from_the_registration_before_the_removal() {
    let fixture: Fixture = fixture_with_units("removal-units-before");
    let about: WorktreeAboutToGo =
        before_removal(fixture.common.as_path(), &fixture.plan()).expect("registered");
    assert_eq!(about.instance, instance_of(about.git_dir.as_path()));
    assert!(about.git_dir.starts_with(fixture.common.join("worktrees")));
    remove(fixture.root.as_path());
}

/// A directory that is no registration of the repository names no instance.
#[test]
fn a_directory_that_is_no_registration_names_no_instance() {
    let fixture: Fixture = fixture_with_units("removal-units-unregistered");
    let stranger: PathBuf = fixture.root.join("main");
    let plan: RemovePlan = RemovePlan {
        target: stranger.clone(),
        operand: stranger.into_os_string(),
        force: false,
    };
    assert_eq!(before_removal(fixture.common.as_path(), &plan), None);
    remove(fixture.root.as_path());
}

/// After a removal that took the Git directory,
/// the service of that instance is ended and its socket file goes.
#[test]
fn a_removed_worktrees_units_are_stopped_after_the_removal() {
    let fixture: Fixture = fixture_with_units("removal-units-removed");
    let about: WorktreeAboutToGo =
        before_removal(fixture.common.as_path(), &fixture.plan()).expect("registered");
    std::fs::write(
        socket_path(fixture.runtime.as_path(), about.instance.as_str()),
        b"listening",
    )
    .expect("socket file");
    git(
        fixture.common.as_path(),
        &[
            "worktree",
            "remove",
            "--force",
            fixture.worktree.to_str().expect("text"),
        ],
    );
    let stopped: bool = stop_units_after_removal(&about, &fixture.folders()).expect("ended");
    assert!(stopped);
    assert!(
        !socket_path(fixture.runtime.as_path(), about.instance.as_str()).exists(),
        "the stopped socket's file is removed"
    );
    remove(fixture.root.as_path());
}

/// What:
///  The removal the wrapper runs takes the journal of the removed worktree with its units,
///  once the journal holds nothing but the records of the batches that landed.
/// Why:
///   A removal through the wrapper is the everyday one,
/// and its state directory stayed behind just as a foreign removal's did;
/// nothing serves an instance whose worktree is gone again.
#[test]
fn a_removed_worktrees_journal_goes_with_its_units() {
    let fixture: Fixture = fixture_with_units("removal-units-journal");
    let about: WorktreeAboutToGo =
        before_removal(fixture.common.as_path(), &fixture.plan()).expect("registered");
    std::fs::write(
        socket_path(fixture.runtime.as_path(), about.instance.as_str()),
        b"listening",
    )
    .expect("socket file");
    let journal: PathBuf = fixture.journal_of(about.instance.as_str());
    git(
        fixture.common.as_path(),
        &[
            "worktree",
            "remove",
            "--force",
            fixture.worktree.to_str().expect("text"),
        ],
    );
    assert!(stop_units_after_removal(&about, &fixture.folders()).expect("ended"));
    assert!(
        !journal.exists(),
        "the journal of the removed worktree is removed with its units"
    );
    remove(fixture.root.as_path());
}

/// What:
///  A removal whose service is still there keeps the journal that service writes,
///  and the note and the socket file that name the instance,
///  so the next sweep finishes what this removal could not.
/// Why:
///   An address that answers is a service that is there,
/// so removing the journal then can take a record the service published in between
///  or make its next write fail;
/// without the note the instance is never surveyed again.
#[test]
fn a_removal_whose_service_may_still_run_keeps_the_journal_and_the_files_that_name_it() {
    let fixture: Fixture = fixture_with_units("removal-units-still-running");
    let about: WorktreeAboutToGo =
        before_removal(fixture.common.as_path(), &fixture.plan()).expect("registered");
    record_worktree(
        fixture.runtime.as_path(),
        about.instance.as_str(),
        about.git_dir.as_path(),
    )
    .expect("note");
    // The address of a service that is there, which this control holds.
    let listening: std::os::unix::net::UnixListener = std::os::unix::net::UnixListener::bind(
        socket_path(fixture.runtime.as_path(), about.instance.as_str()),
    )
    .expect("a service that answers at the instance's address");
    let journal: PathBuf = fixture.journal_of(about.instance.as_str());
    git(
        fixture.common.as_path(),
        &[
            "worktree",
            "remove",
            "--force",
            fixture.worktree.to_str().expect("text"),
        ],
    );
    let refused: Result<bool, String> = stop_units_after_removal(&about, &fixture.folders());
    assert!(
        refused.is_err(),
        "the removal says the service it found was not ended"
    );
    assert!(
        journal.exists(),
        "the journal of a service that may still write to it stays"
    );
    assert!(
        note_path(fixture.runtime.as_path(), about.instance.as_str()).exists(),
        "the note stays, so the next sweep finds the instance"
    );
    assert!(
        socket_path(fixture.runtime.as_path(), about.instance.as_str()).exists(),
        "the socket file stays with the note"
    );
    // The service ends, and the next sweep finishes what this removal could not.
    drop(listening);
    assert!(stop_units_after_removal(&about, &fixture.folders()).expect("ended"));
    assert!(
        !journal.exists(),
        "the journal goes once nothing of its service is there"
    );
    assert!(
        !note_path(fixture.runtime.as_path(), about.instance.as_str()).exists(),
        "the note goes with it on that sweep"
    );
    assert!(
        !socket_path(fixture.runtime.as_path(), about.instance.as_str()).exists(),
        "the socket file goes with it on that sweep"
    );
    remove(fixture.root.as_path());
}

/// What:
///  A removal that finds a record of a batch that did not land keeps the whole journal,
///  and the note goes with the units that were stopped,
///  because the person is told the journal is there.
/// Why:
///   A journal that holds unresolved work is work a person may still want,
/// and naming it to them is what makes leaving it honest;
/// the files that name the instance go so nothing counts the instance again.
#[test]
fn a_removal_that_leaves_unresolved_work_keeps_the_journal_and_names_it() {
    let fixture: Fixture = fixture_with_units("removal-units-unresolved");
    let about: WorktreeAboutToGo =
        before_removal(fixture.common.as_path(), &fixture.plan()).expect("registered");
    record_worktree(
        fixture.runtime.as_path(),
        about.instance.as_str(),
        about.git_dir.as_path(),
    )
    .expect("note");
    std::fs::write(
        socket_path(fixture.runtime.as_path(), about.instance.as_str()),
        b"listening",
    )
    .expect("socket file");
    let journal: PathBuf = fixture.journal_of(about.instance.as_str());
    let intent: PathBuf = journal.join("7.intent");
    std::fs::write(intent.as_path(), b"seq=7\n").expect("a batch that did not land");
    git(
        fixture.common.as_path(),
        &[
            "worktree",
            "remove",
            "--force",
            fixture.worktree.to_str().expect("text"),
        ],
    );
    assert!(stop_units_after_removal(&about, &fixture.folders()).expect("ended"));
    assert!(
        journal.exists(),
        "the journal of a batch that did not land stays whole"
    );
    assert!(
        intent.exists(),
        "the record of the batch that did not land stays"
    );
    assert!(
        !note_path(fixture.runtime.as_path(), about.instance.as_str()).exists(),
        "the note goes, because the person is told about the journal"
    );
    remove(fixture.root.as_path());
}

/// What:
///  A removal whose journal holds the records of landed batches
///  and the repository the service remembered for its rules warm takes the journal with its units.
/// Why:
///   That file names a repository and no record of a commit,
/// so keeping the folder for it asked a person to look at a journal that holds nothing of theirs at every removal
/// (issue 6322).
#[test]
fn a_removal_takes_the_journal_of_landed_batches_and_the_remembered_repository() {
    let fixture: Fixture = fixture_with_units("removal-units-remembered");
    let about: WorktreeAboutToGo =
        before_removal(fixture.common.as_path(), &fixture.plan()).expect("registered");
    record_worktree(
        fixture.runtime.as_path(),
        about.instance.as_str(),
        about.git_dir.as_path(),
    )
    .expect("note");
    std::fs::write(
        socket_path(fixture.runtime.as_path(), about.instance.as_str()),
        b"listening",
    )
    .expect("socket file");
    let journal: PathBuf = fixture.journal_of(about.instance.as_str());
    std::fs::write(
        journal.join(crate::the_background_commit_helper::landing_commits::service_rules_precompile::REMEMBERED_FILE),
        fixture.root.display().to_string().as_bytes(),
    )
    .expect("the repository the service remembered");
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_instance_fixture_test_support::age_a_journal(journal.as_path());
    git(
        fixture.common.as_path(),
        &[
            "worktree",
            "remove",
            "--force",
            fixture.worktree.to_str().expect("text"),
        ],
    );
    assert!(stop_units_after_removal(&about, &fixture.folders()).expect("ended"));
    assert!(
        !journal.exists(),
        "the journal of landed batches and the remembered repository goes with its units"
    );
    remove(fixture.root.as_path());
}

/// What:
///  A removal whose claim watch names only the worktree being removed takes the journal with its units.
/// Why:
///   A look at that note lists the work directory inside the Git directory the removal deletes,
/// so it leads a service to nothing,
/// and the only service that read it was the removed worktree's own.
#[test]
fn a_removal_takes_the_journal_of_a_claim_watch_that_names_only_that_worktree() {
    let fixture: Fixture = fixture_with_units("removal-units-watch-gone");
    let about: WorktreeAboutToGo =
        before_removal(fixture.common.as_path(), &fixture.plan()).expect("registered");
    record_worktree(
        fixture.runtime.as_path(),
        about.instance.as_str(),
        about.git_dir.as_path(),
    )
    .expect("note");
    std::fs::write(
        socket_path(fixture.runtime.as_path(), about.instance.as_str()),
        b"listening",
    )
    .expect("socket file");
    let journal: PathBuf = fixture.journal_of(about.instance.as_str());
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_instance_fixture_test_support::write_a_claim_watch_note(
        journal.as_path(),
        about.git_dir.as_path(),
    );
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_instance_fixture_test_support::age_a_journal(journal.as_path());
    git(
        fixture.common.as_path(),
        &[
            "worktree",
            "remove",
            "--force",
            fixture.worktree.to_str().expect("text"),
        ],
    );
    assert!(stop_units_after_removal(&about, &fixture.folders()).expect("ended"));
    assert!(
        !journal.exists(),
        "a claim watch of the removed worktree carries no work"
    );
    remove(fixture.root.as_path());
}

/// What:
///  A removal keeps the journal when it holds a batch that did not land,
///  however many entries beside it the removal would discard.
/// Why:
///   The record of a commit that has not landed is the only place the request and the commit are written together,
/// so it is what a person is told about and what keeps the folder.
#[test]
fn a_removal_keeps_the_journal_of_a_batch_that_did_not_land_beside_what_it_would_discard() {
    let fixture: Fixture = fixture_with_units("removal-units-unlanded-beside-discards");
    let about: WorktreeAboutToGo =
        before_removal(fixture.common.as_path(), &fixture.plan()).expect("registered");
    record_worktree(
        fixture.runtime.as_path(),
        about.instance.as_str(),
        about.git_dir.as_path(),
    )
    .expect("note");
    std::fs::write(
        socket_path(fixture.runtime.as_path(), about.instance.as_str()),
        b"listening",
    )
    .expect("socket file");
    let journal: PathBuf = fixture.journal_of(about.instance.as_str());
    std::fs::write(journal.join("7.intent"), b"seq=7\n").expect("a batch that did not land");
    std::fs::write(
        journal.join(crate::the_background_commit_helper::landing_commits::service_rules_precompile::REMEMBERED_FILE),
        fixture.root.display().to_string().as_bytes(),
    )
    .expect("the repository the service remembered");
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_instance_fixture_test_support::write_a_claim_watch_note(
        journal.as_path(),
        about.git_dir.as_path(),
    );
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_instance_fixture_test_support::age_a_journal(journal.as_path());
    git(
        fixture.common.as_path(),
        &[
            "worktree",
            "remove",
            "--force",
            fixture.worktree.to_str().expect("text"),
        ],
    );
    assert!(stop_units_after_removal(&about, &fixture.folders()).expect("ended"));
    assert!(
        journal.join("7.intent").exists(),
        "the record of the commit that has not landed stays"
    );
    assert!(journal.exists(), "a journal that holds work is kept whole");
    remove(fixture.root.as_path());
}

/// A removal that was refused leaves the Git directory,
/// and the service of the worktree stays.
#[test]
fn a_refused_removal_leaves_the_units_alone() {
    let fixture: Fixture = fixture_with_units("removal-units-refused");
    let about: WorktreeAboutToGo =
        before_removal(fixture.common.as_path(), &fixture.plan()).expect("registered");
    std::fs::write(
        socket_path(fixture.runtime.as_path(), about.instance.as_str()),
        b"listening",
    )
    .expect("socket file");
    let stopped: bool =
        stop_units_after_removal(&about, &fixture.folders()).expect("nothing to end");
    assert!(!stopped, "the Git directory is there, so nothing was ended");
    assert!(
        socket_path(fixture.runtime.as_path(), about.instance.as_str()).exists(),
        "and the socket file of a worktree that is still there stays"
    );
    remove(fixture.root.as_path());
}

/// A removal the name guard leaves to Git still deletes the registration the plan names,
/// so that worktree's service is ended once Git has removed it.
/// Why:
///  Reading the registration only through the name guard lost the instance whenever a second registration ended in the
///  name,
///  and the service,
///  which outlives its last client,
///  kept listening after Git's removal.
#[test]
fn a_removal_left_to_git_still_stops_the_units_of_the_removed_worktree() {
    let root: PathBuf = fixture("removal-units-left-to-git");
    let main: PathBuf = repository(root.as_path(), "main");
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../topic"],
    );
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "TOPIC", "../TOPIC"],
    );
    // The second worktree moves and a link is left at its old name, so two registrations name the topic directory.
    std::fs::rename(root.join("TOPIC"), root.join("upper-kept")).expect("move the second worktree");
    std::os::unix::fs::symlink(root.join("topic"), root.join("TOPIC"))
        .expect("leave a link at the old name");
    let common: PathBuf = std::fs::canonicalize(main.join(".git")).expect("common");
    let topic: PathBuf = std::fs::canonicalize(root.join("topic")).expect("canonical");
    // The runtime directory, short enough that a control can bind an address in it.
    let runtime: PathBuf =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_instance_fixture_test_support::a_short_runtime_directory();
    let state: PathBuf = root.join("state");
    std::fs::create_dir_all(&state).expect("state directory");
    let plan: RemovePlan = RemovePlan {
        target: topic.clone(),
        operand: topic.clone().into_os_string(),
        force: false,
    };
    // Git's suffix match finds two registrations for this name, so the wrapper leaves the removal to Git.
    assert!(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::registration_of(
            common.as_path(),
            topic.as_path(),
            plan.operand.as_os_str()
        )
        .is_err()
    );
    let about: WorktreeAboutToGo =
        before_removal(common.as_path(), &plan).expect("the registration names the units");
    let socket: PathBuf = socket_path(runtime.as_path(), about.instance.as_str());
    std::fs::write(socket.as_path(), b"listening").expect("socket file");
    git(
        main.as_path(),
        &["worktree", "remove", topic.to_str().expect("text")],
    );
    let folders: UnitFolders<'_> = UnitFolders {
        runtime_dir: runtime.as_path(),
        state_dir: Some(state.as_path()),
    };
    assert!(stop_units_after_removal(&about, &folders).expect("ended"));
    assert!(
        !socket.exists(),
        "the ended service's socket file is removed"
    );
    remove(root.as_path());
}

/// A worktree that never had a service costs the removal no look at an address.
#[test]
fn a_worktree_that_never_had_units_costs_the_manager_nothing() {
    let fixture: Fixture = fixture_with_units("removal-units-none");
    let about: WorktreeAboutToGo =
        before_removal(fixture.common.as_path(), &fixture.plan()).expect("registered");
    git(
        fixture.common.as_path(),
        &[
            "worktree",
            "remove",
            "--force",
            fixture.worktree.to_str().expect("text"),
        ],
    );
    assert!(!stop_units_after_removal(&about, &fixture.folders()).expect("nothing to end"));
    remove(fixture.root.as_path());
}
