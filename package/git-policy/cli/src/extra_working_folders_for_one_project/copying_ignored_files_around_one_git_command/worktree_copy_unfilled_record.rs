//! What:
//! The durable record that one worktree was left without part of its source's ignored state:
//! written before the first entry of an installation,
//! removed when that installation completes,
//! and reported by every command run in that worktree until it is gone or replaced.
//! Why:
//! A copy that truly cannot finish leaves a worktree that looks ordinary and holds less than its source ignores,
//! and a line printed once by the command that saw it is soon out of sight;
//! the record names the worktree and the two commands that settle it on every later command,
//! so nothing about the worktree is forgotten while it stands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await rememberUnfilled({ journal, source, reason }); await forgetUnfilled(journal.path); const notices = await reportUnfilledRecords(commonDir);
//! ```

use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_atomic_write::write_atomic_unsynced;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::journal_root;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal_removal::remove_file_if_present;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::token_owner_is_dead;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_notices::unfilled_notice;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_reading::read_unfilled;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_reading::unfilled_names;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_second_attempts::ended_copy_of;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_second_attempts::{
    AnotherAttempt,
    answer_and_the_record_a_line_is_made_from,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_where_it_stands::Standing;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_where_it_stands::standing_at;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_words::Ended;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_words::UnfilledCopy;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_words::encode_unfilled;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_unfilled_record_words::unfilled_path_of;
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// Name the worktree a copy is about to fill,
/// before its first entry is created.
/// Why:
/// A kill at any instruction after this leaves the record,
/// so a worktree that never received its source's ignored state is named by every later command run in it;
/// the installation removes the record when it completes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rememberUnfilled({ journal, source, reason: 'in progress' });
/// ```
pub fn remember_unfilled(
    journal: &Path,
    destination: &Path,
    identity: crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId,
    source: &Path,
    owner: Option<&str>,
) -> Result<(), WorktreeCopyError> {
    return remember_the_copy(
        journal,
        destination,
        identity,
        source,
        owner,
        "the copy did not finish",
        AnotherAttempt::ByTheNextCommand,
    );
}

/// What:
/// Name the worktree a copy gave up on,
/// with what ended the copy in the record itself.
/// Why:
/// A reason that lived only in the output of the command that saw the failure is gone with it;
/// the record repeats the words on every later command,
/// so the person reads which entry differs or which worktree cannot be reached,
/// not only that something is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rememberUnfilledWith({ journal, destination, identity, source, owner, reason });
/// ```
pub fn remember_unfilled_with(
    journal: &Path,
    destination: &Path,
    identity: crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId,
    source: &Path,
    owner: Option<&str>,
    reason: &str,
) -> Result<(), WorktreeCopyError> {
    // What: the conservative answer, for a caller that does not say which cause ended the copy.
    // Why: a record that says nothing tries the copy again costs a person nothing, and one that promised an attempt
    // nothing makes repeats a promise this release keeps nowhere; every caller that knows the cause says it.
    return remember_unfilled_with_answer(
        journal,
        destination,
        identity,
        source,
        owner,
        reason,
        AnotherAttempt::Never,
    );
}

/// What:
/// The same record,
/// with the answer about a second attempt decided by the caller.
/// Why:
/// The staging step and the installation both know whether the ceiling stopped the copy,
/// and a copy the ceiling stopped is the one no later command may stage again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rememberTheCopy({ journal, destination, identity, source, owner, reason, anotherAttempt });
/// ```
pub(crate) fn remember_unfilled_with_answer(
    journal: &Path,
    destination: &Path,
    identity: crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId,
    source: &Path,
    owner: Option<&str>,
    reason: &str,
    another_attempt: AnotherAttempt,
) -> Result<(), WorktreeCopyError> {
    return remember_the_copy(
        journal,
        destination,
        identity,
        source,
        owner,
        reason,
        another_attempt,
    );
}

/// What:
/// The one write of a record,
/// with the answer whether the copy it names ended.
/// Why:
/// The two callers differ in nothing else,
/// and a copy that ends must be told apart from one a kill cut off:
/// the first is never staged again,
/// the second is finished by the first command run in its worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeAtomicUnsynced(unfilledPathOf(journal), encodeUnfilled({ destination, identity, source, reason, owner, ended }))
/// ```
fn remember_the_copy(
    journal: &Path,
    destination: &Path,
    identity: crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId,
    source: &Path,
    owner: Option<&str>,
    reason: &str,
    another_attempt: AnotherAttempt,
) -> Result<(), WorktreeCopyError> {
    let copy: UnfilledCopy = UnfilledCopy {
        destination: destination.to_path_buf(),
        destination_identity: identity,
        source: source.to_path_buf(),
        reason: reason.to_string(),
        owner: owner.map(str::to_string),
        ended: match another_attempt {
            AnotherAttempt::Never => Ended::NothingTriesItAgain,
            AnotherAttempt::ByTheNextCommand => Ended::TheNextCommandTriesIt,
        },
    };
    let path: PathBuf = unfilled_path_of(journal);
    // Published whole by its rename and flushed by nobody: it names a worktree whose copy did not finish, and a power
    // cut that loses it loses a notice, never a byte (`SPEC.md`, "The records an add writes for itself").
    return write_atomic_unsynced(
        path.as_path(),
        encode_unfilled(&copy).as_bytes(),
        "unfilled-copy record",
    );
}

/// What:
/// Forget the record of a worktree whose copy completed.
/// Why:
/// The record promises that ignored files are missing,
/// and an installation that finished keeps nothing of that promise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await forgetUnfilled(journal);
/// ```
pub fn forget_unfilled(journal: &Path) -> Result<(), WorktreeCopyError> {
    return remove_file_if_present(unfilled_path_of(journal).as_path());
}

/// What:
/// Names one worktree whose ignored-state copy ended,
/// unless a record already names it.
/// Why:
/// The command that ends a copy and the pass that ends a copy another command left both write this one record,
/// so a late writer never replaces the reason an earlier one recorded;
/// the record is what stops every later command from staging the same tree for a reason that has not changed.
/// A worktree whose identity cannot be read gets no record:
/// nothing would prove such a record still describes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (await endedCopyOf(commonDir, destination)) return; await rememberUnfilledWith({ journal, destination, identity, source, reason });
/// ```
pub(crate) fn remember_a_copy_that_ended(
    common_dir: &Path,
    journal: &Path,
    destination: &Path,
    source: &Path,
    reason: &str,
    another_attempt: AnotherAttempt,
) -> Result<(), WorktreeCopyError> {
    // A worktree whose identity cannot be read is named by no record, so nothing is written for it.
    let Some(identity) =
        crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_add_binding_registration_path::path_identity(destination)
    else {
        return Ok(());
    };
    // A record that already says nothing tries this copy again is not replaced: a later attempt that failed for another
    // reason would otherwise turn a copy the ceiling stopped into one every command pays for again.
    if ended_copy_of(common_dir, destination)?.is_some() {
        return Ok(());
    }
    return remember_the_copy(
        journal,
        destination,
        identity,
        source,
        None,
        reason,
        another_attempt,
    );
}

/// What:
/// Settle every record whose worktree is gone or replaced,
/// and name every worktree that still holds less than its source ignores,
/// once,
/// with the words of the record that stands for it.
/// Why:
/// A record settles only against a proof about the worktree,
/// and a worktree that still stands is named again by each command that runs the recovery in it,
/// at the path it stands at now.
/// A record whose owner still runs belongs to a copy in progress,
/// so it is left without a word.
/// One copy can leave a record named after its journal and another named after its claim,
/// and the two can say different things about the same worktree;
/// the line is made from the record that stands for them,
/// which `answer_and_the_record_a_line_is_made_from` decides,
/// so no line promises an attempt no command makes or hides one that comes.
/// The naming is the worktree's own:
/// a command in another worktree settles a record whose worktree is gone and says nothing about one that stands,
/// because the line names a worktree the reader is not in and is longer than the answer of the command that prints it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notices = await reportUnfilledRecords(commonDir, destinations);
/// ```
pub fn report_unfilled_records(
    common_dir: &Path,
    destinations: &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::RecoveryDestinations<'_>,
) -> Result<Vec<String>, WorktreeCopyError> {
    let root: PathBuf = journal_root(common_dir);
    // What: every record whose owner is dead, in record-name order, before any of them is settled.
    // Why: which record stands for one worktree is decided against every record of that worktree, so all of them are
    // read before the first line is written and before the first record is settled.
    let mut standing: Vec<(PathBuf, UnfilledCopy)> = Vec::new();
    for name in unfilled_names(root.as_path())? {
        let path: PathBuf = root.join(name.as_str());
        let Some(copy) = read_unfilled(path.as_path())? else {
            continue;
        };
        // A copy that still runs wrote the record before its first entry: it is filling this worktree now.
        if !token_owner_is_dead(copy.owner.as_deref(), path.as_path())? {
            continue;
        }
        standing.push((path, copy));
    }
    let mut notices: Vec<String> = Vec::new();
    // What: the worktrees this pass has already judged.
    // Why: one copy can leave a record for its journal and another for its claim, and every record of a worktree is
    // read together before the one line about it is written and before its records are settled.
    let mut judged: Vec<crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId> = Vec::new();
    for (_, copy) in &standing {
        if judged.contains(&copy.destination_identity) {
            continue;
        }
        judged.push(copy.destination_identity);
        let mut of_the_worktree: Vec<(PathBuf, UnfilledCopy)> = Vec::new();
        for (other_path, other) in &standing {
            if other.destination_identity == copy.destination_identity {
                of_the_worktree.push((other_path.clone(), other.clone()));
            }
        }
        // `match` on where the worktree stands: one that is gone or was replaced settles every one of its records, one
        // that still stands is named where it is now, which a `git worktree move` changed from the path the records
        // wrote, and one whose registration cannot be read is kept for a later pass rather than settled on a guess.
        match standing_at(common_dir, copy) {
            Standing::Nowhere => {
                for (other_path, _) in &of_the_worktree {
                    remove_file_if_present(other_path.as_path())?;
                }
            }
            Standing::At(destination) => {
                // What: the worktree this command's one line is about, when this command runs in that worktree.
                // Why: the line names a worktree the reader is not in, and it is longer than the answer of the command
                // that prints it; the two moments where another worktree's missing state matters are told where they
                // happen, by that worktree's own add and by its own commands. A record whose worktree is gone is still
                // settled above, by a command in any worktree, because no command is left to run in it.
                if !crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_recovery_destinations::finishes_destination(
                    destinations,
                    destination.as_path(),
                ) {
                    continue;
                }
                // What: the record this worktree's one line is made from, out of the records read together.
                // Why: the record beside it can answer differently, and a line made from that one would promise an
                // attempt the pass refuses or hide one it makes; the line is made from the one that stands for both.
                let Some((_, record)) = answer_and_the_record_a_line_is_made_from(&of_the_worktree)
                else {
                    continue;
                };
                notices.push(unfilled_notice(&record.1, destination.as_path()))
            }
            Standing::Unproven => {}
        }
    }
    return Ok(notices);
}

/// Unfilled-copy controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_unfilled_record_tests.rs"]
mod tests;
