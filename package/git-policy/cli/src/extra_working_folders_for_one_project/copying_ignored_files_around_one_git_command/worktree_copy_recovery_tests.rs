//! Recovery checks against real Git repositories:
//! registration,
//! discards with their notices,
//! and resumption.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;
/// The point several threads of a control must all reach,
/// which gives up after its own patience instead of waiting
/// for ever.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::Rendezvous;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::the_copy_owner_of_a_process_that_was_killed::dead_copy_owner;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_install_entry::InstalledPath;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::{
    adopt_journal,
    create_journal,
    create_journal_for,
    ensure_journal_root,
    journal_root,
    read_pending_journals,
    write_journal,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal_names_and_shapes::Journal;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::RecoveryDestinations;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::Registration;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::destination_registration;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_registration_naming::{
    NamedRegistration,
    registration_naming,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_selection::CopySelection;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage::{
    new_stage_container,
    stage_ignored_snapshot,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim::{
    claim_stage,
    claim_stage_for,
    stage_claims_exist,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_snapshot::StagedSnapshot;
use crate::extra_working_folders_for_one_project::reading_an_unfinished_copy_of_ignored_files::worktree_copy_unfilled_record_reading::unfilled_records_exist;
use crate::extra_working_folders_for_one_project::reading_an_unfinished_copy_of_ignored_files::worktree_copy_unfilled_record_words::{
    UnfilledCopy,
    decode_unfilled,
};
use std::os::unix::fs::PermissionsExt;

/// A repository with an ignored `cache` file and a linked worktree at `topic` that the copy would fill.
fn linked_source(root: &Path) -> (PathBuf, PathBuf) {
    let source: PathBuf = repository(root, "source");
    std::fs::write(source.join(".gitignore"), b"cache/\n").expect("gitignore");
    std::fs::create_dir_all(source.join("cache")).expect("cache");
    std::fs::write(source.join("cache/data"), b"payload").expect("data");
    let topic: PathBuf = root.join("topic");
    git(
        source.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "topic",
            topic.to_str().expect("utf8"),
        ],
    );
    return (
        std::fs::canonicalize(source).expect("canonical source"),
        std::fs::canonicalize(topic).expect("canonical topic"),
    );
}

/// The record of the worktree a recovery left unfilled,
/// read from the one record the journal root holds.
fn left_unfilled_record(common: &Path) -> Option<UnfilledCopy> {
    let root: PathBuf = journal_root(common);
    for listed in std::fs::read_dir(root.as_path()).ok()?.flatten() {
        let name: String = listed.file_name().to_string_lossy().into_owned();
        if !name.ends_with("unfilled") {
            continue;
        }
        let text: String = std::fs::read_to_string(listed.path()).ok()?;
        return decode_unfilled(text.as_str()).ok();
    }
    return None;
}

/// Creates a staged journal for a destination,
/// as an interrupted copy would have left it.
fn staged_journal(
    source: &Path,
    destination: &Path,
) -> PendingJournal {
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let snapshot: StagedSnapshot = stage_ignored_snapshot(
        &git_context(),
        source,
        new_stage_container(destination)
            .expect("container")
            .as_path(),
        &[],
        &CopySelection::Ignored,
    )
    .expect("staged");
    return create_journal_for(common.as_path(), destination, &snapshot, &dead_copy_owner())
        .expect("journal");
}

/// A repository's registrations decide whether a destination is registered:
/// the linked worktree it holds is,
/// and a directory no registration names is not,
/// whatever the destination's own `.git` file holds.
#[cfg(unix)]
#[test]
fn registration_answers_from_the_repository_registrations() {
    let root: PathBuf = fixture("recovery-registration");
    let (source, topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    assert_eq!(
        destination_registration(common.as_path(), topic.as_path()),
        Registration::Registered
    );
    let absent: PathBuf = root.join("absent");
    assert_eq!(
        destination_registration(common.as_path(), absent.as_path()),
        Registration::Unregistered
    );
    let other: PathBuf = root.join("other");
    std::fs::create_dir(other.as_path()).expect("other");
    std::fs::write(other.join(".git"), b"gitdir: /nonexistent/admin\n").expect("dangling pointer");
    assert_eq!(
        destination_registration(common.as_path(), other.as_path()),
        Registration::Unregistered
    );
    let plain: PathBuf = root.join("plain");
    std::fs::create_dir(plain.as_path()).expect("plain");
    std::fs::write(plain.join(".git"), b"not a pointer\n").expect("plain pointer");
    assert_eq!(
        destination_registration(common.as_path(), plain.as_path()),
        Registration::Unregistered
    );
    remove(root.as_path());
}

/// Git strips every trailing line feed and carriage return from a `.git` pointer (`read_gitfile_raw` in its `setup.c`),
/// so a pointer written by a Windows tool still names the administrative directory it holds:
/// the pending copy of the registered worktree is resumed instead of discarded.
#[test]
fn a_pointer_that_ends_in_a_carriage_return_is_still_followed() {
    let root: PathBuf = fixture("recovery-pointer-crlf");
    let (source, topic) = linked_source(root.as_path());
    let pending: PendingJournal = staged_journal(source.as_path(), topic.as_path());
    let pointer: PathBuf = topic.join(".git");
    let recorded: String =
        std::fs::read_to_string(pointer.as_path()).expect("the pointer Git wrote");
    std::fs::write(
        pointer.as_path(),
        format!("{}\r\n", recorded.trim_end_matches(['\n', '\r'])).as_bytes(),
    )
    .expect("the same pointer, ended the way a Windows tool ends a line");
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let report: RecoveryReport =
        recover_worktree_copy_transactions(common.as_path()).expect("recovered");
    assert_eq!(report.recovered, 1, "{:?}", report.notices);
    assert!(report.notices.is_empty(), "{:?}", report.notices);
    assert_eq!(
        std::fs::read(topic.join("cache/data")).expect("resumed copy"),
        b"payload"
    );
    assert!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .is_empty()
    );
    assert!(
        !PathBuf::from(pending.journal.stage_container.as_path()).exists(),
        "a finished copy takes its stage with it"
    );
    remove(root.as_path());
}

/// A destination whose pointer names a directory that is not there is still registered,
/// so its pending copy is kept and reported with its journal and stage whole.
#[test]
fn a_pointer_that_cannot_be_followed_keeps_the_pending_copy() {
    let root: PathBuf = fixture("recovery-pointer-unfollowable");
    let (source, topic) = linked_source(root.as_path());
    let pending: PendingJournal = staged_journal(source.as_path(), topic.as_path());
    let stage: PathBuf = PathBuf::from(pending.journal.stage_container.as_path());
    std::fs::write(topic.join(".git"), b"gitdir: /nonexistent/admin\n")
        .expect("a pointer to nothing");
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let report: RecoveryReport =
        recover_worktree_copy_transactions(common.as_path()).expect("recovered");
    assert_eq!(report.recovered, 0);
    let notice: &String = report.notices.first().expect("one notice");
    assert!(notice.contains("still registers"), "{notice}");
    assert!(
        stage.exists(),
        "the stage stays for the copy that may still be registered"
    );
    assert_eq!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .len(),
        1,
        "the journal stays"
    );
    assert!(
        !topic.join("cache/data").exists(),
        "nothing was written into the destination"
    );
    remove(root.as_path());
}

/// A copy whose stage recorded the registration it was made for,
/// as an add's copy does.
fn staged_journal_of_a_bound_copy(
    source: &Path,
    topic: &Path,
) -> (PendingJournal, PathBuf) {
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let binding = crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding::bind_registration(common.as_path(), topic)
        .expect("binding")
        .binding;
    let pending: PendingJournal = staged_journal(source, topic);
    let container: PathBuf = PathBuf::from(pending.journal.stage_container.as_path());
    crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_binding::record_stage_binding(
        container.as_path(),
        &binding,
    )
    .expect("recorded");
    return (pending, container);
}

/// A rewrite killed after `gitdir: /repo/.git` leaves a pointer that resolves to an existing directory outside `worktrees/`,
/// while the registration under `worktrees/` still names the destination:
/// recovery keeps the pending copy and reports the pointer it could not confirm.
#[test]
fn a_pointer_left_naming_the_repository_directory_keeps_the_pending_copy() {
    let root: PathBuf = fixture("recovery-pointer-repository");
    let (source, topic) = linked_source(root.as_path());
    let (_pending, stage) = staged_journal_of_a_bound_copy(source.as_path(), topic.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    // The path a rewrite reaches before the last component of the registration is written; it exists, and it is not
    // the registrations directory.
    std::fs::write(
        topic.join(".git"),
        format!("gitdir: {}\n", common.display()).as_bytes(),
    )
    .expect("a pointer cut before its last component");
    let report: RecoveryReport =
        recover_worktree_copy_transactions(common.as_path()).expect("recovered");
    assert_eq!(report.recovered, 0);
    let notice: &String = report.notices.first().expect("one notice");
    assert!(notice.contains("still registers"), "{notice}");
    assert!(
        stage.exists(),
        "the stage stays for the copy of a worktree that is still registered"
    );
    assert_eq!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .len(),
        1,
        "the journal stays"
    );
    assert!(
        !topic.join("cache/data").exists(),
        "nothing was written into the destination"
    );
    remove(root.as_path());
}

/// A command that replaces a pointer by unlinking it and creating it again leaves the destination without one for a moment,
/// and its registration still names it:
/// recovery keeps the pending copy instead of discarding it.
#[test]
fn a_pointer_missing_while_it_is_replaced_keeps_the_pending_copy() {
    let root: PathBuf = fixture("recovery-pointer-replacing");
    let (source, topic) = linked_source(root.as_path());
    let (_pending, stage) = staged_journal_of_a_bound_copy(source.as_path(), topic.as_path());
    std::fs::remove_file(topic.join(".git")).expect("the pointer is gone while it is replaced");
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let report: RecoveryReport =
        recover_worktree_copy_transactions(common.as_path()).expect("recovered");
    assert_eq!(report.recovered, 0);
    let notice: &String = report.notices.first().expect("one notice");
    assert!(notice.contains("still registers"), "{notice}");
    assert!(
        stage.exists(),
        "the stage stays for the copy of a worktree that is still registered"
    );
    assert_eq!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .len(),
        1,
        "the journal stays"
    );
    assert!(
        !topic.join("cache/data").exists(),
        "nothing was written into the destination"
    );
    remove(root.as_path());
}

/// A pointer that names a symbolic link pointing at itself cannot be resolved at all,
/// and the registration under `worktrees/` still names the destination:
/// the recovery check answers instead of failing,
/// and the pending copy stays.
#[test]
fn a_pointer_naming_a_symlink_loop_keeps_the_pending_copy_and_still_answers() {
    let root: PathBuf = fixture("recovery-pointer-symlink-loop");
    let (source, topic) = linked_source(root.as_path());
    let (_pending, stage) = staged_journal_of_a_bound_copy(source.as_path(), topic.as_path());
    std::os::unix::fs::symlink("loop", topic.join("loop")).expect("a link to itself");
    std::fs::write(topic.join(".git"), b"gitdir: loop\n").expect("a pointer into the loop");
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let report: RecoveryReport = recover_worktree_copy_transactions(common.as_path())
        .expect("the recovery check answers instead of failing");
    assert_eq!(report.recovered, 0);
    let notice: &String = report.notices.first().expect("one notice");
    assert!(notice.contains("still registers"), "{notice}");
    assert!(
        stage.exists(),
        "the stage stays for the copy of a worktree that is still registered"
    );
    assert_eq!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .len(),
        1,
        "the journal stays"
    );
    remove(root.as_path());
}

/// The registrations answer for a destination whose pointer names nothing,
/// names a directory outside the repository,
/// or names anything at all while the common directory has no linked worktree:
/// no registration names it,
/// so no copy is its.
#[test]
fn registration_answers_a_pointer_that_names_nothing_and_one_that_names_elsewhere() {
    let root: PathBuf = fixture("recovery-registration-pointers");
    let (source, _topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let naming_nothing: PathBuf = root.join("naming-nothing");
    std::fs::create_dir(naming_nothing.as_path()).expect("destination");
    std::fs::write(naming_nothing.join(".git"), b"gitdir: \r\n")
        .expect("a pointer with no directory");
    assert_eq!(
        destination_registration(common.as_path(), naming_nothing.as_path()),
        Registration::Unregistered
    );
    let elsewhere: PathBuf = root.join("admin");
    std::fs::create_dir(elsewhere.as_path())
        .expect("a directory that is no administrative directory");
    let foreign: PathBuf = root.join("foreign");
    std::fs::create_dir(foreign.as_path()).expect("destination");
    std::fs::write(
        foreign.join(".git"),
        format!("gitdir: {}\n", elsewhere.display()).as_bytes(),
    )
    .expect("a pointer outside the repository");
    assert_eq!(
        destination_registration(common.as_path(), foreign.as_path()),
        Registration::Unregistered
    );
    let without_worktrees: PathBuf = root.join("common-without-worktrees");
    std::fs::create_dir(without_worktrees.as_path()).expect("a common directory with no worktrees");
    assert_eq!(
        destination_registration(without_worktrees.as_path(), foreign.as_path()),
        Registration::Unregistered
    );
    remove(root.as_path());
}

/// How long an answer that must not wait may take in a control.
const PATIENCE: std::time::Duration = std::time::Duration::from_secs(20);

/// A named pipe at `path`,
/// which blocks whoever opens it for reading until a writer comes.
fn make_pipe(path: &Path) {
    use std::os::unix::ffi::OsStrExt;
    let name = std::ffi::CString::new(path.as_os_str().as_bytes()).expect("path text");
    // SAFETY: `name` is a NUL-terminated string that outlives the call.
    let result: libc::c_int = unsafe { libc::mkfifo(name.as_ptr(), 0o600) };
    assert_eq!(result, 0, "mkfifo {}", path.display());
}

/// A command killed while it rewrote the pointer of a registered worktree leaves the file empty,
/// and the worktree and its registration under the common directory are still there:
/// recovery is told nothing it can act on,
/// so it keeps the pending copy and reports the unknown state.
#[test]
fn a_pointer_left_empty_by_an_interrupted_rewrite_keeps_the_pending_copy() {
    let root: PathBuf = fixture("recovery-pointer-empty");
    let (source, topic) = linked_source(root.as_path());
    let pending: PendingJournal = staged_journal(source.as_path(), topic.as_path());
    let stage: PathBuf = PathBuf::from(pending.journal.stage_container.as_path());
    std::fs::write(topic.join(".git"), b"").expect("a pointer cut off before its path");
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let report: RecoveryReport =
        recover_worktree_copy_transactions(common.as_path()).expect("recovered");
    assert_eq!(report.recovered, 0);
    let notice: &String = report.notices.first().expect("one notice");
    assert!(notice.contains("still registers"), "{notice}");
    assert!(
        stage.exists(),
        "the stage stays for the copy that is still registered"
    );
    assert_eq!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .len(),
        1,
        "the journal stays"
    );
    assert!(
        !topic.join("cache/data").exists(),
        "nothing was written into the destination"
    );
    remove(root.as_path());
}

/// The administrative directory of the destination's registration,
/// read before a test disturbs the `gitdir` file inside it.
fn registration_of(
    common: &Path,
    destination: &Path,
) -> PathBuf {
    return match registration_naming(common, destination) {
        NamedRegistration::Named(admin) => admin,
        other => panic!("the registration is there: {other:?}"),
    };
}

/// A command that truncates a registration's `gitdir` file and pauses before rewriting it leaves the file empty,
/// while the administrative directory,
/// the destination and its pointer stay as they were:
/// nothing was read that could prove no registration names the destination,
/// so recovery keeps the journal and the stage and says so.
#[test]
fn a_gitdir_left_empty_keeps_the_pending_copy() {
    let root: PathBuf = fixture("recovery-registration-gitdir-empty");
    let (source, topic) = linked_source(root.as_path());
    let pending: PendingJournal = staged_journal(source.as_path(), topic.as_path());
    let stage: PathBuf = PathBuf::from(pending.journal.stage_container.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let admin: PathBuf = registration_of(common.as_path(), topic.as_path());
    std::fs::write(admin.join("gitdir").as_path(), b"").expect("a gitdir cut off before its path");
    let report: RecoveryReport =
        recover_worktree_copy_transactions(common.as_path()).expect("recovered");
    assert_eq!(report.recovered, 0);
    let notice: &String = report.notices.first().expect("one notice");
    assert!(notice.contains("could not be examined"), "{notice}");
    assert!(
        stage.exists(),
        "the stage stays for the copy of a worktree that may still be registered"
    );
    assert_eq!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .len(),
        1,
        "the journal stays"
    );
    assert!(
        !topic.join("cache/data").exists(),
        "nothing was written into the destination"
    );
    remove(root.as_path());
}

/// A command that unlinks a registration's `gitdir` file before writing it again leaves it gone for a moment,
/// while the administrative directory,
/// the destination and its pointer stay as they were:
/// a file that was not there to read proves nothing,
/// so recovery keeps the journal and the stage and says so.
#[test]
fn a_gitdir_unlinked_while_it_is_written_again_keeps_the_pending_copy() {
    let root: PathBuf = fixture("recovery-registration-gitdir-gone");
    let (source, topic) = linked_source(root.as_path());
    let pending: PendingJournal = staged_journal(source.as_path(), topic.as_path());
    let stage: PathBuf = PathBuf::from(pending.journal.stage_container.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let admin: PathBuf = registration_of(common.as_path(), topic.as_path());
    std::fs::remove_file(admin.join("gitdir").as_path())
        .expect("the gitdir is gone while it is written again");
    let report: RecoveryReport =
        recover_worktree_copy_transactions(common.as_path()).expect("recovered");
    assert_eq!(report.recovered, 0);
    let notice: &String = report.notices.first().expect("one notice");
    assert!(notice.contains("could not be examined"), "{notice}");
    assert!(
        stage.exists(),
        "the stage stays for the copy of a worktree that may still be registered"
    );
    assert_eq!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .len(),
        1,
        "the journal stays"
    );
    assert!(
        !topic.join("cache/data").exists(),
        "nothing was written into the destination"
    );
    remove(root.as_path());
}

/// A command that makes a directory unsearchable for a moment leaves every path through it unresolved,
/// while the registration,
/// the destination and its pointer stay unchanged:
/// resolution failing for a reason other than absence proves nothing,
/// so recovery keeps the journal and the stage and says so.
#[cfg(unix)]
#[test]
fn a_gitdir_that_cannot_be_resolved_keeps_the_pending_copy() {
    use std::os::unix::fs::PermissionsExt;
    let root: PathBuf = fixture("recovery-registration-unresolvable");
    let (source, topic) = linked_source(root.as_path());
    let pending: PendingJournal = staged_journal(source.as_path(), topic.as_path());
    let stage: PathBuf = PathBuf::from(pending.journal.stage_container.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let admin: PathBuf = registration_of(common.as_path(), topic.as_path());
    let closed: PathBuf = root.join("closed");
    std::fs::create_dir(closed.as_path()).expect("a directory another command closes for a moment");
    std::fs::set_permissions(closed.as_path(), std::fs::Permissions::from_mode(0o000))
        .expect("no search through it");
    std::fs::write(
        admin.join("gitdir").as_path(),
        format!("{}/see/.git\n", closed.display()).as_bytes(),
    )
    .expect("a gitdir recorded through the closed directory");
    let report: RecoveryReport =
        recover_worktree_copy_transactions(common.as_path()).expect("recovered");
    std::fs::set_permissions(closed.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("searchable again");
    assert_eq!(report.recovered, 0);
    let notice: &String = report.notices.first().expect("one notice");
    assert!(notice.contains("could not be examined"), "{notice}");
    assert!(
        stage.exists(),
        "the stage stays for the copy of a worktree that may still be registered"
    );
    assert_eq!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .len(),
        1,
        "the journal stays"
    );
    assert!(
        !topic.join("cache/data").exists(),
        "nothing was written into the destination"
    );
    remove(root.as_path());
}

/// `bind_registration` removes the terminating line feed alone,
/// so a registration whose `gitdir` begins with a space names the worktree inside the registration,
/// and a pending copy for that worktree is resumed rather than discarded.
#[cfg(unix)]
#[test]
fn a_recorded_path_that_begins_with_a_space_keeps_the_pending_copy() {
    if !in_a_fixture_root_taking_any_name(
        "extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery::tests::a_recorded_path_that_begins_with_a_space_keeps_the_pending_copy",
    ) {
        return;
    }
    use std::os::unix::ffi::OsStrExt;
    let root: PathBuf = fixture("recovery-registration-leading-space");
    let (source, _topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let worktrees: PathBuf = std::fs::canonicalize(common.join("worktrees")).expect("worktrees");
    let admin: PathBuf = worktrees.join("space");
    std::fs::create_dir(admin.as_path()).expect("an administrative directory");
    let destination: PathBuf = admin.join(std::ffi::OsStr::from_bytes(b" \xff"));
    std::fs::create_dir(destination.as_path()).expect("the worktree the registration names");
    std::fs::write(
        destination.join(".git"),
        format!("gitdir: {}\n", admin.display()).as_bytes(),
    )
    .expect("the pointer back to the registration");
    std::fs::write(admin.join("gitdir"), b" \xff/.git\n")
        .expect("a gitdir recorded relative to the registration");
    // The pair Git would leave passes the binding every copy is made against, so the space is part of the path it records.
    let _bound = crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding::bind_registration(
        common.as_path(),
        destination.as_path(),
    )
    .expect("a registration the binding accepts");
    let pending: PendingJournal = staged_journal(source.as_path(), destination.as_path());
    let stage: PathBuf = PathBuf::from(pending.journal.stage_container.as_path());
    let report: RecoveryReport =
        recover_worktree_copy_transactions(common.as_path()).expect("recovered");
    assert_eq!(report.recovered, 1, "{:?}", report.notices);
    assert!(report.notices.is_empty(), "{:?}", report.notices);
    assert_eq!(
        std::fs::read(destination.join("cache/data")).expect("resumed copy"),
        b"payload"
    );
    assert!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .is_empty()
    );
    assert!(!stage.exists(), "a finished copy takes its stage with it");
    remove(root.as_path());
}

/// A `.git` that another command replaced with a named pipe must be answered without waiting:
/// the pending check runs before every forwarded command,
/// so a pipe with no writer would stick a command in an unrelated worktree.
#[test]
fn a_pointer_that_is_a_named_pipe_is_answered_without_waiting() {
    let root: PathBuf = fixture("recovery-pointer-pipe");
    let (source, _topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let destination: PathBuf = root.join("piped");
    std::fs::create_dir(destination.as_path()).expect("destination");
    make_pipe(destination.join(".git").as_path());
    let (sender, receiver) = std::sync::mpsc::channel::<Registration>();
    std::thread::spawn(move || {
        let answer: Registration =
            destination_registration(common.as_path(), destination.as_path());
        let _sent: Result<(), _> = sender.send(answer);
    });
    let answer: Registration = receiver
        .recv_timeout(PATIENCE)
        .expect("the registration is answered without waiting for a writer");
    assert_eq!(answer, Registration::Unregistered);
    remove(root.as_path());
}

/// A pointer an interrupted rewrite left half written proves nothing about the registration either:
/// the file holds part of a pointer,
/// so neither its absence nor a registration elsewhere can be read from it.
#[test]
fn registration_answers_a_pointer_left_half_written() {
    let root: PathBuf = fixture("recovery-registration-half-written");
    let (source, _topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    for (name, content) in [
        ("cut-in-the-word", b"gitdir".as_slice()),
        ("cut-before-the-prefix", b"g".as_slice()),
    ] {
        let destination: PathBuf = root.join(name);
        std::fs::create_dir(destination.as_path()).expect("destination");
        std::fs::write(destination.join(".git"), content).expect("a pointer cut off mid-word");
        assert_eq!(
            destination_registration(common.as_path(), destination.as_path()),
            Registration::Unregistered,
            "{name}: no registration names this directory, so nothing is kept for it"
        );
    }
    remove(root.as_path());
}

/// A journal whose destination is no longer registered is discarded with the notice,
/// and its stage goes too.
#[cfg(unix)]
#[test]
fn unregistered_destination_is_discarded_with_notice() {
    let root: PathBuf = fixture("recovery-unregistered");
    let (source, topic) = linked_source(root.as_path());
    let pending: PendingJournal = staged_journal(source.as_path(), topic.as_path());
    let stage: PathBuf = PathBuf::from(pending.journal.stage_container.as_path());
    git(
        source.as_path(),
        &[
            "worktree",
            "remove",
            "--force",
            topic.to_str().expect("utf8"),
        ],
    );
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let report: RecoveryReport =
        recover_worktree_copy_transactions(common.as_path()).expect("recovered");
    assert_eq!(report.recovered, 0);
    assert_eq!(
        report.notices,
        vec![format!(
            "monochromatic-git-policy-cli: discarded an interrupted ignored-state copy for {}, which is no longer a registered worktree.",
            quote(topic.to_string_lossy().as_ref())
        )]
    );
    assert!(!stage.exists());
    assert!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .is_empty()
    );
    remove(root.as_path());
}

/// A journal whose stage is gone is discarded with the incomplete-ignored-files notice.
#[cfg(unix)]
#[test]
fn missing_stage_is_discarded_with_notice() {
    let root: PathBuf = fixture("recovery-missing-stage");
    let (source, topic) = linked_source(root.as_path());
    let pending: PendingJournal = staged_journal(source.as_path(), topic.as_path());
    std::fs::remove_dir_all(pending.journal.stage_container.as_path()).expect("stage removed");
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let report: RecoveryReport =
        recover_worktree_copy_transactions(common.as_path()).expect("recovered");
    assert_eq!(
        report.notices,
        vec![format!(
            "monochromatic-git-policy-cli: discarded an interrupted ignored-state copy into {} because its private stage is missing; ignored files there may be incomplete.",
            quote(topic.to_string_lossy().as_ref())
        )]
    );
    assert!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .is_empty()
    );
    remove(root.as_path());
}

/// A journal left in the installing phase with an intact stage is resumed and completed,
/// and the record that named the worktree as unfilled goes with the finished installation.
#[cfg(unix)]
#[test]
fn interrupted_installation_is_resumed() {
    let root: PathBuf = fixture("recovery-resume");
    let (source, topic) = linked_source(root.as_path());
    let pending: PendingJournal = staged_journal(source.as_path(), topic.as_path());
    let installing: Journal = Journal {
        phase: Phase::Installing,
        ..pending.journal.clone()
    };
    write_journal(pending.path.as_path(), &installing).expect("installing phase");
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let report: RecoveryReport =
        recover_worktree_copy_transactions(common.as_path()).expect("recovered");
    assert_eq!(report.recovered, 1);
    assert!(report.notices.is_empty(), "{:?}", report.notices);
    assert!(
        !unfilled_records_exist(common.as_path()).expect("pending check"),
        "a finished copy leaves no record of an unfilled worktree"
    );
    assert_eq!(
        std::fs::read(topic.join("cache/data")).expect("resumed copy"),
        b"payload"
    );
    assert!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .is_empty()
    );
    remove(root.as_path());
}

/// A resumption that cannot finish ends the transaction with a notice that names the failure,
/// keeps the destination's own differing entry,
/// is not counted as recovered,
/// and leaves the durable record that names the worktree as one whose ignored files are missing.
#[cfg(unix)]
#[test]
fn a_resumed_installation_that_fails_ends_with_a_notice_and_leaves_its_record() {
    let root: PathBuf = fixture("recovery-failed-resumption");
    let (source, topic) = linked_source(root.as_path());
    // The destination holds its own entry at a staged path, so finishing the copy would overwrite it.
    std::fs::create_dir_all(topic.join("cache")).expect("destination cache");
    std::fs::write(topic.join("cache/data"), b"differs").expect("differing entry");
    let pending: PendingJournal = staged_journal(source.as_path(), topic.as_path());
    write_journal(
        pending.path.as_path(),
        &Journal {
            phase: Phase::Installing,
            ..pending.journal.clone()
        },
    )
    .expect("installing phase");
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let report: RecoveryReport =
        recover_worktree_copy_transactions(common.as_path()).expect("recovered");
    assert_eq!(report.recovered, 0);
    let destination: String = quote(topic.to_string_lossy().as_ref());
    assert_eq!(
        report.notices,
        vec![format!(
            "monochromatic-git-policy-cli: ended an interrupted ignored-state copy into {destination} without finishing it. monochromatic-git-policy-cli: ignored-state installation failed for {destination}. Cause: monochromatic-git-policy-cli: ignored-state copy would overwrite differing destination entry \"cache/data\" in {destination}. That worktree stays named, by every command run in it, as one whose ignored files are missing, until it is removed or replaced."
        )]
    );
    assert_eq!(
        std::fs::read(topic.join("cache/data")).expect("kept"),
        b"differs"
    );
    assert!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .is_empty()
    );
    // The record the copy wrote before its first entry stays, and names this worktree and the source that still holds
    // what is missing; the line comes again from every later command run in that worktree until it is removed or
    // replaced.
    let record: UnfilledCopy =
        left_unfilled_record(common.as_path()).expect("a record that names the unfilled worktree");
    assert_eq!(
        record.destination,
        std::fs::canonicalize(topic.as_path()).expect("topic")
    );
    assert_eq!(record.source, source);
    assert!(unfilled_records_exist(common.as_path()).expect("pending check"));
    // A copy still running owns its record: the same pass says the failure once and does not repeat its own line.
    assert_eq!(report.notices.len(), 1);
    remove(root.as_path());
}

/// A copy from a main checkout that was killed after staging is resumed from its stage:
/// the dependencies,
/// the pnpm-style links and the build output arrive,
/// and the caches the rule leaves out never do.
#[cfg(unix)]
#[test]
fn an_interrupted_main_checkout_copy_is_resumed_from_its_stage() {
    let root: PathBuf = fixture("recovery-resume-main");
    let (source, topic) = linked_source(root.as_path());
    std::fs::write(
        source.join(".gitignore"),
        b"cache/\nnode_modules/\ntarget/\n.pnpm-store/\n",
    )
    .expect("gitignore");
    for (path, bytes) in [
        (
            "node_modules/.pnpm/dep@1/node_modules/dep/index.js",
            b"module".as_slice(),
        ),
        ("node_modules/.cache/jiti/x", b"cache"),
        ("target/debug/deps/libx.rlib", b"rlib"),
        ("target/debug/incremental/x", b"incremental"),
        (".pnpm-store/v11/ab", b"store"),
    ] {
        std::fs::create_dir_all(source.join(path).parent().expect("parent")).expect("directories");
        std::fs::write(source.join(path), bytes).expect("file");
    }
    std::os::unix::fs::symlink(
        ".pnpm/dep@1/node_modules/dep",
        source.join("node_modules/dep"),
    )
    .expect("link");
    let bin: PathBuf = source.join(".cache/chromapm-bin");
    std::fs::create_dir_all(bin.as_path()).expect("stand-in folder");
    std::fs::write(
        bin.join("answer"),
        b".pnpm-store\0target/debug/incremental\0".as_slice(),
    )
    .expect("stand-in answer");
    executable(
        bin.join("chromapm").as_path(),
        b"#!/bin/sh\nif [ \"$1\" = \"leaves-out\" ]; then exec cat \"$(dirname \"$0\")/answer\"; fi\nexit 1\n",
    );
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let snapshot: StagedSnapshot = stage_ignored_snapshot(
        &git_context(),
        source.as_path(),
        new_stage_container(topic.as_path())
            .expect("container")
            .as_path(),
        std::slice::from_ref(&topic),
        &CopySelection::MainCheckout,
    )
    .expect("staged");
    let pending: PendingJournal = create_journal_for(
        common.as_path(),
        topic.as_path(),
        &snapshot,
        &dead_copy_owner(),
    )
    .expect("journal");
    write_journal(
        pending.path.as_path(),
        &Journal {
            phase: Phase::Installing,
            ..pending.journal.clone()
        },
    )
    .expect("installing phase");
    let report: RecoveryReport =
        recover_worktree_copy_transactions(common.as_path()).expect("recovered");
    assert_eq!(report.recovered, 1);
    assert!(report.notices.is_empty(), "{:?}", report.notices);
    assert_eq!(
        std::fs::read(topic.join("node_modules/.pnpm/dep@1/node_modules/dep/index.js"))
            .expect("dependency"),
        b"module"
    );
    assert_eq!(
        std::fs::read_link(topic.join("node_modules/dep")).expect("link"),
        PathBuf::from(".pnpm/dep@1/node_modules/dep")
    );
    assert_eq!(
        std::fs::read(topic.join("target/debug/deps/libx.rlib")).expect("build"),
        b"rlib"
    );
    assert!(
        topic.join("cache/data").exists(),
        "the earlier ignored directory arrives too"
    );
    assert!(!topic.join("node_modules/.cache").exists());
    assert!(!topic.join("target/debug/incremental").exists());
    assert!(!topic.join(".pnpm-store").exists());
    assert!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .is_empty()
    );
    remove(root.as_path());
}

/// A journal already marked complete only has its cleanup finished,
/// and counts as recovered.
#[cfg(unix)]
#[test]
fn completed_journal_only_cleans_up() {
    let root: PathBuf = fixture("recovery-complete");
    let (source, topic) = linked_source(root.as_path());
    let pending: PendingJournal = staged_journal(source.as_path(), topic.as_path());
    write_journal(
        pending.path.as_path(),
        &Journal {
            phase: Phase::Complete,
            ..pending.journal.clone()
        },
    )
    .expect("complete phase");
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let report: RecoveryReport =
        recover_worktree_copy_transactions(common.as_path()).expect("recovered");
    assert_eq!(report.recovered, 1);
    assert!(!topic.join("cache").exists());
    assert!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .is_empty()
    );
    remove(root.as_path());
}

/// The pending check does nothing,
/// and creates nothing,
/// when no journal is pending;
/// it leaves a live owner's journal whole and recovers a dead owner's.
#[cfg(unix)]
#[test]
fn pending_check_leaves_a_live_journal_and_recovers_a_dead_one() {
    let root: PathBuf = fixture("recovery-pending-check");
    let (source, topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    recover_pending_worktree_copies(
        common.as_path(),
        RecoveryDestinations::OnlyThisWorktree(topic.as_path()),
        &git_context(),
        &mut Vec::new(),
    )
    .expect("nothing pending");
    assert!(
        !journal_root(common.as_path()).exists(),
        "the check creates no journal root"
    );
    let snapshot: StagedSnapshot = stage_ignored_snapshot(
        &git_context(),
        source.as_path(),
        new_stage_container(topic.as_path())
            .expect("container")
            .as_path(),
        &[],
        &CopySelection::Ignored,
    )
    .expect("staged");
    let live: PendingJournal = create_journal(common.as_path(), topic.as_path(), &snapshot)
        .expect("journal of this process");
    let mut notices: Vec<u8> = Vec::new();
    recover_pending_worktree_copies(
        common.as_path(),
        RecoveryDestinations::OnlyThisWorktree(topic.as_path()),
        &git_context(),
        &mut notices,
    )
    .expect("a live owner's journal is skipped");
    assert!(
        live.path.exists(),
        "a live owner keeps the journal for itself"
    );
    assert!(
        notices.is_empty(),
        "{}",
        String::from_utf8_lossy(notices.as_slice())
    );
    assert!(
        Path::new(live.journal.stage_container.as_path()).exists(),
        "its stage stays"
    );
    let dead: PendingJournal = staged_journal(source.as_path(), topic.as_path());
    recover_pending_worktree_copies(
        common.as_path(),
        RecoveryDestinations::OnlyThisWorktree(topic.as_path()),
        &git_context(),
        &mut notices,
    )
    .expect("a dead owner's journal is recovered");
    assert!(!dead.path.exists());
    assert!(
        live.path.exists(),
        "the live journal is still whole after the dead one went"
    );
    remove(root.as_path());
}

/// Taking over a dead owner's journal is one rename:
/// the first command gets it,
/// and a second command that still holds the old name gets nothing,
/// so a journal is never installed twice.
#[cfg(unix)]
#[test]
fn only_one_command_takes_over_a_dead_journal() {
    let root: PathBuf = fixture("recovery-single-winner");
    let (source, topic) = linked_source(root.as_path());
    let dead: PendingJournal = staged_journal(source.as_path(), topic.as_path());
    let first = dead_copy_owner();
    let second = dead_copy_owner();
    let won: PendingJournal = adopt_journal(&dead, &first)
        .expect("rename works")
        .expect("the first command wins");
    assert_eq!(won.owner_token(), Some(first.token()));
    assert!(won.path.exists());
    assert!(!dead.path.exists());
    assert!(
        adopt_journal(&dead, &second)
            .expect("rename works")
            .is_none(),
        "the old name is gone"
    );
    remove(root.as_path());
}

/// A stage left by a copy that died before its journal existed is removed by recovery,
/// with a notice and no count.
#[cfg(unix)]
#[test]
fn recovery_removes_a_stage_no_journal_names() {
    let root: PathBuf = fixture("recovery-abandoned-stage");
    let (source, topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let claim =
        claim_stage_for(common.as_path(), topic.as_path(), &dead_copy_owner()).expect("claim");
    std::fs::create_dir(claim.container()).expect("stage");
    std::fs::set_permissions(claim.container(), std::fs::Permissions::from_mode(0o700))
        .expect("private");
    std::fs::write(claim.container().join("half"), b"copied so far").expect("partial copy");
    let report = recover_worktree_copy_transactions(common.as_path()).expect("recovered");
    assert_eq!(report.recovered, 0);
    assert_eq!(report.notices.len(), 1);
    assert!(
        report.notices[0].contains("removed the stage"),
        "{:?}",
        report.notices
    );
    assert!(!claim.container().exists());
    assert!(!stage_claims_exist(common.as_path()).expect("claims"));
    remove(root.as_path());
}

/// A forwarded command that creates no worktree reaps the stage of a dead owner's claim,
/// and leaves alone the stage of a claim whose owner still runs.
#[cfg(unix)]
#[test]
fn the_pending_check_reaps_abandoned_stages_only_without_a_live_owner() {
    let root: PathBuf = fixture("recovery-pending-claim");
    let (source, topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let live = claim_stage(common.as_path(), topic.as_path()).expect("claim of this process");
    let dead = claim_stage_for(common.as_path(), topic.as_path(), &dead_copy_owner())
        .expect("claim of a dead process");
    for claim in [&live, &dead] {
        std::fs::create_dir(claim.container()).expect("stage");
        std::fs::set_permissions(claim.container(), std::fs::Permissions::from_mode(0o700))
            .expect("private");
    }
    let mut notices: Vec<u8> = Vec::new();
    recover_pending_worktree_copies(
        common.as_path(),
        RecoveryDestinations::OnlyThisWorktree(topic.as_path()),
        &git_context(),
        &mut notices,
    )
    .expect("reaped");
    assert!(
        live.container().exists(),
        "a live copy may still be staging"
    );
    assert!(!dead.container().exists(), "a dead owner's stage is reaped");
    assert!(
        stage_claims_exist(common.as_path()).expect("claims"),
        "the live claim stays"
    );
    assert!(String::from_utf8_lossy(notices.as_slice()).contains("removed the stage"));
    remove(root.as_path());
}

/// The summary line counts transactions with the singular or plural noun,
/// after the notices.
#[test]
fn report_writes_notices_then_summary() {
    let mut out: Vec<u8> = Vec::new();
    report_recovered(
        &RecoveryReport {
            recovered: 1,
            notices: vec![String::from("monochromatic-git-policy-cli: notice.")],
        },
        &mut out,
    )
    .expect("written");
    assert_eq!(
        String::from_utf8(out).expect("utf8"),
        "monochromatic-git-policy-cli: notice.\nmonochromatic-git-policy-cli: recovered ignored-state copies for 1 worktree transaction.\n"
    );
    let mut plural: Vec<u8> = Vec::new();
    report_recovered(
        &RecoveryReport {
            recovered: 2,
            notices: Vec::new(),
        },
        &mut plural,
    )
    .expect("written");
    assert_eq!(
        String::from_utf8(plural).expect("utf8"),
        "monochromatic-git-policy-cli: recovered ignored-state copies for 2 worktree transactions.\n"
    );
}

/// The bytes the TypeScript wrapper's own `writeJournal` wrote for a phase-installing journal,
/// with the base directory as `@BASE@`.
/// Generated by running `createWorktreeCopyJournal` and `writeJournal` from `package/git-policy/cli/src/worktree-copy/journal.ts` against a scratch base directory;
/// that file was deleted on 2026-10-13 in `642b6d72cb`,
/// so `git show 642b6d72cb^` holds it.
const INCUMBENT_JOURNAL: &str = "{\"createdEntries\":[{\"device\":\"7\",\"inode\":\"42\",\"relativePath\":\"cache\",\"selected\":true}],\"intendedEntries\":[\"cache\"],\"destinationRoot\":\"@BASE@/topic\",\"phase\":\"installing\",\"selectedRoots\":[\"cache\"],\"sourceRoot\":\"@BASE@/source\",\"stageContainer\":\"@BASE@/.cli-git-worktree-copy-abc\",\"stageRoot\":\"@BASE@/.cli-git-worktree-copy-abc/payload\",\"version\":1}\n";

/// A journal the incumbent wrote is read by the native wrapper with the same fields,
/// and recovered:
/// its destination is not a worktree,
/// so it is discarded with the incumbent's notice and its stage goes too.
#[cfg(unix)]
#[test]
fn incumbent_written_journal_is_recovered_natively() {
    let root: PathBuf = fixture("recovery-incumbent-journal");
    let common: PathBuf = root.join("common");
    std::fs::create_dir(common.as_path()).expect("common");
    let journal_root: PathBuf = ensure_journal_root(common.as_path()).expect("root");
    let base: String = root.to_string_lossy().into_owned();
    let stage: PathBuf = root.join(".cli-git-worktree-copy-abc");
    {
        use std::os::unix::fs::DirBuilderExt;
        std::fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(stage.join("payload"))
            .expect("private stage");
    }
    let text: String = INCUMBENT_JOURNAL.replace("@BASE@", base.as_str());
    let path: PathBuf = journal_root.join("6ff4c81f-f579-4616-b5d7-4c0694f77b6c.json");
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file(path.as_path(), text.as_bytes())
        .expect("incumbent journal");
    let pending: Vec<PendingJournal> = read_pending_journals(common.as_path()).expect("read");
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].journal.phase, Phase::Installing);
    assert_eq!(
        pending[0].journal.created_entries,
        vec![InstalledPath {
            device: 7,
            inode: 42,
            relative_path: b"cache".to_vec(),
            selected: true,
        }]
    );
    let report: RecoveryReport =
        recover_worktree_copy_transactions(common.as_path()).expect("recovered");
    assert_eq!(
        report.notices,
        vec![format!(
            "monochromatic-git-policy-cli: discarded an interrupted ignored-state copy for {}, which is no longer a registered worktree.",
            quote(format!("{base}/topic").as_str())
        )]
    );
    assert!(!stage.exists());
    assert!(
        read_pending_journals(common.as_path())
            .expect("none left")
            .is_empty()
    );
    remove(root.as_path());
}

/// A destination under something that is not a directory is unregistered,
/// while a registered worktree whose `.git` file cannot be read as a plain file is unconfirmed:
/// it is neither discarded nor a fault that stops the command that found it.
#[cfg(unix)]
#[test]
fn registration_tells_a_missing_destination_from_an_unreadable_pointer() {
    let root: PathBuf =
        std::fs::canonicalize(fixture("recovery-registration-faults")).expect("canonical");
    let (source, topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let file: PathBuf = root.join("a-file");
    std::fs::write(file.as_path(), b"not a directory").expect("file");
    assert_eq!(
        destination_registration(common.as_path(), file.join("below").as_path()),
        Registration::Unregistered
    );
    std::fs::remove_file(topic.join(".git")).expect("the pointer goes");
    std::fs::create_dir(topic.join(".git")).expect("a directory where the pointer file belongs");
    assert_eq!(
        destination_registration(common.as_path(), topic.as_path()),
        Registration::Unconfirmed
    );
    remove(root.as_path());
}

/// A stage that cannot be examined for any reason other than being absent is a fault,
/// not a missing stage.
#[cfg(unix)]
#[test]
fn a_stage_that_cannot_be_examined_is_a_fault_and_not_a_missing_stage() {
    let root: PathBuf = fixture("recovery-stage-blocked");
    let (source, topic) = linked_source(root.as_path());
    let mut pending: PendingJournal = staged_journal(source.as_path(), topic.as_path());
    let blocker: PathBuf = root.join("blocker");
    std::fs::write(blocker.as_path(), b"a file").expect("blocker");
    pending.journal.stage_container = blocker.join("stage");
    let failure: WorktreeCopyError =
        validate_stage(&pending).expect_err("the stage cannot be examined");
    assert!(
        failure
            .0
            .contains("could not validate worktree-copy recovery state"),
        "{}",
        failure.0
    );
    remove(root.as_path());
}

/// Commands that race for one dead journal at the same instant produce exactly one winner,
/// and the winner's journal is the only one left under any name.
#[cfg(unix)]
#[test]
fn racing_commands_take_a_dead_journal_exactly_once() {
    const RACERS: usize = 4;
    let root: PathBuf = fixture("recovery-race");
    let (source, topic) = linked_source(root.as_path());
    let dead: PendingJournal = staged_journal(source.as_path(), topic.as_path());
    let owners: Vec<_> = (0..RACERS)
        .map(|_racer| {
            return dead_copy_owner();
        })
        .collect();
    // What: `Rendezvous` is the crate's own point that every racer must reach, and its arrival gives up after the
    //  module's `PATIENCE` instead of waiting for ever.
    // Why:  a bare `Barrier` holds the whole run when one racer never arrives, so a serial run would stall the suite
    //  instead of failing this control with its own name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = new Rendezvous(4);   // every arrival gives up after the patience
    // ```
    let start: Rendezvous = Rendezvous::new(RACERS);
    let wins: usize = std::thread::scope(|scope| {
        let handles: Vec<_> = owners
            .iter()
            .map(|owner| {
                return scope.spawn(|| {
                    // What: `arrive` waits for the other three racers and answers false when they did not come.
                    // Why:  the four commands must race at one instant, so an arrival that gave up proved nothing.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (!start.arrive()) throw new Error('the four racers did not meet');
                    // ```
                    assert!(
                        start.arrive(),
                        "the four racing commands did not reach the point in the same moment"
                    );
                    return adopt_journal(&dead, owner).expect("rename works").is_some();
                });
            })
            .collect();
        return handles
            .into_iter()
            .map(|handle| {
                return handle.join().expect("racer ends");
            })
            .filter(|won| {
                return *won;
            })
            .count();
    });
    assert_eq!(wins, 1, "exactly one command takes the journal");
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    assert_eq!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .len(),
        1,
        "one journal remains, under the winner's name"
    );
    remove(root.as_path());
}

/// A journal whose owner is in another PID namespace and whose file is older than the patience is neither alive nor dead (owner,
/// 2026-11-04,
/// "Refuse and name it (Recommended)"):
/// recovery stops with an error that names the journal,
/// the owner,
/// its namespace and the `rm`,
/// and nothing is taken over,
/// finished or removed:
/// the journal and its stage stay.
#[cfg(unix)]
#[test]
fn a_journal_of_another_namespace_older_than_the_patience_stops_recovery_and_changes_nothing() {
    let root: PathBuf = fixture("recovery-foreign-expired");
    let (source, topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let snapshot: StagedSnapshot = stage_ignored_snapshot(
        &git_context(),
        source.as_path(),
        new_stage_container(topic.as_path())
            .expect("container")
            .as_path(),
        &[],
        &CopySelection::Ignored,
    )
    .expect("staged");
    let foreign = crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::CopyOwner {
        pid: 31337,
        birth_identity: String::from("linux:1"),
        pid_namespace: Some(String::from("pid:[1]")),
    };
    let pending: PendingJournal =
        create_journal_for(common.as_path(), topic.as_path(), &snapshot, &foreign)
            .expect("journal");
    std::fs::File::options()
        .write(true)
        .open(pending.path.as_path())
        .expect("open")
        .set_modified(
            std::time::SystemTime::now()
                - crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::process_numbers_in_other_containers::FOREIGN_OWNER_PATIENCE
                - std::time::Duration::from_secs(300),
        )
        .expect("age");
    let stage: PathBuf = PathBuf::from(pending.journal.stage_container.as_path());
    let refused = recover_worktree_copy_transactions(common.as_path())
        .expect_err("an expired foreign journal stops recovery");
    assert!(
        refused.0.contains(pending.path.to_string_lossy().as_ref())
            && refused.0.contains("31337")
            && refused.0.contains("pid:[1]")
            && refused.0.contains("rm -- "),
        "{}",
        refused.0
    );
    assert!(
        pending.path.exists() && stage.exists(),
        "the journal and its stage are untouched"
    );
    assert_eq!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .len(),
        1
    );
    remove(root.as_path());
}

/// Pending journals `[dead A, expired-foreign B]`:
/// the command refuses before it adopts,
/// finishes or removes A (sol-1 round 3,
/// P1 C).
#[cfg(unix)]
#[test]
fn an_expired_foreign_journal_after_a_dead_one_stops_recovery_before_the_dead_one_is_touched() {
    let root: PathBuf = fixture("recovery-foreign-after-dead");
    let (source, topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let foreign = crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::CopyOwner {
        pid: 31337,
        birth_identity: String::from("linux:1"),
        pid_namespace: Some(String::from("pid:[1]")),
    };
    let other: PathBuf = root.join("other");
    // Journals are read in name order, which holds random identifiers: journals are made until the dead one sorts before the foreign one.
    let (dead, expired): (PendingJournal, PendingJournal) = loop {
        let dead: PendingJournal = staged_journal(source.as_path(), topic.as_path());
        let snapshot: StagedSnapshot = stage_ignored_snapshot(
            &git_context(),
            source.as_path(),
            new_stage_container(other.as_path())
                .expect("container")
                .as_path(),
            &[],
            &CopySelection::Ignored,
        )
        .expect("staged");
        let expired: PendingJournal =
            create_journal_for(common.as_path(), other.as_path(), &snapshot, &foreign)
                .expect("journal");
        if dead.path.file_name() < expired.path.file_name() {
            break (dead, expired);
        }
        std::fs::remove_file(dead.path.as_path()).expect("discard the pair");
        std::fs::remove_file(expired.path.as_path()).expect("discard the pair");
    };
    std::fs::File::options()
        .write(true)
        .open(expired.path.as_path())
        .expect("open")
        .set_modified(
            std::time::SystemTime::now()
                - crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::process_numbers_in_other_containers::FOREIGN_OWNER_PATIENCE
                - std::time::Duration::from_secs(300),
        )
        .expect("age");
    let dead_stage: PathBuf = PathBuf::from(dead.journal.stage_container.as_path());
    let refused = recover_worktree_copy_transactions(common.as_path())
        .expect_err("an expired foreign journal stops recovery");
    assert!(refused.0.contains("31337"), "{}", refused.0);
    assert!(
        dead.path.exists() && dead_stage.exists(),
        "the dead owner's journal and stage are untouched: nothing changed"
    );
    assert!(expired.path.exists());
    remove(root.as_path());
}

/// A recoverable dead journal and an expired foreign stage claim:
/// recovery refuses before it adopts the journal (sol-1 round 4:
/// the stage owners are judged before the journals are touched,
/// not only before the sweep).
/// Planted:
/// judging the stages after the journal loop recovers the journal first and fails this control.
#[cfg(unix)]
#[test]
fn an_expired_foreign_stage_claim_stops_recovery_before_a_dead_journal_is_touched() {
    let root: PathBuf = fixture("recovery-foreign-stage-with-dead-journal");
    let (source, topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let dead: PendingJournal = staged_journal(source.as_path(), topic.as_path());
    let dead_stage: PathBuf = PathBuf::from(dead.journal.stage_container.as_path());
    let foreign = crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::CopyOwner {
        pid: 31337,
        birth_identity: String::from("linux:1"),
        pid_namespace: Some(String::from("pid:[1]")),
    };
    let _claim = claim_stage_for(common.as_path(), root.join("elsewhere").as_path(), &foreign)
        .expect("a foreign claim");
    let claim_path: PathBuf = std::fs::read_dir(
        crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::journal_root(common.as_path()),
    )
    .expect("the journal root")
    .flatten()
    .map(|entry| {
        return entry.path();
    })
    .find(|path| {
        return path.extension().is_some_and(|extension| {
            return extension == "stage";
        });
    })
    .expect("the claim file");
    std::fs::File::options()
        .write(true)
        .open(claim_path.as_path())
        .expect("open")
        .set_modified(
            std::time::SystemTime::now()
                - crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::process_numbers_in_other_containers::FOREIGN_OWNER_PATIENCE
                - std::time::Duration::from_secs(300),
        )
        .expect("age");
    let refused = recover_worktree_copy_transactions(common.as_path())
        .expect_err("an expired foreign claim stops recovery");
    assert!(refused.0.contains("31337"), "{}", refused.0);
    assert!(
        dead.path.exists() && dead_stage.exists(),
        "the dead journal and its stage are untouched"
    );
    assert_eq!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .len(),
        1
    );
    remove(root.as_path());
}

/// The registration a stage records is the one the copy was made for:
/// a destination another registration holds by the time recovery runs receives nothing,
/// and the notice names both registrations.
#[cfg(unix)]
#[test]
fn a_recorded_registration_that_is_gone_is_discarded_with_a_notice() {
    let root: PathBuf = fixture("recovery-registration-replaced");
    let (source, topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let binding =
        crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding::bind_registration(common.as_path(), topic.as_path())
            .expect("binding")
            .binding;
    let pending: PendingJournal = staged_journal(source.as_path(), topic.as_path());
    let container: PathBuf = PathBuf::from(pending.journal.stage_container.as_path());
    crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_binding::record_stage_binding(
        container.as_path(),
        &binding,
    )
    .expect("recorded");
    // Another command removes this worktree and registers another one at the same path, whose checkout has not run.
    git(
        source.as_path(),
        &[
            "worktree",
            "remove",
            "--force",
            topic.to_str().expect("utf8"),
        ],
    );
    git(
        source.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--no-checkout",
            "-b",
            "second",
            topic.to_str().expect("utf8"),
        ],
    );
    let report: RecoveryReport =
        recover_worktree_copy_transactions(common.as_path()).expect("recovered");
    assert_eq!(report.recovered, 0);
    let notice: &String = report.notices.first().expect("one notice");
    assert!(
        notice.contains(binding.admin.to_str().expect("utf8")),
        "the registration the copy was made for is named: {notice}"
    );
    assert!(notice.contains("is registered by"), "{notice}");
    assert!(
        !topic.join("cache").exists(),
        "the replacement registration received nothing"
    );
    assert!(
        !topic.join("tracked.txt").exists(),
        "the replacement registration's own checkout never ran"
    );
    assert!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .is_empty()
    );
    remove(root.as_path());
}

/// A recorded registration that still holds is resumed,
/// so the check never costs a copy that is still the right one.
#[cfg(unix)]
#[test]
fn a_recorded_registration_that_still_holds_is_resumed() {
    let root: PathBuf = fixture("recovery-registration-holds");
    let (source, topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let binding =
        crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding::bind_registration(common.as_path(), topic.as_path())
            .expect("binding")
            .binding;
    let pending: PendingJournal = staged_journal(source.as_path(), topic.as_path());
    let container: PathBuf = PathBuf::from(pending.journal.stage_container.as_path());
    crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_binding::record_stage_binding(
        container.as_path(),
        &binding,
    )
    .expect("recorded");
    let report: RecoveryReport =
        recover_worktree_copy_transactions(common.as_path()).expect("recovered");
    assert_eq!(report.recovered, 1);
    assert!(report.notices.is_empty(), "{:?}", report.notices);
    assert_eq!(
        std::fs::read(topic.join("cache/data")).expect("resumed copy"),
        b"payload"
    );
    remove(root.as_path());
}

/// A registration whose destination path holds bytes that are not text is read as registered:
/// the pointer Git wrote names the administrative directory with those bytes.
#[test]
fn a_registration_under_a_path_that_is_not_text_is_read() {
    if !in_a_fixture_root_taking_any_name(
        "extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery::tests::a_registration_under_a_path_that_is_not_text_is_read",
    ) {
        return;
    }
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStrExt;
    let root: PathBuf = fixture("recovery-registration-bytes");
    // The repository itself sits under a name that is not text, so the pointer Git writes in the destination holds those bytes.
    let repository_parent: PathBuf = root.join(std::ffi::OsStr::from_bytes(b"repo\xff"));
    std::fs::create_dir_all(repository_parent.as_path()).expect("repository parent");
    let source: PathBuf = repository(repository_parent.as_path(), "source");
    let parent: PathBuf = root.join(std::ffi::OsStr::from_bytes(b"dst\xfe"));
    std::fs::create_dir_all(parent.as_path()).expect("destination parent");
    let destination: PathBuf = parent.join("topic");
    let arguments: Vec<OsString> = ["worktree", "add", "--quiet", "-b", "topic"]
        .iter()
        .map(OsString::from)
        .chain([destination.clone().into_os_string()])
        .collect();
    git(source.as_path(), arguments.as_slice());
    let canonical: PathBuf = std::fs::canonicalize(destination).expect("canonical destination");
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    assert_eq!(
        destination_registration(common.as_path(), canonical.as_path()),
        Registration::Registered,
        "the registration is read from the pointer Git wrote"
    );
    remove(root.as_path());
}

/// A journal is one worktree's unfinished copy,
/// so a command in another linked worktree of the repository leaves it whole and says nothing about it,
/// and the worktree's own command resumes it.
/// Why:
/// Resuming installs the source's ignored state,
/// which costs minutes for a large checkout;
/// a command in another worktree paid for it silently before this (`doc/planning/cli-git-owed-copy-off-other-commands-path.md`).
/// The worktree fills itself at its first command,
/// so a line in another worktree asks for nothing.
#[cfg(unix)]
#[test]
fn a_command_in_another_worktree_leaves_a_killed_copys_journal_to_the_worktree_it_fills() {
    let root: PathBuf = fixture("recovery-journal-other-worktree");
    let (source, topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let pending: PendingJournal = staged_journal(source.as_path(), topic.as_path());
    git(
        source.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "other",
            root.join("other").to_str().expect("utf8"),
        ],
    );
    let other: PathBuf = std::fs::canonicalize(root.join("other")).expect("canonical other");
    let mut said: Vec<u8> = Vec::new();
    recover_pending_worktree_copies(
        common.as_path(),
        RecoveryDestinations::OnlyThisWorktree(other.as_path()),
        &git_context(),
        &mut said,
    )
    .expect("the pass");
    let told: String = String::from_utf8_lossy(said.as_slice()).into_owned();
    assert!(
        !topic.join("cache/data").exists(),
        "no command in another worktree installs into a worktree it does not run in"
    );
    assert_eq!(
        told, "",
        "a command in another worktree says nothing of the killed copy's journal: {told}"
    );
    assert_eq!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .len(),
        1,
        "the journal stays for that worktree's own command"
    );
    assert!(
        Path::new(pending.journal.stage_container.as_path()).exists(),
        "and so does its stage"
    );
    // The worktree's own command resumes it, and the journal goes with the copy it finishes.
    let mut resumed: Vec<u8> = Vec::new();
    recover_pending_worktree_copies(
        common.as_path(),
        RecoveryDestinations::OnlyThisWorktree(topic.as_path()),
        &git_context(),
        &mut resumed,
    )
    .expect("the worktree's own command resumes it");
    assert_eq!(
        std::fs::read(topic.join("cache/data")).expect("resumed copy"),
        b"payload"
    );
    assert!(
        !pending.path.exists(),
        "a finished copy takes its journal with it"
    );
    remove(root.as_path());
}

/// What:
///  A record that one worktree's ignored-state copy ended,
///  with a dead owner,
///  written where a killed copy writes it.
/// Why:
///  The controls about which command names that worktree start from the record such a copy leaves,
///  instead of racing a kill to make one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rememberUnfilled({ journal: join(journalRoot(common), `${token}.json`), destination, identity, source, owner: deadCopyOwner().token() });
/// ```
fn an_ended_copy_record(
    common: &Path,
    destination: &Path,
    source: &Path,
    token: &str,
) -> PathBuf {
    let root: PathBuf = ensure_journal_root(common).expect("the records folder");
    let journal: PathBuf = root.join(format!("{token}.json"));
    let identity: crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId =
        crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(destination)
            .expect("the worktree's identity");
    crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record::remember_unfilled(
        journal.as_path(),
        destination,
        identity,
        source,
        Some(dead_copy_owner().token().as_str()),
    )
    .expect("the record of the copy that ended");
    return crate::extra_working_folders_for_one_project::reading_an_unfinished_copy_of_ignored_files::worktree_copy_unfilled_record_words::unfilled_path_of(
        journal.as_path(),
    );
}

/// What:
///  A command in another worktree names no worktree whose ignored-state copy ended,
///  and the record that names it stays for the command run in that worktree.
/// Why:
///  Issue 6339 owes "one stale worktree should not put a warning on every command of every other session":
///  the line is longer than the answer of the command that prints it,
///  it arrives on standard error before that answer,
///  and it names a worktree the reader is not in.
///  Nothing is lost by not printing it there:
///  the two moments where another worktree's missing state matters name it where they happen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = await anEndedCopyRecord(common, topic, source, '8f14e45f');
/// const told = await recover(common, { onlyWorktree: other });
/// expect(told).not.toContain('holds less than');
/// expect(await unfilledRecordExists(common)).toBe(true);
/// ```
#[cfg(unix)]
#[test]
fn a_command_in_another_worktree_names_no_worktree_whose_copy_ended() {
    let root: PathBuf = fixture("recovery-unfilled-record-other-worktree");
    let (source, topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let other: PathBuf = a_second_worktree(root.as_path(), source.as_path());
    let record: PathBuf = an_ended_copy_record(
        common.as_path(),
        topic.as_path(),
        source.as_path(),
        "8f14e45f",
    );
    let mut said: Vec<u8> = Vec::new();
    recover_pending_worktree_copies(
        common.as_path(),
        RecoveryDestinations::OnlyThisWorktree(other.as_path()),
        &git_context(),
        &mut said,
    )
    .expect("the pass");
    let told: String = String::from_utf8_lossy(said.as_slice()).into_owned();
    assert!(
        !told.contains("holds less than"),
        "a command in another worktree names no worktree whose copy ended: {told}"
    );
    assert!(
        !told.contains(quote(topic.to_string_lossy().as_ref()).as_str()),
        "and it does not name that worktree's path: {told}"
    );
    assert!(
        record.exists(),
        "the record stays, because the worktree it names still stands"
    );
    remove(root.as_path());
}

/// What:
///  The same pass run for the worktree the record names still answers with that line,
///  with the way that loses nothing and who tries the copy again.
/// Why:
///  The control above must not pass because every line went away:
///  a person in that worktree reads what holds less than the source ignores,
///  and what settles it.
///  The record this helper plants is one a kill cut off,
///  so its line promises the next command in that worktree tries the copy again and names no removal,
///  which is the record's own answer and not this pass's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const told = await recover(common, { onlyWorktree: topic });
/// expect(told).toContain('holds less than'); expect(told).toContain(topic); expect(told).toContain('tries that copy again');
/// ```
#[cfg(unix)]
#[test]
fn the_worktree_a_record_names_still_answers_with_that_line() {
    let root: PathBuf = fixture("recovery-unfilled-record-own-worktree");
    let (source, topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let record: PathBuf = an_ended_copy_record(
        common.as_path(),
        topic.as_path(),
        source.as_path(),
        "9e3779b9",
    );
    let mut said: Vec<u8> = Vec::new();
    recover_pending_worktree_copies(
        common.as_path(),
        RecoveryDestinations::OnlyThisWorktree(topic.as_path()),
        &git_context(),
        &mut said,
    )
    .expect("the pass");
    let told: String = String::from_utf8_lossy(said.as_slice()).into_owned();
    assert!(
        told.contains("holds less than"),
        "the worktree the record names is named to its own command: {told}"
    );
    assert!(
        told.contains(quote(topic.to_string_lossy().as_ref()).as_str()),
        "the line names the worktree: {told}"
    );
    assert!(
        told.contains("tries that copy again"),
        "and who tries the copy again: {told}"
    );
    assert!(record.exists(), "the record stands while the worktree does");
    remove(root.as_path());
}

/// What:
///  A record whose worktree is gone is still settled by a command in any worktree,
///  with no line about it.
/// Why:
///  No command is left to run in a worktree that is gone,
///  so nothing else could ever settle its record;
///  the settling stays open to every command (the pass that runs before every forwarded command),
///  which is behaviour this change must not lose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = await anEndedCopyRecord(common, topic, source, '45c48cce');
/// git(source, ['worktree', 'remove', topic]);
/// const told = await recover(common, { onlyWorktree: other });
/// expect(record.exists()).toBe(false); expect(told).not.toContain('holds less than');
/// ```
#[cfg(unix)]
#[test]
fn a_record_whose_worktree_is_gone_is_settled_by_a_command_in_any_worktree() {
    let root: PathBuf = fixture("recovery-unfilled-record-of-a-gone-worktree");
    let (source, topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let other: PathBuf = a_second_worktree(root.as_path(), source.as_path());
    let record: PathBuf = an_ended_copy_record(
        common.as_path(),
        topic.as_path(),
        source.as_path(),
        "45c48cce",
    );
    git(
        source.as_path(),
        &["worktree", "remove", topic.to_str().expect("utf8")],
    );
    assert!(!topic.exists(), "the worktree is gone");
    let mut said: Vec<u8> = Vec::new();
    recover_pending_worktree_copies(
        common.as_path(),
        RecoveryDestinations::OnlyThisWorktree(other.as_path()),
        &git_context(),
        &mut said,
    )
    .expect("the pass");
    let told: String = String::from_utf8_lossy(said.as_slice()).into_owned();
    assert!(
        !record.exists(),
        "a command in another worktree settles the record of a worktree that is gone: {told}"
    );
    assert!(
        !told.contains("holds less than"),
        "and says nothing about a worktree nobody runs in: {told}"
    );
    remove(root.as_path());
}

/// What:
/// A journal that a kill left beside the add's own claim is resumed,
/// and the claim and its record go with it.
/// Why:
/// The copy releases its claim as soon as its journal names the stage,
/// so a kill between the two leaves a claim naming a stage the journal also names;
/// the journal's installation fills the worktree,
/// and nothing else ever removed that claim,
/// so the records of an add that finished stayed in the journal root for good.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claim = claimStageForAddAsOwing(...); stageIgnoredSnapshot(claim.container()); createJournal(claim.container()); recover(common); expect(read(topic, 'cache/data')).toEqual('payload'); expect(claimsExist(common)).toBe(false);
/// ```
#[test]
fn a_journal_resumed_settles_the_claim_that_names_its_stage() {
    let root: PathBuf = fixture("recovery-claim-with-journal");
    let (source, topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let owed = crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::OwedCopy {
        source: source.clone(),
        selection: crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::OwedSelection::MainCheckout,
    };
    let claim = crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim::claim_stage_for_add_as_owing(
        common.as_path(),
        topic.as_path(),
        &dead_copy_owner(),
        Some(&owed),
    )
    .expect("the add's claim");
    let snapshot: StagedSnapshot = stage_ignored_snapshot(
        &git_context(),
        source.as_path(),
        claim.container(),
        &[],
        &CopySelection::Ignored,
    )
    .expect("staged");
    let _journal = create_journal_for(
        common.as_path(),
        topic.as_path(),
        &snapshot,
        &dead_copy_owner(),
    )
    .expect("journal");
    // The process dies here: the claim is neither released nor dropped cleanly.
    std::mem::forget(claim);
    assert!(
        stage_claims_exist(common.as_path()).expect("claims"),
        "the claim a kill left stands"
    );
    let _report = recover_worktree_copy_transactions(common.as_path()).expect("recovered");
    assert_eq!(
        std::fs::read(topic.join("cache/data")).expect("the ignored file arrived"),
        b"payload"
    );
    assert!(
        !stage_claims_exist(common.as_path()).expect("claims"),
        "the claim and its record go with the journal"
    );
    remove(root.as_path());
}

/// What:
/// A command that settles a journal in the complete phase of a copy that ended does not count it among the copies it recovered.
/// Why:
/// The ceiling stop writes the record that names the worktree and then removes the journal and the stage,
/// and a kill inside that removal leaves the journal in the complete phase.
/// The worktree holds none of its ignored state,
/// so a command that counted that cleanup as a recovered copy would print the one line that says a copy was finished for a worktree nothing filled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantCompleteJournal(); rememberUnfilledWith({answer: 'never'}); expect(recoverWorktreeCopyTransactions(common).recovered).toBe(0);
/// ```
#[cfg(unix)]
#[test]
fn a_journal_of_a_copy_that_ended_is_settled_and_not_counted_as_recovered() {
    let root: PathBuf = fixture("recovery-complete-of-an-ended-copy");
    let (source, topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    // What: the journal the stop leaves when a kill cut its removal short, in the phase its own removal writes first.
    // Why: that phase is the whole state such a kill leaves, so the control needs no kill to reach it.
    let pending: PendingJournal = staged_journal(source.as_path(), topic.as_path());
    let completed: Journal = Journal {
        phase: Phase::Complete,
        ..pending.journal.clone()
    };
    write_journal(pending.path.as_path(), &completed).expect("the phase the stop writes first");
    // What: the record the stop writes before that removal begins.
    // Why: it is what tells this command the worktree is unfilled, and it is the only state that says so.
    let identity: crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId =
        crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(topic.as_path())
            .expect("identity");
    crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record::remember_unfilled_with(
        pending.path.as_path(),
        topic.as_path(),
        identity,
        source.as_path(),
        None,
        "monochromatic-git-policy-cli: the ignored-state copy did not finish within the 360-second ceiling.",
    )
    .expect("the record of the copy that ended");
    let report: RecoveryReport =
        recover_worktree_copy_transactions(common.as_path()).expect("the pass");
    assert_eq!(
        report.recovered, 0,
        "a worktree that holds none of its ignored state is not a recovered copy: {report:?}"
    );
    assert!(
        report
            .notices
            .iter()
            .any(|line| return line.contains("holds less than")),
        "and the line that names it says its files are missing: {report:?}"
    );
    assert!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .is_empty(),
        "the journal is settled all the same: {report:?}"
    );
    remove(root.as_path());
}

/// What:
/// A journal in the complete phase whose copy installed is still counted as recovered.
/// Why:
/// That journal is the cleanup of a copy that finished,
/// and a worktree that holds its ignored state must not be reported as unfilled;
/// the two states are told apart by whether a record names the worktree,
/// and this arm proves the control can tell them apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantCompleteJournal(); expect(recoverWorktreeCopyTransactions(common).recovered).toBe(1);
/// ```
#[cfg(unix)]
#[test]
fn a_journal_of_a_copy_that_installed_is_counted_as_recovered() {
    let root: PathBuf = fixture("recovery-complete-of-a-whole-copy");
    let (source, topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let pending: PendingJournal = staged_journal(source.as_path(), topic.as_path());
    let completed: Journal = Journal {
        phase: Phase::Complete,
        ..pending.journal.clone()
    };
    write_journal(pending.path.as_path(), &completed).expect("the phase the cleanup writes first");
    let report: RecoveryReport =
        recover_worktree_copy_transactions(common.as_path()).expect("the pass");
    assert_eq!(
        report.recovered, 1,
        "a cleanup no record calls unfilled is the copy that installed: {report:?}"
    );
    remove(root.as_path());
}

/// What:
/// A copy a kill cut off,
/// finished by another command,
/// says the same lines about the entries it left out that the command that staged it would have said.
/// Why:
/// The staging step is the only step that knows which entry it could not read,
/// which no worktree can hold,
/// which kept changing and which stands on another file system;
/// the command that finishes an interrupted copy never saw that step,
/// so before this round it installed the whole stage and said nothing about a file that never arrived.
/// The stage writes those five lists into its own container,
/// and the command that settles its journal reads them there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const staged = await stage(...); await recordStageLeftOut(staged.stageContainer, {...staged, unreadable: ['cache/locked']}); await createJournalFor(common, topic, staged); const told = recoverPendingCopies(common, onlyThisWorktree(topic)); expect(told).toContain('left out 1 unreadable ignored entry');
/// ```
#[cfg(unix)]
#[test]
fn a_resumed_copy_names_what_it_left_out() {
    let root: PathBuf = fixture("recovery-resumed-copy-left-out");
    let (source, topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let snapshot: StagedSnapshot = stage_ignored_snapshot(
        &git_context(),
        source.as_path(),
        new_stage_container(topic.as_path())
            .expect("container")
            .as_path(),
        &[],
        &CopySelection::Ignored,
    )
    .expect("staged");
    // What: the stage's own record of what its walk left out, written as the staging step writes it.
    // Why: the command that finishes this copy is another one, and this record is the only thing that can tell it.
    let left: StagedSnapshot = StagedSnapshot {
        unreadable: vec![b"cache/locked".to_vec()],
        ..snapshot.clone()
    };
    crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_left_out::record_stage_left_out(
        snapshot.stage_container.as_path(),
        &left,
    )
    .expect("the stage's left-out record");
    let _journal: PendingJournal = create_journal_for(
        common.as_path(),
        topic.as_path(),
        &snapshot,
        &dead_copy_owner(),
    )
    .expect("journal");
    let mut told: Vec<u8> = Vec::new();
    recover_pending_worktree_copies(
        common.as_path(),
        RecoveryDestinations::OnlyThisWorktree(topic.as_path()),
        &git_context(),
        &mut told,
    )
    .expect("the pass");
    let said: String = String::from_utf8_lossy(told.as_slice()).into_owned();
    assert_eq!(
        std::fs::read(topic.join("cache/data")).expect("the copy installed the stage"),
        b"payload",
        "the resumed copy installed what its stage held: {said}"
    );
    assert!(
        said.contains("left out 1 unreadable ignored entry"),
        "and it says which entry never arrived: {said}"
    );
    remove(root.as_path());
}

/// What:
/// A copy the ceiling stopped writes the record that names its worktree and then removes its journal and its stage,
/// and a kill between that write and the first removal leaves the journal whole in the staged phase,
/// with the stage beside it and the record the copy wrote.
/// The next command in the worktree installs that stage,
/// and the record the stopped copy left must go with the copy it describes.
/// Why:
/// The record promises that files are missing there,
/// so an installation that finishes the copy keeps nothing of that promise;
/// a record that outlives it is read by every later command,
/// which then says files are missing beside the very files it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stopped = await aCopyStoppedAtItsCeiling(source, topic); expect(unfilledRecordsExist(common)).toBe(true); const report = await recoverWorktreeCopyTransactions(common); expect(read(topic, 'cache/data')).toBe('payload'); expect(unfilledRecordsExist(common)).toBe(false); expect(report.notices.join('\n')).not.toContain('holds less than');
/// ```
#[cfg(unix)]
#[test]
fn a_record_a_stopped_copy_wrote_before_its_journal_went_is_settled_by_the_command_that_installs_it()
 {
    let root: PathBuf = fixture("recovery-record-beside-a-journal");
    let (source, topic) = linked_source(root.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    // What: the claim, the stage and the journal of one copy, made in the order the release makes them.
    // Why: the state a kill leaves between the record's write and the journal's removal is these three files, and the
    // release's own writers make each of them here rather than a stand-in.
    let claim: crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim_held_by_a_command::StageClaim =
        claim_stage_for(common.as_path(), topic.as_path(), &dead_copy_owner())
            .expect("the claim a copy stages under");
    let snapshot: StagedSnapshot = stage_ignored_snapshot(
        &git_context(),
        source.as_path(),
        claim.container(),
        &[],
        &CopySelection::Ignored,
    )
    .expect("staged");
    let journal: PendingJournal = create_journal_for(
        common.as_path(),
        topic.as_path(),
        &snapshot,
        &dead_copy_owner(),
    )
    .expect("journal");
    // What: the add's claim is released once the journal names its stage, which is the release's own order.
    // Why: the release releases it before it asks the ceiling, so the state a kill in that window leaves holds a
    // record and a journal and no claim at all; a control that left the claim standing would settle a different state.
    claim
        .release()
        .expect("the claim is released once a journal names the stage");
    // What: the record the stopping copy writes before it removes its journal and its stage, written by the release's
    // own function for that step.
    // Why: a kill after this write and before the first removal leaves the journal whole, so the next command installs
    // that stage and must end this record with the copy it describes; and a control that wrote the record itself could
    // not see which name the release gives it.
    crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_synchronize::remember_a_copy_that_stopped_at_its_ceiling(
        common.as_path(),
        &journal,
        topic.as_path(),
        source.as_path(),
        &crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_ceiling::CopyCeiling::lasting(std::time::Duration::ZERO),
    )
    .expect("the record a stopped copy writes");
    assert!(
        unfilled_records_exist(common.as_path()).expect("the journal root is readable"),
        "the stopped copy wrote a record before it removed anything, and this one is not there: {}",
        journal.path.display()
    );
    let report: RecoveryReport =
        recover_worktree_copy_transactions(common.as_path()).expect("the pass");
    assert_eq!(
        std::fs::read(topic.join("cache/data")).expect("the command installed the stage"),
        b"payload",
        "the journal this record stands beside is the copy that installs: {report:?}"
    );
    assert_eq!(
        report.recovered, 1,
        "the command installs exactly the copy the kill left: {report:?}"
    );
    assert!(
        !unfilled_records_exist(common.as_path()).expect("the journal root is readable"),
        "the record went with the copy it describes, so no later command says files are missing there: {report:?}"
    );
    let said: String = report.notices.join("\n");
    assert!(
        !said.contains("holds less than"),
        "no line names a worktree that holds its ignored entry: {said}"
    );
    remove(root.as_path());
}

/// What:
///  Another linked worktree of the fixture's source,
///  which is where the command of the controls below runs.
/// Why:
///   The line about a copy owed to another worktree is written by a command in a linked worktree,
///   and a command in the main checkout runs no recovery at all
///   (`worktree_copy_forward.rs:91`),
///   so a control that ran the pass from the main checkout would show a command no person runs there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const other = aSecondWorktree(root, source); // git worktree add -b other <root>/other
/// ```
fn a_second_worktree(
    root: &Path,
    source: &Path,
) -> PathBuf {
    let other: PathBuf = root.join("other");
    git(
        source,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "other",
            other.to_str().expect("utf8"),
        ],
    );
    return std::fs::canonicalize(other).expect("canonical other");
}

/// What:
///  The claim an interrupted `git worktree add` left owing a copy into `topic`,
///  with the stage the copy was filling.
/// Why:
///   A kill between the checkout and the copy's own records leaves both,
///   so a control starts from the state a kill produces instead of racing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [claim, staged] = aClaimOwingACopyWithItsStage(source, common, topic);
/// ```
#[cfg(unix)]
fn a_claim_owing_a_copy_with_its_stage(
    source: &Path,
    common: &Path,
    topic: &Path,
) -> (
    crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim_held_by_a_command::StageClaim,
    StagedSnapshot,
){
    let owed: crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::OwedCopy =
        crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::OwedCopy {
            source: source.to_path_buf(),
            selection: crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::OwedSelection::MainCheckout,
        };
    let claim: crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim_held_by_a_command::StageClaim =
        crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim::claim_stage_for_add_as_owing(
            common,
            topic,
            &dead_copy_owner(),
            Some(&owed),
        )
        .expect("the add's claim");
    let staged: StagedSnapshot = stage_ignored_snapshot(
        &git_context(),
        source,
        claim.container(),
        &[],
        &CopySelection::Ignored,
    )
    .expect("staged");
    return (claim, staged);
}

/// What:
///  A dead add's claim whose worktree `git worktree remove` took away prints no line about the copy it owed,
///  and the line about the stage it left is still printed.
/// Why:
///  Issue 6557 records a real run in which the line went on being printed for a worktree that no longer existed,
///  and every later command of every session read it:
///  a worktree no registration names has no command left to run in it,
///  so nothing can make the copy that line promises.
///  The stage folder is the thing that still stands,
///  and its own line is what tells the person to remove it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// claimStageForAddAsOwing(...); git(['worktree', 'remove', topic]); expect(told).not.toContain('is still owed'); expect(told).toContain('removed the stage');
/// ```
#[cfg(unix)]
#[test]
fn the_owed_line_stops_for_a_claim_whose_worktree_is_gone() {
    let root: PathBuf = fixture("recovery-owed-line-of-a-gone-worktree");
    let (source, topic) = linked_source(root.as_path());
    let other: PathBuf = a_second_worktree(root.as_path(), source.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let (claim, _staged) =
        a_claim_owing_a_copy_with_its_stage(source.as_path(), common.as_path(), topic.as_path());
    // The process dies here: the claim is neither released nor dropped cleanly.
    std::mem::forget(claim);
    git(
        source.as_path(),
        &["worktree", "remove", topic.to_str().expect("utf8")],
    );
    assert_eq!(
        destination_registration(common.as_path(), topic.as_path()),
        Registration::Unregistered,
        "a worktree `git worktree remove` took is no registration of this repository"
    );
    let mut said: Vec<u8> = Vec::new();
    recover_pending_worktree_copies(
        common.as_path(),
        RecoveryDestinations::OnlyThisWorktree(other.as_path()),
        &git_context(),
        &mut said,
    )
    .expect("the pass");
    let told: String = String::from_utf8_lossy(said.as_slice()).into_owned();
    assert!(
        !told.contains("is still owed"),
        "no line names a copy owed to a worktree that is gone: {told}"
    );
    assert!(
        told.contains("removed the stage"),
        "the line about the stage the interrupted add left is still printed: {told}"
    );
    remove(root.as_path());
}

/// What:
///  A dead add's claim whose worktree still stands says nothing in another worktree,
///  and the claim stays for the worktree's first command.
/// Why:
///  The worktree fills itself at its first command,
///  so a command elsewhere can do nothing and needs to do nothing;
///  the claim is what that command reads to make the copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// claimStageForAddAsOwing(...); expect(told(common, other)).toBe(''); expect(claimsExist(common)).toBe(true);
/// ```
#[cfg(unix)]
#[test]
fn a_claim_whose_worktree_stands_says_nothing_in_another_worktree() {
    let root: PathBuf = fixture("recovery-owed-line-of-a-standing-worktree");
    let (source, topic) = linked_source(root.as_path());
    let other: PathBuf = a_second_worktree(root.as_path(), source.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let (claim, _staged) =
        a_claim_owing_a_copy_with_its_stage(source.as_path(), common.as_path(), topic.as_path());
    // The process dies here: the claim is neither released nor dropped cleanly.
    std::mem::forget(claim);
    assert_eq!(
        destination_registration(common.as_path(), topic.as_path()),
        Registration::Registered,
        "Git registered the worktree the add made"
    );
    let mut said: Vec<u8> = Vec::new();
    recover_pending_worktree_copies(
        common.as_path(),
        RecoveryDestinations::OnlyThisWorktree(other.as_path()),
        &git_context(),
        &mut said,
    )
    .expect("the pass");
    let told: String = String::from_utf8_lossy(said.as_slice()).into_owned();
    let shown: String = quote(topic.to_string_lossy().as_ref());
    assert!(
        !told.contains("is still owed") && !told.contains(shown.as_str()),
        "a command in another worktree says nothing of the copy owed there: {told}"
    );
    assert!(
        stage_claims_exist(common.as_path()).expect("claims"),
        "the claim stays, because a command run there still makes the copy: {told}"
    );
    assert!(
        !topic.join("cache/data").exists(),
        "a command in another worktree writes nothing into it: {told}"
    );
    remove(root.as_path());
}

/// What:
///  One command in which the owed pass and the journal pass read one worktree's claim and journal says nothing about them.
/// Why:
///  A kill during the installation leaves the add's claim and the copy's journal for one destination;
///  both belong to the worktree that fills itself,
///  and neither asks a command in another worktree for anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// claimStageForAddAsOwing(...); createJournalFor(...); expect(told).toBe('');
/// ```
#[cfg(unix)]
#[test]
fn a_claim_and_a_journal_for_one_worktree_say_nothing_in_another_worktree() {
    let root: PathBuf = fixture("recovery-owed-line-of-a-claim-and-a-journal");
    let (source, topic) = linked_source(root.as_path());
    let other: PathBuf = a_second_worktree(root.as_path(), source.as_path());
    let common: PathBuf = std::fs::canonicalize(source.join(".git")).expect("common");
    let (claim, staged) =
        a_claim_owing_a_copy_with_its_stage(source.as_path(), common.as_path(), topic.as_path());
    let _journal = create_journal_for(
        common.as_path(),
        topic.as_path(),
        &staged,
        &dead_copy_owner(),
    )
    .expect("the copy's journal");
    // The process dies here: the claim is neither released nor dropped cleanly.
    std::mem::forget(claim);
    let mut said: Vec<u8> = Vec::new();
    recover_pending_worktree_copies(
        common.as_path(),
        RecoveryDestinations::OnlyThisWorktree(other.as_path()),
        &git_context(),
        &mut said,
    )
    .expect("the pass");
    let told: String = String::from_utf8_lossy(said.as_slice()).into_owned();
    assert_eq!(
        told, "",
        "a command in another worktree says nothing of the claim or the journal: {told}"
    );
    assert!(
        stage_claims_exist(common.as_path()).expect("claims"),
        "the claim stays for the worktree's first command: {told}"
    );
    assert_eq!(
        read_pending_journals(common.as_path())
            .expect("pending")
            .len(),
        1,
        "the journal stays for the worktree's first command: {told}"
    );
    remove(root.as_path());
}
