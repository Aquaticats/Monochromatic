//! Controls for the readiness of a copy's source:
//! a journal or an add's claim whose owner still runs holds the copy back,
//! a dead owner's item and an item of another destination do not,
//! and the line the person reads names both worktrees and the commands that copy later.

use super::*;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::the_copy_owner_of_a_process_that_was_killed::dead_copy_owner;
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::Binding;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::{
    create_journal_for,
    ensure_journal_root,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal_names_and_shapes::PendingJournal;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::{
    CopyOwner,
    current_copy_owner,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_selection::CopySelection;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage::{
    new_stage_container,
    stage_ignored_snapshot,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim::{
    claim_stage,
    claim_stage_for_add_as,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim_held_by_a_command::StageClaim;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_stage_prefix::STAGE_PREFIX;

use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_atomic_write::write_atomic_unsynced;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError;
use crate::extra_working_folders_for_one_project::reading_an_unfinished_copy_of_ignored_files::worktree_copy_unfilled_record_words::{
    Ended,
    UnfilledCopy,
    encode_unfilled,
    unfilled_path_of,
};

/// Write the record of one copy that did not finish,
/// as the next command would find it.
fn remember_unfilled(
    journal: &Path,
    destination: &Path,
    identity: ObjectId,
    source: &Path,
    owner: Option<&str>,
) -> Result<(), WorktreeCopyError> {
    let copy: UnfilledCopy = UnfilledCopy {
        destination: destination.to_path_buf(),
        destination_identity: identity,
        source: source.to_path_buf(),
        reason: String::from("the copy did not finish"),
        owner: owner.map(str::to_string),
        ended: Ended::TheNextCommandTriesIt,
    };
    let path: PathBuf = unfilled_path_of(journal);
    return write_atomic_unsynced(
        path.as_path(),
        encode_unfilled(&copy).as_bytes(),
        "unfilled-copy record",
    );
}
/// A repository with an ignored `cache` directory and one linked worktree `source`,
/// returned with the canonical source root,
/// the canonical main checkout and the canonical common directory.
fn repository_with_a_source(root: &Path) -> (PathBuf, PathBuf, PathBuf) {
    let main: PathBuf = repository(root, "main");
    std::fs::write(main.join(".gitignore"), b"cache/\n").expect("gitignore");
    std::fs::create_dir_all(main.join("cache")).expect("cache");
    std::fs::write(main.join("cache/data"), b"payload").expect("data");
    let source: PathBuf = root.join("source");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "source",
            source.to_str().expect("utf8"),
        ],
    );
    let common: PathBuf = std::fs::canonicalize(main.join(".git")).expect("common");
    return (
        std::fs::canonicalize(source).expect("canonical source"),
        std::fs::canonicalize(main).expect("canonical main"),
        common,
    );
}

/// A staged journal that names `destination` and `owner`,
/// as a copy that stopped after staging leaves it.
fn journal_of(
    common: &Path,
    main: &Path,
    destination: &Path,
    owner: &CopyOwner,
) -> PendingJournal {
    let snapshot = stage_ignored_snapshot(
        &git_context(),
        main,
        new_stage_container(destination)
            .expect("container")
            .as_path(),
        &[],
        &CopySelection::MainCheckout,
    )
    .expect("staged");
    return create_journal_for(common, destination, &snapshot, owner).expect("journal");
}

/// An add's claim on `destination`,
/// which reserves a stage name and records the destination beside it.
fn add_claim_of(
    common: &Path,
    destination: &Path,
    owner: &CopyOwner,
) -> StageClaim {
    return claim_stage_for_add_as(common, destination, owner).expect("claim");
}

/// The one claim file a repository holds.
fn only_claim(common: &Path) -> PathBuf {
    let root: PathBuf = journal_root(common);
    let names: Vec<String> = claim_names(root.as_path()).expect("claims");
    assert_eq!(names.len(), 1, "{names:?}");
    return root.join(names.first().expect("one claim").as_str());
}

/// A live journal of the source itself is a copy in progress:
/// the source is still being filled.
#[cfg(unix)]
#[test]
fn a_journals_live_owner_makes_the_source_busy() {
    let root: PathBuf = fixture("source-readiness-live-journal");
    let (source, main, common) = repository_with_a_source(root.as_path());
    let journal: PendingJournal = journal_of(
        common.as_path(),
        main.as_path(),
        source.as_path(),
        &current_copy_owner().expect("owner"),
    );
    assert_eq!(
        source_is_still_being_filled(common.as_path(), source.as_path()).expect("judged"),
        Some(UnfinishedCopy::Running)
    );
    assert!(
        journal.path.exists(),
        "the running copy's journal is left whole"
    );
    remove(root.as_path());
}

/// An add's claim on the source is the add that is filling it:
/// the source is still being filled.
#[cfg(unix)]
#[test]
fn an_adds_claim_of_a_live_owner_makes_the_source_busy() {
    let root: PathBuf = fixture("source-readiness-live-claim");
    let (source, _main, common) = repository_with_a_source(root.as_path());
    let claim: StageClaim = add_claim_of(
        common.as_path(),
        source.as_path(),
        &current_copy_owner().expect("owner"),
    );
    assert_eq!(
        source_is_still_being_filled(common.as_path(), source.as_path()).expect("judged"),
        Some(UnfinishedCopy::Running)
    );
    assert!(
        claim
            .container()
            .file_name()
            .expect("name")
            .to_string_lossy()
            .starts_with(STAGE_PREFIX)
    );
    remove(root.as_path());
}

/// A dead owner's journal shows its install did not finish,
/// so the source it names is still being filled,
/// and copying from it would carry a half-filled set.
#[cfg(unix)]
#[test]
fn a_journals_dead_owner_makes_the_source_busy() {
    let root: PathBuf = fixture("source-readiness-dead-journal");
    let (source, main, common) = repository_with_a_source(root.as_path());
    journal_of(
        common.as_path(),
        main.as_path(),
        source.as_path(),
        &dead_copy_owner(),
    );
    assert_eq!(
        source_is_still_being_filled(common.as_path(), source.as_path()).expect("judged"),
        Some(UnfinishedCopy::Interrupted)
    );
    remove(root.as_path());
}

/// A dead owner's claim shows the add that would have filled the source did not finish,
/// so the source is still being filled.
#[cfg(unix)]
#[test]
fn an_adds_claim_of_a_dead_owner_makes_the_source_busy() {
    let root: PathBuf = fixture("source-readiness-dead-claim");
    let (source, _main, common) = repository_with_a_source(root.as_path());
    add_claim_of(common.as_path(), source.as_path(), &dead_copy_owner());
    assert_eq!(
        source_is_still_being_filled(common.as_path(), source.as_path()).expect("judged"),
        Some(UnfinishedCopy::Interrupted)
    );
    remove(root.as_path());
}

/// A copy hands its stage over from its claim to its journal while a reader looks:
/// the reader still sees the source being filled,
/// because it reads the claims before the journals,
/// and the writer publishes the journal before it releases the claim.
#[cfg(unix)]
#[test]
fn a_copy_that_hands_over_between_the_two_scans_is_still_seen() {
    let root: PathBuf = fixture("source-readiness-handoff");
    let (source, main, common) = repository_with_a_source(root.as_path());
    let mut held: Option<StageClaim> = Some(add_claim_of(
        common.as_path(),
        source.as_path(),
        &current_copy_owner().expect("owner"),
    ));
    let mut handed_over: bool = false;
    let judged =
        source_is_still_being_filled_around(common.as_path(), source.as_path(), &mut || {
            // The writer's own order: the journal names the stage before the claim goes. The reader listed the claim names
            // before this runs, so the claim it is about to read is gone and only the journal can be seen.
            let _published: PendingJournal = journal_of(
                common.as_path(),
                main.as_path(),
                source.as_path(),
                &current_copy_owner().expect("owner"),
            );
            held.take()
                .expect("the claim is still this reader's")
                .release()
                .expect("released");
            handed_over = true;
        })
        .expect("judged");
    assert!(
        handed_over,
        "the handoff ran between the listing of the claims and the reading of them"
    );
    assert_eq!(
        judged,
        Some(UnfinishedCopy::Running),
        "the handoff leaves the source busy"
    );
    assert_eq!(
        claim_names(journal_root(common.as_path()).as_path()).expect("claims"),
        Vec::<String>::new(),
        "the claim is gone"
    );
    assert_eq!(
        read_pending_journals(common.as_path())
            .expect("journals")
            .len(),
        1,
        "the journal is the record that is left"
    );
    remove(root.as_path());
}

/// Only the source's own copy makes it busy:
/// a live copy into another worktree of the same repository says nothing about it.
#[cfg(unix)]
#[test]
fn a_copy_into_another_worktree_does_not_make_this_source_busy() {
    let root: PathBuf = fixture("source-readiness-other-destination");
    let (source, main, common) = repository_with_a_source(root.as_path());
    let other: PathBuf = root.join("other");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "other",
            other.to_str().expect("utf8"),
        ],
    );
    let other_canonical: PathBuf = std::fs::canonicalize(other).expect("canonical other");
    journal_of(
        common.as_path(),
        main.as_path(),
        other_canonical.as_path(),
        &current_copy_owner().expect("owner"),
    );
    add_claim_of(
        common.as_path(),
        other_canonical.as_path(),
        &current_copy_owner().expect("owner"),
    );
    assert_eq!(
        source_is_still_being_filled(common.as_path(), source.as_path()).expect("judged"),
        None
    );
    assert_eq!(
        source_is_still_being_filled(common.as_path(), other_canonical.as_path()).expect("judged"),
        Some(UnfinishedCopy::Running)
    );
    remove(root.as_path());
}

/// A copy's own claim records no destination,
/// so a copy that is staging into some worktree never holds another copy back.
#[cfg(unix)]
#[test]
fn a_copys_own_claim_never_makes_a_source_busy() {
    let root: PathBuf = fixture("source-readiness-copy-claim");
    let (source, _main, common) = repository_with_a_source(root.as_path());
    claim_stage(common.as_path(), source.as_path()).expect("claim");
    assert_eq!(
        source_is_still_being_filled(common.as_path(), source.as_path()).expect("judged"),
        None
    );
    remove(root.as_path());
}

/// The record an add writes once Git registered it names the same destination as the planned record does.
#[cfg(unix)]
#[test]
fn the_bound_record_names_the_destination_too() {
    let root: PathBuf = fixture("source-readiness-bound-record");
    let (source, _main, common) = repository_with_a_source(root.as_path());
    let claim: StageClaim = add_claim_of(common.as_path(), source.as_path(), &dead_copy_owner());
    claim
        .record_binding(&Binding {
            destination: source.clone(),
            destination_id: ObjectId {
                device: 1,
                inode: 2,
                birth: None,
            },
            admin: common.join("worktrees/source"),
            admin_id: ObjectId {
                device: 3,
                inode: 4,
                birth: None,
            },
            pointer: b"gitdir: elsewhere\n".to_vec(),
        })
        .expect("bound record");
    assert_eq!(
        claim_destination(only_claim(common.as_path()).as_path()),
        Some(source)
    );
    remove(root.as_path());
}

/// What:
///  One record of a copy that ended in `destination`,
///  under the journal name `identifier`,
///  names `owner` as the process that wrote it.
/// Why:
///  A control about several records of one worktree writes each of them the way a copy does,
///  so what it judges is the reader and not a record of its own shape.
fn ended_record_of(
    common: &Path,
    identifier: &str,
    destination: &Path,
    identity: ObjectId,
    owner: &CopyOwner,
) {
    let journal: PathBuf = ensure_journal_root(common)
        .expect("journal root")
        .join(format!("{identifier}.json"));
    let token: String = owner.token();
    remember_unfilled(
        journal.as_path(),
        destination,
        identity,
        Path::new("/elsewhere/main"),
        Some(token.as_str()),
    )
    .expect("remembered");
}

/// What:
///  The object identity of a worktree,
///  which is what a record of a copy that ended in it captured.
/// Why:
///  Two records of one worktree must name the same object,
///  or a reader treats them as two worktrees.
fn identity_of(worktree: &Path) -> ObjectId {
    return crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(worktree)
        .expect("the worktree's identity");
}

/// A copy that ended before it was whole leaves its record naming the worktree it did not fill,
/// and no journal and no claim stand beside it,
/// so the record is the only sign that this source holds less than its own source ignores.
/// A copy staged from it would carry that state on with a success line and no word,
/// so the record holds the copy back.
#[cfg(unix)]
#[test]
fn a_source_a_copy_ended_unfilled_is_not_staged_from() {
    let root: PathBuf = fixture("source-readiness-unfilled");
    let (source, _main, common) = repository_with_a_source(root.as_path());
    let journal: PathBuf = ensure_journal_root(common.as_path())
        .expect("journal root")
        .join("0123456789abcdef.json");
    let identity: ObjectId =
        crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(source.as_path())
            .expect("the source's identity");
    let owner: String = dead_copy_owner().token();
    remember_unfilled(
        journal.as_path(),
        source.as_path(),
        identity,
        Path::new("/elsewhere/main"),
        Some(owner.as_str()),
    )
    .expect("remembered");
    assert_eq!(
        source_is_still_being_filled(common.as_path(), source.as_path()).expect("judged"),
        Some(UnfinishedCopy::LeftUnfilled),
        "the record of the copy that ended is the only sign the source is not whole"
    );
    remove(root.as_path());
}

/// Git keeps a worktree's directory object when it moves it,
/// so the record of the copy that ended in that worktree still names it after the move:
/// the moved source holds less than its own source ignores,
/// and a copy staged from it would carry that state on as a success.
#[cfg(unix)]
#[test]
fn a_moved_source_a_copy_ended_in_is_not_staged_from() {
    let root: PathBuf = fixture("source-readiness-unfilled-moved");
    let (source, main, common) = repository_with_a_source(root.as_path());
    let journal: PathBuf = ensure_journal_root(common.as_path())
        .expect("journal root")
        .join("0123456789abcdef.json");
    let identity: ObjectId =
        crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(source.as_path())
            .expect("the source's identity");
    let owner: String = dead_copy_owner().token();
    remember_unfilled(
        journal.as_path(),
        source.as_path(),
        identity,
        Path::new("/elsewhere/main"),
        Some(owner.as_str()),
    )
    .expect("remembered");
    let moved: PathBuf = root.join("moved");
    git(
        main.as_path(),
        &[
            "worktree",
            "move",
            source.to_str().expect("utf8 source"),
            moved.to_str().expect("utf8 moved"),
        ],
    );
    let moved_root: PathBuf = std::fs::canonicalize(moved).expect("canonical moved");
    assert_eq!(
        source_is_still_being_filled(common.as_path(), moved_root.as_path()).expect("judged"),
        Some(UnfinishedCopy::LeftUnfilled),
        "the record still names the worktree Git moved"
    );
    remove(root.as_path());
}

/// What:
///  One record of a copy whose owner still runs is a copy filling this source now,
///  which is the answer a journal of a live owner gives.
/// Why:
///  A record is written before the copy's first entry,
///  so a record whose owner lives names a copy that has not finished and is still working.
#[cfg(unix)]
#[test]
fn a_record_of_a_live_owner_means_the_source_is_being_filled() {
    let root: PathBuf = fixture("source-readiness-unfilled-live");
    let (source, _main, common) = repository_with_a_source(root.as_path());
    ended_record_of(
        common.as_path(),
        "0123456789abcdef",
        source.as_path(),
        identity_of(source.as_path()),
        &current_copy_owner().expect("owner"),
    );
    assert_eq!(
        source_is_still_being_filled(common.as_path(), source.as_path()).expect("judged"),
        Some(UnfinishedCopy::Running),
        "the record's owner still runs, so its copy is filling this source"
    );
    remove(root.as_path());
}

/// What:
///  Two standing records of one worktree,
///  the dead owner's written under the name record-name order lists first:
///  the live owner's copy fills this source,
///  so the source is not the one left unfilled.
/// Why:
///  A record's name begins with a random identifier,
///  so the dead owner's record may be the one a directory lists first,
///  which is the state the answer must not be taken from.
#[cfg(unix)]
#[test]
fn a_dead_owners_record_named_first_does_not_answer_for_the_worktree() {
    let root: PathBuf = fixture("source-readiness-unfilled-dead-first");
    let (source, _main, common) = repository_with_a_source(root.as_path());
    // What: the dead owner's record under the name record-name order lists first,
    // and the live owner's under the last.
    // Why: the two names are what the fixture is about:
    // the name order that picks the dead owner's record is the one such a command answers from.
    ended_record_of(
        common.as_path(),
        "0000000000000000",
        source.as_path(),
        identity_of(source.as_path()),
        &dead_copy_owner(),
    );
    ended_record_of(
        common.as_path(),
        "ffffffffffffffff",
        source.as_path(),
        identity_of(source.as_path()),
        &current_copy_owner().expect("owner"),
    );
    assert_eq!(
        source_is_still_being_filled(common.as_path(), source.as_path()).expect("judged"),
        Some(UnfinishedCopy::Running),
        "one of the two records names a live owner, so a copy fills this source now"
    );
    remove(root.as_path());
}

/// What:
///  The same two records with the names the other way round:
///  the live owner's record listed first answers for the worktree too,
///  which is the order a command that takes one record already answered from.
/// Why:
///  The control shows the answer is the same in both name orders;
///  an answer that held in one order alone would still be the defect.
#[cfg(unix)]
#[test]
fn a_live_owners_record_named_first_still_answers_that_the_source_is_being_filled() {
    let root: PathBuf = fixture("source-readiness-unfilled-live-first");
    let (source, _main, common) = repository_with_a_source(root.as_path());
    ended_record_of(
        common.as_path(),
        "0000000000000000",
        source.as_path(),
        identity_of(source.as_path()),
        &current_copy_owner().expect("owner"),
    );
    ended_record_of(
        common.as_path(),
        "ffffffffffffffff",
        source.as_path(),
        identity_of(source.as_path()),
        &dead_copy_owner(),
    );
    assert_eq!(
        source_is_still_being_filled(common.as_path(), source.as_path()).expect("judged"),
        Some(UnfinishedCopy::Running),
        "the live owner's record is the one this order lists first, and it answers for the worktree"
    );
    remove(root.as_path());
}

/// What:
///  Every owner of the two records is dead,
///  so nothing fills this source any more and it was left unfilled,
///  which is the only state that answers so.
/// Why:
///  The mend reads every record's owner,
///  and this is the answer that needs all of them to be dead.
#[cfg(unix)]
#[test]
fn records_whose_owners_are_all_dead_leave_the_source_unfilled() {
    let root: PathBuf = fixture("source-readiness-unfilled-every-dead");
    let (source, _main, common) = repository_with_a_source(root.as_path());
    ended_record_of(
        common.as_path(),
        "1111111111111111",
        source.as_path(),
        identity_of(source.as_path()),
        &dead_copy_owner(),
    );
    ended_record_of(
        common.as_path(),
        "2222222222222222",
        source.as_path(),
        identity_of(source.as_path()),
        &dead_copy_owner(),
    );
    assert_eq!(
        source_is_still_being_filled(common.as_path(), source.as_path()).expect("judged"),
        Some(UnfinishedCopy::LeftUnfilled),
        "no owner of the two records runs, so nothing fills this source"
    );
    remove(root.as_path());
}

/// A record that names a worktree a copy ended in,
/// standing where that worktree is not,
/// says nothing about the worktree at that path now:
/// the worktree it described is gone or was replaced,
/// so it holds no copy back and its own command settles it.
#[cfg(unix)]
#[test]
fn a_record_of_a_replaced_worktree_does_not_make_the_source_busy() {
    let root: PathBuf = fixture("source-readiness-unfilled-replaced");
    let (source, _main, common) = repository_with_a_source(root.as_path());
    let journal: PathBuf = ensure_journal_root(common.as_path())
        .expect("journal root")
        .join("0123456789abcdef.json");
    let owner: String = dead_copy_owner().token();
    let replaced: ObjectId = ObjectId {
        device: 1,
        inode: 2,
        birth: None,
    };
    remember_unfilled(
        journal.as_path(),
        source.as_path(),
        replaced,
        Path::new("/elsewhere/main"),
        Some(owner.as_str()),
    )
    .expect("remembered");
    assert_eq!(
        source_is_still_being_filled(common.as_path(), source.as_path()).expect("judged"),
        None
    );
    remove(root.as_path());
}

/// The line names the worktree that was made,
/// the source that is still being filled,
/// and the commands that have the copy made later.
#[test]
fn the_notice_names_both_worktrees_and_how_to_copy_later() {
    // What: the operand part the notice prints inside the command it names, built the way that notice builds it.
    // Why:  the path is quoted for a shell and stands after the word that ends Git's options, so an expectation that
    //       spelled either half by hand went stale (`0acec2725e`, and this round's mark).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedTopic = operandAfterTheEndOfOptions(Buffer.from('/repo/topic'));
    // ```
    let quoted_topic: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(b"/repo/topic");
    assert_eq!(
        source_still_being_filled_notice(
            Path::new("/repo/topic"),
            Path::new("/repo/source"),
            UnfinishedCopy::Running
        ),
        format!(
            "monochromatic-git-policy-cli: \"/repo/topic\" was made, but it received no ignored-state copy, because \"/repo/source\" is itself being filled by another `git worktree add`, so its ignored files are only partly there. Once that add has finished, `git worktree remove {quoted_topic}` and run this `git worktree add` line again to have the ignored state copied; `git worktree remove` leaves a worktree that holds changes alone, so save them first.\n"
        )
    );
}

/// A source a copy ended in is not one the next command finishes:
/// the person removes that worktree and makes it again,
/// so the line names that route and not a command that will never come.
#[test]
fn the_notice_of_a_source_a_copy_ended_in_names_the_route_that_settles_it() {
    // What: the path this notice prints inside its command, built as that notice builds it.
    // Why:  the same quoting decides both notices' commands, and a path spelled quoted by hand here went stale with
    //       them (`0acec2725e`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedTopic = shellQuote(Buffer.from('/repo/topic'));
    // ```
    let quoted_topic: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(b"/repo/topic");
    assert_eq!(
        source_still_being_filled_notice(
            Path::new("/repo/topic"),
            Path::new("/repo/source"),
            UnfinishedCopy::LeftUnfilled
        ),
        format!(
            "monochromatic-git-policy-cli: \"/repo/topic\" was made, but it received no ignored-state copy, because the ignored-state copy of \"/repo/source\" ended before it was whole, and \"/repo/source\" holds less than its own source ignores until the record of that copy is settled. Once that worktree is whole, `git worktree remove {quoted_topic}` and run this `git worktree add` line again to have the ignored state copied; `git worktree remove` leaves a worktree that holds changes alone, so save them first.\n"
        )
    );
}

/// The command the line names is one a shell reads as one path,
/// so a destination a shell would split into two words is quoted
/// and the person pastes the worktree they were told about.
#[test]
fn the_removal_the_notice_names_quotes_a_destination_a_shell_would_split() {
    let said: String = source_still_being_filled_notice(
        Path::new("/repo/topic of mine"),
        Path::new("/repo/source"),
        UnfinishedCopy::Running,
    );
    assert!(
        said.contains("`git worktree remove -- '/repo/topic of mine'`"),
        "the command carries the whole path as one word: {said}"
    );
}
