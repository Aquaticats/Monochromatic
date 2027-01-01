//! Controls for the record that names a worktree left without part of its source's ignored state:
//! what it names,
//! when it settles,
//! and that a copy still running is left alone.

use super::*;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_made_durable_with_a_sync::syncs_test_support::take_file_syncs;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    age,
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::the_copy_owner_of_a_process_that_was_killed::dead_copy_owner;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::current_copy_owner;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery::recover_pending_worktree_copies;
use crate::extra_working_folders_for_one_project::reading_an_unfinished_copy_of_ignored_files::worktree_copy_unfilled_record_reading::UnfilledFile;
use crate::extra_working_folders_for_one_project::reading_an_unfinished_copy_of_ignored_files::worktree_copy_unfilled_record_reading::unfilled_file_reading;
use crate::extra_working_folders_for_one_project::reading_an_unfinished_copy_of_ignored_files::worktree_copy_unfilled_record_reading::unfilled_records_exist;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_second_attempts::{
    SecondAttempt,
    records_of,
    second_attempt_of,
};
use crate::extra_working_folders_for_one_project::reading_an_unfinished_copy_of_ignored_files::worktree_copy_unfilled_record_words::UnfilledCopy;
use crate::extra_working_folders_for_one_project::reading_an_unfinished_copy_of_ignored_files::worktree_copy_unfilled_record_words::decode_unfilled;
use crate::extra_working_folders_for_one_project::reading_an_unfinished_copy_of_ignored_files::worktree_copy_unfilled_record_words::unfilled_path_of;
use crate::extra_working_folders_for_one_project::reading_an_unfinished_copy_of_ignored_files::worktree_copy_unfilled_record_words::{
    Ended,
    encode_unfilled,
};
use std::os::unix::fs::PermissionsExt;

/// The journal root of a fixture repository whose common directory is `common`,
/// made private as the records' reader requires.
fn record_root(common: &Path) -> PathBuf {
    let root: PathBuf = journal_root(common);
    std::fs::create_dir_all(root.as_path()).expect("record root");
    let parent: &Path = root.parent().expect("the record root's parent");
    std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700))
        .expect("private parent");
    std::fs::set_permissions(root.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("private root");
    return root;
}

/// The journal path of one copy in that root,
/// named as the copy names it,
/// with a dead owner unless the control says otherwise.
fn journal_of(
    common: &Path,
    token: &str,
) -> PathBuf {
    return record_root(common).join(format!("0123456789abcdef.{token}.json"));
}

/// A directory a record can name,
/// with the identity it has now.
fn worktree(root: &Path) -> (PathBuf, crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId){
    let destination: PathBuf = root.join("worktree");
    std::fs::create_dir_all(destination.as_path()).expect("destination");
    let identity: crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId =
        crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(
            destination.as_path(),
        )
        .expect("identity");
    return (destination, identity);
}

/// What:
/// The record of an unfilled worktree is published whole and flushes nothing.
/// Why:
/// What it guards is a notice a killed copy owes a later command,
/// whose absence costs the notice and never a byte of a person's,
/// and native Git flushes nothing for the worktree add it serves (`SPEC.md`,
/// "The records an add writes for itself").
/// The control that the recorders see a flush is a durable private file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rememberUnfilled(); expect(fileSyncs()).toEqual([]); expect(decode(record)).toBeTruthy();
/// ```
#[test]
fn the_record_of_an_unfilled_worktree_flushes_nothing() {
    let root: PathBuf = fixture("unfilled-record-flushes-nothing");
    let (destination, identity) = worktree(root.as_path());
    let journal: PathBuf = root.join("0123456789abcdef.json");
    take_file_syncs();
    remember_unfilled(
        journal.as_path(),
        destination.as_path(),
        identity,
        Path::new("/source/tree"),
        Some(dead_copy_owner().token().as_str()),
    )
    .expect("remembered");
    assert_eq!(
        take_file_syncs(),
        Vec::<PathBuf>::new(),
        "the record of an unfilled worktree flushes no file"
    );
    assert_eq!(
        decode_unfilled(
            std::fs::read_to_string(unfilled_path_of(journal.as_path()))
                .expect("record")
                .as_str()
        )
        .expect("decoded")
        .destination,
        destination,
        "the record is published whole"
    );
    let control: PathBuf = root.join("durable-control");
    crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file(control.as_path(), b"control")
        .expect("control");
    assert!(
        !take_file_syncs().is_empty(),
        "the recorder sees a durable private file"
    );
    remove(root.as_path());
}

/// The record one copy writes names its worktree,
/// its source,
/// what the copy ended with,
/// and its owner.
#[test]
fn a_record_names_the_worktree_the_source_and_the_owner() {
    let root: PathBuf = fixture("unfilled-record-encode");
    let (destination, identity) = worktree(root.as_path());
    let journal: PathBuf = root.join("0123456789abcdef.json");
    let owner: String = dead_copy_owner().token();
    remember_unfilled(
        journal.as_path(),
        destination.as_path(),
        identity,
        Path::new("/source/tree"),
        Some(owner.as_str()),
    )
    .expect("remembered");
    let copy: UnfilledCopy = decode_unfilled(
        std::fs::read_to_string(unfilled_path_of(journal.as_path()))
            .expect("record")
            .as_str(),
    )
    .expect("decoded");
    assert_eq!(copy.destination, destination);
    assert_eq!(copy.destination_identity, identity);
    assert_eq!(copy.source, PathBuf::from("/source/tree"));
    assert_eq!(copy.owner, Some(owner));
    assert!(!copy.reason.is_empty());
    remove(root.as_path());
}

/// The record takes the journal's identifier and no owner,
/// so a resumed copy that renames its journal keeps writing one record.
#[test]
fn the_record_keeps_the_journals_identifier_across_owners() {
    let first: PathBuf = unfilled_path_of(Path::new("/records/0123456789abcdef.100.1.2.json"));
    let again: PathBuf = unfilled_path_of(Path::new("/records/0123456789abcdef.200.1.2.json"));
    assert_eq!(first, again);
    assert_eq!(first, PathBuf::from("/records/0123456789abcdef.unfilled"));
}

/// A copy that finished removes the record it wrote before its first entry.
#[test]
fn a_finished_installation_forgets_the_record() {
    let root: PathBuf = fixture("unfilled-record-forget");
    let (destination, identity) = worktree(root.as_path());
    let journal: PathBuf = root.join("0123456789abcdef.json");
    remember_unfilled(
        journal.as_path(),
        destination.as_path(),
        identity,
        Path::new("/source/tree"),
        Some(dead_copy_owner().token().as_str()),
    )
    .expect("remembered");
    assert!(unfilled_path_of(journal.as_path()).exists());
    forget_unfilled(journal.as_path()).expect("forgotten");
    assert!(!unfilled_path_of(journal.as_path()).exists());
    remove(root.as_path());
}

/// A worktree that still stands and was not replaced is named again from every pass,
/// with the way that loses nothing and who tries the copy again.
#[test]
fn a_standing_worktree_is_named_on_every_pass() {
    let root: PathBuf = fixture("unfilled-record-standing");
    let common: PathBuf = root.join("common");
    let (destination, identity) = worktree(root.as_path());
    let journal: PathBuf = journal_of(common.as_path(), dead_copy_owner().token().as_str());
    remember_unfilled(
        journal.as_path(),
        destination.as_path(),
        identity,
        Path::new("/source/tree"),
        Some(dead_copy_owner().token().as_str()),
    )
    .expect("remembered");
    let first: Vec<String> = report_unfilled_records(
        common.as_path(),
        &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::RecoveryDestinations::EveryDestination,
    )
    .expect("reported");
    let again: Vec<String> = report_unfilled_records(
        common.as_path(),
        &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::RecoveryDestinations::EveryDestination,
    )
    .expect("reported again");
    assert_eq!(first.len(), 1, "{first:?}");
    assert_eq!(
        first, again,
        "the line comes again until the worktree is settled"
    );
    assert!(
        first[0].contains(quote(destination.to_string_lossy().as_ref()).as_str()),
        "{}",
        first[0]
    );
    assert!(first[0].contains("holds less than"), "{}", first[0]);
    assert!(
        first[0].contains("tries that copy again"),
        "a copy a kill cut off is not one a removal settles: {}",
        first[0]
    );
    assert!(
        !first[0].contains("git worktree remove --force"),
        "and the line names no removal while the next command may finish it: {}",
        first[0]
    );
    assert!(first[0].contains("/source/tree"), "{}", first[0]);
    assert!(
        unfilled_path_of(journal.as_path()).exists(),
        "the record stays while the worktree stands"
    );
    remove(root.as_path());
}

/// Git keeps a worktree's directory object when it moves it,
/// so the record of the copy that ended in that worktree still names the worktree after the move:
/// the pass names where it stands now,
/// with the command that settles it there,
/// and keeps the record while that worktree stands.
#[cfg(unix)]
#[test]
fn a_moved_worktree_is_named_where_it_stands_and_keeps_its_record() {
    let root: PathBuf = fixture("unfilled-record-moved");
    let main: PathBuf = repository(root.as_path(), "main");
    let common: PathBuf = std::fs::canonicalize(main.join(".git")).expect("common");
    let source: PathBuf = root.join("source");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "source",
            source.to_str().expect("utf8 source"),
        ],
    );
    let source_root: PathBuf = std::fs::canonicalize(source.as_path()).expect("canonical source");
    let identity: crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId =
        crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(
            source_root.as_path(),
        )
        .expect("identity");
    let journal: PathBuf = journal_of(common.as_path(), dead_copy_owner().token().as_str());
    remember_unfilled(
        journal.as_path(),
        source_root.as_path(),
        identity,
        Path::new("/source/tree"),
        Some(dead_copy_owner().token().as_str()),
    )
    .expect("remembered");
    let moved: PathBuf = root.join("moved");
    git(
        main.as_path(),
        &[
            "worktree",
            "move",
            source_root.to_str().expect("utf8 source"),
            moved.to_str().expect("utf8 moved"),
        ],
    );
    let moved_root: PathBuf = std::fs::canonicalize(moved).expect("canonical moved");
    let named: Vec<String> = report_unfilled_records(
        common.as_path(),
        &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::RecoveryDestinations::EveryDestination,
    )
    .expect("reported");
    assert_eq!(
        named.len(),
        1,
        "the worktree still stands, so its record names it: {named:?}"
    );
    assert!(
        named[0].contains(quote(moved_root.to_string_lossy().as_ref()).as_str()),
        "the line names where the worktree stands now: {}",
        named[0]
    );
    assert!(
        !named[0].contains(quote(source_root.to_string_lossy().as_ref()).as_str()),
        "the line names no path the worktree has left: {}",
        named[0]
    );
    assert!(
        unfilled_path_of(journal.as_path()).exists(),
        "a worktree that still stands keeps its record"
    );
    remove(root.as_path());
}

/// A registration whose `gitdir` is gone for a moment names no root,
/// so nothing proves where the worktree the record names stands:
/// the record is kept and named by a later pass,
/// never settled on a guess.
#[cfg(unix)]
#[test]
fn a_record_of_an_unreadable_registration_is_kept() {
    let root: PathBuf = fixture("unfilled-record-unreadable-registration");
    let main: PathBuf = repository(root.as_path(), "main");
    let common: PathBuf = std::fs::canonicalize(main.join(".git")).expect("common");
    let source: PathBuf = root.join("source");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "source",
            source.to_str().expect("utf8 source"),
        ],
    );
    let source_root: PathBuf = std::fs::canonicalize(source.as_path()).expect("canonical source");
    let identity: crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId =
        crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(
            source_root.as_path(),
        )
        .expect("identity");
    let journal: PathBuf = journal_of(common.as_path(), dead_copy_owner().token().as_str());
    remember_unfilled(
        journal.as_path(),
        source_root.as_path(),
        identity,
        Path::new("/source/tree"),
        Some(dead_copy_owner().token().as_str()),
    )
    .expect("remembered");
    let moved: PathBuf = root.join("moved");
    git(
        main.as_path(),
        &[
            "worktree",
            "move",
            source_root.to_str().expect("utf8 source"),
            moved.to_str().expect("utf8 moved"),
        ],
    );
    let moved_root: PathBuf = std::fs::canonicalize(moved).expect("canonical moved");
    let admin: PathBuf = match crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_registration_naming::registration_naming(
        common.as_path(),
        moved_root.as_path(),
    ) {
        crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_registration_naming::NamedRegistration::Named(admin) => admin,
        other => panic!("the registration is there: {other:?}"),
    };
    std::fs::remove_file(admin.join("gitdir").as_path())
        .expect("the registration's gitdir is gone while it is written again");
    let named: Vec<String> = report_unfilled_records(
        common.as_path(),
        &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::RecoveryDestinations::EveryDestination,
    )
    .expect("reported");
    assert_eq!(
        named,
        Vec::<String>::new(),
        "a registration that cannot be read names no line: {named:?}"
    );
    assert!(
        unfilled_path_of(journal.as_path()).exists(),
        "a record whose worktree stands somewhere unproven is kept"
    );
    remove(root.as_path());
}

/// A record whose worktree is gone settles without a word,
/// and so does one whose path now names a different object.
#[test]
fn a_gone_or_replaced_worktree_settles_its_record() {
    let root: PathBuf = fixture("unfilled-record-settles");
    let common: PathBuf = root.join("common");
    let (gone, gone_identity) = worktree(root.as_path());
    let journal: PathBuf = journal_of(common.as_path(), dead_copy_owner().token().as_str());
    remember_unfilled(
        journal.as_path(),
        gone.as_path(),
        gone_identity,
        Path::new("/source/tree"),
        Some(dead_copy_owner().token().as_str()),
    )
    .expect("remembered");
    std::fs::remove_dir_all(gone.as_path()).expect("removed");
    assert_eq!(
        report_unfilled_records(
            common.as_path(),
            &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::RecoveryDestinations::EveryDestination
        )
        .expect("reported"),
        Vec::<String>::new()
    );
    assert!(
        !unfilled_path_of(journal.as_path()).exists(),
        "a worktree that is gone settles its record"
    );
    let (replaced, before) = worktree(root.as_path());
    remember_unfilled(
        journal.as_path(),
        replaced.as_path(),
        before,
        Path::new("/source/tree"),
        Some(dead_copy_owner().token().as_str()),
    )
    .expect("remembered");
    std::fs::remove_dir_all(replaced.as_path()).expect("removed");
    std::fs::create_dir_all(replaced.as_path()).expect("made again");
    assert_eq!(
        report_unfilled_records(
            common.as_path(),
            &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::RecoveryDestinations::EveryDestination
        )
        .expect("reported"),
        Vec::<String>::new()
    );
    assert!(
        !unfilled_path_of(journal.as_path()).exists(),
        "a worktree made again settles the record of the one before it"
    );
    remove(root.as_path());
}

/// A record whose owner still runs belongs to a copy filling that worktree now,
/// and is left without a word.
#[test]
fn a_record_of_a_running_copy_is_left_alone() {
    let root: PathBuf = fixture("unfilled-record-running");
    let common: PathBuf = root.join("common");
    let (destination, identity) = worktree(root.as_path());
    let owner: String = current_copy_owner().expect("owner").token();
    let journal: PathBuf = journal_of(common.as_path(), owner.as_str());
    remember_unfilled(
        journal.as_path(),
        destination.as_path(),
        identity,
        Path::new("/source/tree"),
        Some(owner.as_str()),
    )
    .expect("remembered");
    assert_eq!(
        report_unfilled_records(
            common.as_path(),
            &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::RecoveryDestinations::EveryDestination
        )
        .expect("reported"),
        Vec::<String>::new(),
        "a copy that runs owns its record"
    );
    // The same record, once its owner is gone, names the worktree.
    remember_unfilled(
        journal.as_path(),
        destination.as_path(),
        identity,
        Path::new("/source/tree"),
        Some(dead_copy_owner().token().as_str()),
    )
    .expect("remembered");
    assert_eq!(
        report_unfilled_records(
            common.as_path(),
            &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::RecoveryDestinations::EveryDestination
        )
        .expect("reported")
        .len(),
        1
    );
    remove(root.as_path());
}

/// A record this release does not write is kept,
/// and named,
/// because nothing it says can be acted on.
#[test]
fn a_record_this_release_does_not_write_is_named_and_left_to_the_command_that_settles_it() {
    let root: PathBuf = fixture("unfilled-record-foreign");
    let common: PathBuf = root.join("common");
    let record: PathBuf = record_root(common.as_path()).join("0123456789abcdef.unfilled");
    std::fs::write(record.as_path(), b"destination=nothing-useful\n").expect("foreign record");
    std::fs::set_permissions(record.as_path(), std::fs::Permissions::from_mode(0o600))
        .expect("private record");
    // A record a rename published before its bytes is what a crash leaves: the sweep that reports worktrees names no
    // worktree from it, so the command that found it moves it aside, and no reader fails a command over it.
    let reading: Option<UnfilledFile> = unfilled_file_reading(record.as_path()).expect("reading");
    let Some(UnfilledFile::Unreadable {
        reason,
    }) = reading
    else {
        panic!("a record this release does not write is one it cannot read");
    };
    assert_eq!(
        reason, "its worktree is not a path",
        "the reading names why the record is not one this release writes"
    );
    assert_eq!(
        report_unfilled_records(
            common.as_path(),
            &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::RecoveryDestinations::EveryDestination
        )
        .expect("reported"),
        Vec::<String>::new(),
        "no worktree is named from it"
    );
    assert!(
        record.exists(),
        "a record this release cannot read is still there for the command that settles it"
    );
    remove(root.as_path());
}

/// The pending check sees the record,
/// so a command in the repository runs the pass that names the worktree.
#[test]
fn a_record_makes_the_pending_check_run() {
    let root: PathBuf = fixture("unfilled-record-pending");
    let common: PathBuf = root.join("common");
    let record: PathBuf = record_root(common.as_path()).join("0123456789abcdef.unfilled");
    assert!(!unfilled_records_exist(common.as_path()).expect("answer"));
    std::fs::write(record.as_path(), b"record\n").expect("record");
    assert!(unfilled_records_exist(common.as_path()).expect("answer"));
    remove(root.as_path());
}

/// The pending check names no worktree when the command runs in no worktree,
/// and the record stays for the command run in the worktree it names.
#[test]
fn a_pass_that_runs_in_no_worktree_names_no_worktree() {
    let root: PathBuf = fixture("unfilled-record-forwarded");
    let common: PathBuf = root.join("common");
    let (destination, identity) = worktree(root.as_path());
    let journal: PathBuf = journal_of(common.as_path(), dead_copy_owner().token().as_str());
    remember_unfilled(
        journal.as_path(),
        destination.as_path(),
        identity,
        Path::new("/source/tree"),
        Some(dead_copy_owner().token().as_str()),
    )
    .expect("remembered");
    let mut told: Vec<u8> = Vec::new();
    recover_pending_worktree_copies(
        common.as_path(),
        crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::RecoveryDestinations::NoWorktree,
        &crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context(),
        &mut told,
    )
    .expect("the pass");
    let text: String = String::from_utf8(told).expect("text");
    assert!(
        !text.contains("holds less than"),
        "a command that runs in no worktree names no other worktree's record: {text}"
    );
    assert!(
        !text.contains(quote(destination.to_string_lossy().as_ref()).as_str()),
        "and it does not name that worktree's path: {text}"
    );
    assert!(
        unfilled_path_of(journal.as_path()).exists(),
        "the record stays for the command run in that worktree"
    );
    remove(root.as_path());
}

/// What:
/// The three answers a record can give about a second attempt,
/// and the words each of them makes.
/// Why:
/// What a person is told and what a command does both turn on this one field:
/// a record the ceiling stopped names another way and no later attempt,
/// one this release wrote for any other cause promises the next command tries it;
/// a record an earlier release wrote promised a finish nothing here makes,
/// and this control holds the reading that keeps that promise out of the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(decode('ended=1\nreason=..').ended).toBe('nothing-tries-it-again'); expect(decode('ended=0\nreason=..').ended).toBe('the-next-command-tries-it'); expect(decode('reason=..').ended).toBe('an-earlier-release-wrote-it');
/// ```
#[test]
fn the_records_ended_line_answers_three_ways() {
    let base: &str =
        "destination=2f776f726b74726565\ndestinationIdentity=59:1:2:3\nsource=2f736f75726365\n";
    let reason_line: &str = "reason=726561736f6e\n";
    // What: the three texts a writer can publish, each with the answer it means.
    // Why: `1` and `0` are this release's two, and a record without the line is an earlier release's.
    let cases: [(&str, Ended); 3] = [
        ("ended=1\n", Ended::NothingTriesItAgain),
        ("ended=0\n", Ended::TheNextCommandTriesIt),
        ("", Ended::AnEarlierReleaseWroteIt),
    ];
    for (line, expected) in cases {
        let text: String = format!("{base}{line}{reason_line}");
        let copy: UnfilledCopy = decode_unfilled(text.as_str()).expect("decoded");
        assert_eq!(copy.ended, expected, "the record says {line:?}: {text}");
    }
    // A value that is neither is damage, and a reader that guessed one would act on a record no writer wrote.
    let wrong: String = format!("{base}ended=2\n{reason_line}");
    assert!(
        decode_unfilled(wrong.as_str()).is_err(),
        "a value that is neither 0 nor 1 is refused"
    );
}

/// What:
/// The answer a record holds survives a write and a read back,
/// and the line that holds it comes before the reason.
/// Why:
/// A write a crash cut short loses its tail,
/// so a line after the reason would be the first one lost,
/// and a record that lost it would read as an earlier release's and never be tried again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = encodeUnfilled(copy); expect(text.indexOf('ended=')).toBeLessThan(text.indexOf('reason=')); expect(decodeUnfilled(text)).toEqual(copy);
/// ```
#[test]
fn the_ended_line_is_published_before_the_reason_a_torn_tail_would_lose() {
    let copy: UnfilledCopy = UnfilledCopy {
        destination: PathBuf::from("/worktree"),
        destination_identity: crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId {
            device: 59,
            inode: 1,
            birth: Some((2, 3)),
        },
        source: PathBuf::from("/source"),
        reason: String::from("the copy stopped"),
        owner: None,
        ended: Ended::TheNextCommandTriesIt,
    };
    let text: String = encode_unfilled(&copy);
    let ended_at: usize = text.find("ended=").expect("an ended line");
    let reason_at: usize = text.find("reason=").expect("a reason line");
    assert!(
        ended_at < reason_at,
        "the answer comes before the reason it may be cut with: {text}"
    );
    assert_eq!(decode_unfilled(text.as_str()).expect("decoded"), copy);
}

/// What:
/// One worktree a copy ended in is named by one line,
/// whatever count of records that copy left for it,
/// and a record that says the next command tries it again holds no copy back.
/// Why:
/// The installation writes a record named after its journal and the pass that ends a copy another command left writes one named after its claim;
/// the person owes one line about the worktree,
/// not one per file,
/// and only the answer that refuses every second attempt may stop the pass that finishes an owed copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rememberUnfilledWith({journal: claimNamed, answer: 'never'}); rememberUnfilledWith({journal: journalNamed, answer: 'never'}); expect(reportUnfilledRecords(common).filter(line => line.includes('holds less than')).length).toBe(1);
/// ```
#[test]
fn one_worktree_is_named_by_one_line_whatever_count_of_records_names_it() {
    let root: PathBuf = fixture("unfilled-record-one-line");
    let common: PathBuf = root.join("common");
    let (destination, identity) = worktree(root.as_path());
    let root_of_records: PathBuf = record_root(common.as_path());
    let claim_named: PathBuf = root_of_records.join("1111111111111111.json");
    let journal_named: PathBuf = root_of_records.join("2222222222222222.json");
    for journal in [claim_named.as_path(), journal_named.as_path()] {
        remember_unfilled_with_answer(
            journal,
            destination.as_path(),
            identity,
            Path::new("/source/tree"),
            None,
            "the ignored-state copy ended",
            AnotherAttempt::Never,
        )
        .expect("remembered");
    }
    assert_eq!(
        records_of(common.as_path(), destination.as_path())
            .expect("records")
            .len(),
        2,
        "the fixture left two records for the one worktree"
    );
    let notices: Vec<String> = report_unfilled_records(
        common.as_path(),
        &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::RecoveryDestinations::EveryDestination,
    )
    .expect("reported");
    let naming: Vec<&String> = notices
        .iter()
        .filter(|line| {
            return line.contains("holds less than");
        })
        .collect();
    assert_eq!(naming.len(), 1, "one line names the worktree: {notices:?}");
    // The pass that finishes an owed copy asks whether it may stage again, and this answer refuses.
    assert_eq!(
        second_attempt_of(common.as_path(), destination.as_path())
            .expect("answer")
            .map(|(answer, _)| return answer),
        Some(SecondAttempt::Never),
        "a record that says nothing tries the copy again is what holds a staging back"
    );
    // What: both records, rewritten with the answer a cause that may have gone gives.
    // Why: a record that answered differently would decide the line by its own answer, which is the control of
    // `the_line_says_whether_a_second_attempt_comes_whatever_order_the_record_names_sort_in`; this control is about one
    // line for one worktree and the sentence a copy the next command tries again writes.
    for journal in [claim_named.as_path(), journal_named.as_path()] {
        remember_unfilled_with_answer(
            journal,
            destination.as_path(),
            identity,
            Path::new("/source/tree"),
            None,
            "the ignored-state copy could not read one entry",
            AnotherAttempt::ByTheNextCommand,
        )
        .expect("remembered");
    }
    let line: String = report_unfilled_records(
        common.as_path(),
        &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::RecoveryDestinations::EveryDestination,
    )
    .expect("reported")
    .into_iter()
    .find(|notice| {
        return notice.contains("holds less than");
    })
    .expect("a line");
    assert!(
        !line.contains("git worktree remove --force"),
        "a copy the next command tries again names no removal: {line}"
    );
    assert!(
        line.contains("tries that copy again"),
        "and it says who tries it: {line}"
    );
    remove(root.as_path());
}

/// What:
/// A record an earlier release wrote says what it always promised and what this release does not.
/// Why:
/// The seven records standing in this account's real repository are alpha.57's,
/// and every command that names them repeated a promise nothing of this release keeps;
/// the line must not offer the next command's attempt where none comes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(line).toContain('written by an earlier release'); expect(line).toContain('minus `-b`');
/// ```
#[test]
fn an_earlier_releases_record_says_no_command_finishes_the_copy_it_names() {
    let root: PathBuf = fixture("unfilled-record-earlier-release");
    let common: PathBuf = root.join("common");
    let (destination, identity) = worktree(root.as_path());
    let journal: PathBuf = record_root(common.as_path()).join("3333333333333333.json");
    // What: the record an earlier release wrote, built by its own encode then cut back to its shape.
    // Why: the shape is the one that matters here, and a hand-written text would prove nothing about the reader.
    remember_unfilled_with_answer(
        journal.as_path(),
        destination.as_path(),
        identity,
        Path::new("/source/tree"),
        None,
        "the source's ignored state was already gone",
        AnotherAttempt::ByTheNextCommand,
    )
    .expect("remembered");
    let record: PathBuf = unfilled_path_of(journal.as_path());
    let text: String = std::fs::read_to_string(record.as_path()).expect("record");
    let without: String = text
        .lines()
        .filter(|line| {
            return !line.starts_with("ended=");
        })
        .map(|line| {
            return format!("{line}\n");
        })
        .collect();
    std::fs::write(record.as_path(), without.as_bytes()).expect("an earlier release's record");
    std::fs::set_permissions(record.as_path(), std::fs::Permissions::from_mode(0o600))
        .expect("private record");
    let line: String = report_unfilled_records(
        common.as_path(),
        &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::RecoveryDestinations::EveryDestination,
    )
    .expect("reported")
    .into_iter()
    .find(|notice| {
        return notice.contains("holds less than");
    })
    .expect("a line");
    assert!(
        line.contains("written by an earlier release"),
        "the line says why nothing here finishes it: {line}"
    );
    assert!(
        !line.contains("tries that copy again"),
        "and it promises no attempt this release makes: {line}"
    );
    assert!(
        line.contains("minus `-b`"),
        "and its add line is one that runs after a removal: {line}"
    );
    assert_eq!(
        second_attempt_of(common.as_path(), destination.as_path())
            .expect("answer")
            .map(|(answer, _)| return answer),
        Some(SecondAttempt::NothingOfThisReleaseFinishesIt),
        "and no command stages the source under it"
    );
    remove(root.as_path());
}

/// What:
/// Two records of one worktree that answer differently,
/// with the one whose answer the records give together later in record-name order,
/// and the record the answer comes back with is the one that gives it.
/// Why:
/// A record's name begins with a random identifier,
/// so record-name order says nothing about which record was written first,
/// and the record a line is made from must be the one whose own answer is the answer every record together gives:
/// a copy the ceiling stopped or an installation failed is one no command stages again,
/// and a line made from the staging failure beside it would promise an attempt nothing makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rememberUnfilledWith({ journal: '1111.json', answer: 'the-next-command-tries-it', reason: staging });
/// await rememberUnfilledWith({ journal: '9999.json', answer: 'nothing-tries-it-again', reason: stopped });
/// expect((await secondAttemptOf(common, destination))[1].ended).toBe('nothing-tries-it-again');
/// ```
#[test]
fn the_record_a_line_is_made_from_gives_the_answer_the_records_give_together() {
    let root: PathBuf = fixture("unfilled-record-answer-carried");
    let common: PathBuf = root.join("common");
    let (destination, identity) = worktree(root.as_path());
    let records: PathBuf = record_root(common.as_path());
    // The staging failure first, so the record that refuses every second attempt sorts after it.
    let staging: PathBuf = records.join("1111111111111111.json");
    let stopped: PathBuf = records.join("9999999999999999.json");
    remember_unfilled_with_answer(
        staging.as_path(),
        destination.as_path(),
        identity,
        Path::new("/source/tree"),
        None,
        "the ignored-state copy could not read one entry",
        AnotherAttempt::ByTheNextCommand,
    )
    .expect("remembered");
    remember_unfilled_with_answer(
        stopped.as_path(),
        destination.as_path(),
        identity,
        Path::new("/source/tree"),
        None,
        "the ignored-state copy did not finish within its ceiling of 6 minutes",
        AnotherAttempt::Never,
    )
    .expect("remembered");
    let (answer, record) = second_attempt_of(common.as_path(), destination.as_path())
        .expect("answer")
        .expect("two records name the worktree");
    assert_eq!(
        answer,
        SecondAttempt::Never,
        "a record that refuses every second attempt is the answer every record gives together"
    );
    assert_eq!(
        record.ended,
        Ended::NothingTriesItAgain,
        "and the record a line is made from is the one that gives it: {}",
        record.reason
    );
    assert_eq!(
        record.reason, "the ignored-state copy did not finish within its ceiling of 6 minutes",
        "so the reason a person reads is the one the answer rests on"
    );
    remove(root.as_path());
}

/// What:
/// The line a person reads about a worktree two records name says what the command will do,
/// whichever order the two records' names sort in.
/// Why:
/// The line carries the sentence the record's own answer makes true,
/// so a line made from the staging failure beside a copy nothing tries again would say the next command tries it,
/// and the person would wait for a copy no command makes;
/// the line must be made from the record whose answer the pass acts on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = (await reportUnfilledRecords(common))[0]; expect(line).toContain('No later command of this program tries that copy again'); expect(line).toContain('git worktree remove --force');
/// ```
#[test]
fn the_line_says_whether_a_second_attempt_comes_whatever_order_the_record_names_sort_in() {
    let root: PathBuf = fixture("unfilled-record-line-carried");
    let common: PathBuf = root.join("common");
    let (destination, identity) = worktree(root.as_path());
    let records: PathBuf = record_root(common.as_path());
    let staging: PathBuf = records.join("1111111111111111.json");
    let stopped: PathBuf = records.join("9999999999999999.json");
    remember_unfilled_with_answer(
        staging.as_path(),
        destination.as_path(),
        identity,
        Path::new("/source/tree"),
        None,
        "the ignored-state copy could not read one entry",
        AnotherAttempt::ByTheNextCommand,
    )
    .expect("remembered");
    remember_unfilled_with_answer(
        stopped.as_path(),
        destination.as_path(),
        identity,
        Path::new("/source/tree"),
        None,
        "the ignored-state copy did not finish within its ceiling of 6 minutes",
        AnotherAttempt::Never,
    )
    .expect("remembered");
    let notices: Vec<String> = report_unfilled_records(
        common.as_path(),
        &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::RecoveryDestinations::EveryDestination,
    )
    .expect("reported");
    let naming: Vec<&String> = notices
        .iter()
        .filter(|line| {
            return line.contains("holds less than");
        })
        .collect();
    assert_eq!(naming.len(), 1, "one line names the worktree: {notices:?}");
    let line: &String = naming[0];
    assert!(
        !line.contains("The next command run in"),
        "the line promises no attempt the pass refuses: {line}"
    );
    assert!(
        line.contains("No later command of this program tries that copy again"),
        "it says nothing tries the copy again, which is what the pass answers: {line}"
    );
    assert!(
        line.contains("git worktree remove --force"),
        "and it names the removal that is the way left: {line}"
    );
    assert!(
        line.contains("did not finish within its ceiling"),
        "and the reason it gives is the one the answer rests on: {line}"
    );
    remove(root.as_path());
}

/// What:
/// An earlier release's record beside one this release wrote for a cause that may have gone
/// leaves the line saying the next command tries the copy again.
/// Why:
/// An earlier release's record is the weakest answer and gives way to this release's own,
/// so the line made from it would say nothing of this release finishes a copy the pass does stage again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeEarlierReleaseRecord('1111.json'); await rememberUnfilledWith({ journal: '9999.json', answer: 'the-next-command-tries-it' }); expect(line).toContain('tries that copy again');
/// ```
#[test]
fn an_earlier_releases_record_does_not_hide_the_attempt_this_release_makes() {
    let root: PathBuf = fixture("unfilled-record-earlier-beside");
    let common: PathBuf = root.join("common");
    let (destination, identity) = worktree(root.as_path());
    let records: PathBuf = record_root(common.as_path());
    let earlier: PathBuf = records.join("1111111111111111.json");
    let retried: PathBuf = records.join("9999999999999999.json");
    remember_unfilled_with_answer(
        earlier.as_path(),
        destination.as_path(),
        identity,
        Path::new("/source/tree"),
        None,
        "the source's ignored state was already gone",
        AnotherAttempt::ByTheNextCommand,
    )
    .expect("remembered");
    // What: the shape an earlier release wrote, made from this release's own encoder and cut back.
    // Why: a hand-written text would prove nothing about the reader.
    let written: PathBuf = unfilled_path_of(earlier.as_path());
    let text: String = std::fs::read_to_string(written.as_path()).expect("record");
    let without: String = text
        .lines()
        .filter(|line| {
            return !line.starts_with("ended=");
        })
        .map(|line| {
            return format!("{line}\n");
        })
        .collect();
    std::fs::write(written.as_path(), without.as_bytes()).expect("an earlier release's record");
    std::fs::set_permissions(written.as_path(), std::fs::Permissions::from_mode(0o600))
        .expect("private record");
    remember_unfilled_with_answer(
        retried.as_path(),
        destination.as_path(),
        identity,
        Path::new("/source/tree"),
        None,
        "the ignored-state copy could not read one entry",
        AnotherAttempt::ByTheNextCommand,
    )
    .expect("remembered");
    let line: String = report_unfilled_records(
        common.as_path(),
        &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::RecoveryDestinations::EveryDestination,
    )
    .expect("reported")
    .into_iter()
    .find(|notice| {
        return notice.contains("holds less than");
    })
    .expect("a line");
    assert!(
        line.contains("tries that copy again"),
        "the line says who tries the copy, which is what the pass does: {line}"
    );
    assert!(
        !line.contains("written by an earlier release"),
        "and it speaks of no copy nothing here finishes: {line}"
    );
    assert!(
        !line.contains("git worktree remove --force"),
        "and it names no removal where a copy is staged again: {line}"
    );
    remove(root.as_path());
}

/// What:
/// The reason a line shows is the reason of the record that was written first,
/// whose name sorts after the record written later.
/// Why:
/// A record's name begins with a random identifier,
/// so record-name order says nothing about which record a command wrote first;
/// the record's own file states when it was written,
/// and the line about the worktree must show the reason of the record a command saw first,
/// which is what the doc of `second_attempt_of` has always said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rememberUnfilledWith({ journal: '9999.json', reason: first }); await rememberUnfilledWith({ journal: '1111.json', reason: later });
/// expect(line).toContain(first); expect(secondAttemptOf(common, destination)[1].reason).toBe(first);
/// ```
#[test]
fn the_reason_a_line_shows_is_the_one_the_record_written_first_holds() {
    let root: PathBuf = fixture("unfilled-record-first-written");
    let common: PathBuf = root.join("common");
    let (destination, identity) = worktree(root.as_path());
    let records: PathBuf = record_root(common.as_path());
    // What: the two records, the earlier one named so that record-name order lists it last.
    // Why: a name beginning with a random identifier is what the defect turned on, so the fixture builds the order that
    // shows it.
    let first: PathBuf = records.join("9999999999999999.json");
    let later: PathBuf = records.join("1111111111111111.json");
    remember_unfilled_with_answer(
        first.as_path(),
        destination.as_path(),
        identity,
        Path::new("/source/tree"),
        None,
        "the ignored-state copy could not read one entry",
        AnotherAttempt::ByTheNextCommand,
    )
    .expect("remembered");
    // What: the first record's own file stated two minutes before the second record's write.
    // Why: this host's filesystems record file times in steps of one millisecond (`worktree_copy_compare_tests.rs`),
    // so the order the two records were written in is stated rather than waited for.
    age(unfilled_path_of(first.as_path()).as_path());
    remember_unfilled_with_answer(
        later.as_path(),
        destination.as_path(),
        identity,
        Path::new("/source/tree"),
        None,
        "an entry the worktree holds differs from the copy",
        AnotherAttempt::ByTheNextCommand,
    )
    .expect("remembered");
    let (_, record) = second_attempt_of(common.as_path(), destination.as_path())
        .expect("answer")
        .expect("two records name the worktree");
    assert_eq!(
        record.reason, "the ignored-state copy could not read one entry",
        "the record written first is the one a line is made from"
    );
    let line: String = report_unfilled_records(
        common.as_path(),
        &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::RecoveryDestinations::EveryDestination,
    )
    .expect("reported")
    .into_iter()
    .find(|notice| {
        return notice.contains("holds less than");
    })
    .expect("a line");
    assert!(
        line.contains("could not read one entry"),
        "the line shows the reason of the record written first: {line}"
    );
    assert!(
        !line.contains("differs from the copy"),
        "and not the reason of the record written later: {line}"
    );
    remove(root.as_path());
}
