//! What:
//!  What a landing does when a reference lock keeps its branch where it is:
//!  it publishes the record of the hold,
//!  keeps the intent and the side reference that hold the commit,
//!  and answers the client with the words the person reads.
//! Why:
//!   The owner chose "Make it,
//!  hold until lock goes (Recommended)" (2026-11-09),
//!  and the rule it answers is "Commits should never fail."
//!  The commit is written and kept,
//!  the command exits `0`,
//!  and the next command that finds the lock gone moves the branch
//!  (`held_commit_settle.rs`).
//!  This file holds that arm of the landing,
//!  and the two ways a batch ends without landing,
//!  so the landing's body stays under the file limit the repository linter enforces
//!  (`monochromatic-lint.config.jsonc`,
//!  `rust/max-lines`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! return await holdABatch({ ...landing, locks }) // one held outcome per request, or the failure that names the lock
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::{
    Holding,
    hold,
    list,
};

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_words::{
    answer,
    waiting,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::landed_summary::short_name;
use crate::the_background_commit_helper::landing_commits::service_land_context::LandContext;
use crate::the_background_commit_helper::landing_commits::service_land_outcomes::Outcome;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::{
    Announce,
    Announcer,
};
use crate::the_background_commit_helper::landing_commits::service_journal_file_names::{
    OPEN_EXTENSION,
    batch_path,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent;
use crate::the_background_commit_helper::landing_commits::service_journal_records_read_from_the_journal::remove_start;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    CommitRequest,
    FailureCode,
};
use crate::the_background_commit_helper::landing_commits::service_server_land_group_owed_pushes::forget_what_a_batch_owes;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::LandTiming;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Instant;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error as service_error_line;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;

/// What:
///  The place and commit of every request whose commit this batch built.
/// Why:
///  A request the batch left out is not in `built.commits`,
///  so it gets no held answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// heldPlacesOf(landing, commits, newCommit) // [[place, commit], ...]
/// ```
pub(crate) fn held_places_of(
    landing: &[(usize, &CommitRequest)],
    commits: &[String],
    new: &str,
) -> Vec<(usize, String)> {
    let mut held: Vec<(usize, String)> = Vec::with_capacity(landing.len());
    for (slot, (place, _)) in landing.iter().enumerate() {
        let commit: String = match commits.get(slot) {
            Some(found) => found.clone(),
            None => new.to_owned(),
        };
        held.push((*place, commit));
    }
    return held;
}

/// What:
///  The exact path names each commit of a batch asked to record,
///  as bytes,
///  in the order of the batch's requests.
/// Why:
///  The held record carries them so a replay can apply a take-back of an earlier held commit's change on a path
///  whose content equals the old branch and so appears in no difference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namedPathsOf = (batch) => batch.map((request) => request.named_paths.map((path) => pathBytes(path)));
/// ```
pub(crate) fn named_paths_of(batch: &[&CommitRequest]) -> Vec<Vec<Vec<u8>>> {
    let mut all: Vec<Vec<Vec<u8>>> = Vec::with_capacity(batch.len());
    for request in batch {
        let mut paths: Vec<Vec<u8>> = Vec::new();
        for path in &request.named_paths {
            paths.push(crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_bytes_of(path.as_path()).to_vec());
        }
        all.push(paths);
    }
    return all;
}

/// What a landing knows when a reference lock kept its branch where it was.
pub struct ARefusedBatch<'a> {
    /// How the landing runs Git.
    pub git: &'a GitContext,
    /// The journal and the Git settings of the landing.
    pub context: &'a LandContext,
    /// The worktree root.
    pub repository: &'a Path,
    /// The first request of the batch.
    pub first: &'a CommitRequest,
    /// The batch number.
    pub seq: u64,
    /// The batch's intent,
    /// written before the branch write.
    pub intent: &'a Intent,
    /// The side reference that holds the batch's commits.
    pub scratch: &'a str,
    /// The commit the batch would put on the branch.
    pub new: &'a str,
    /// The message the branch move writes in the reflog.
    pub reflog: &'a OsString,
    /// The locks that stood when the write was refused.
    pub locks: Vec<PathBuf>,
    /// The words the judgement gives those locks.
    pub words: String,
    /// The clients of the batch.
    pub announce: &'a dyn Announcer,
    /// The landing's clock.
    pub timing: &'a mut LandTiming,
    /// When the landing took the index lock,
    /// which the hold and the wait are counted from.
    pub held_at: Instant,
    /// The outcomes of the attempt,
    /// one per request,
    /// with `RetryPrepare` at every place the batch left out.
    pub(crate) outcomes: Vec<Outcome>,
    /// The places of the requests whose commits this batch built,
    /// each with the commit it became,
    /// which are the only ones that become `Held`.
    pub(crate) held_places: Vec<(usize, String)>,
    /// Whether an earlier held commit of this branch waits for a lock,
    /// so this commit lands after that one.
    pub(crate) behind_earlier: bool,
    /// The exact path names each commit of this batch asked to record,
    /// in the same order as `held_places`.
    pub(crate) named_paths: Vec<Vec<Vec<u8>>>,
}

/// What:
///  Holds the batch behind the locks that stand,
///  gives each request built into the batch its own held outcome,
///  and leaves the answer of every request the batch left out as it was.
/// Why:
///   A request left out was answered `retry-prepare` and is prepared again,
///  so giving it the batch's commit would say its change was made when it is in none.
///   The record is published before the client is answered,
///  so a kill at any instruction leaves either no record and the batch's intent
///  (which a restart settles from the branch,
///  keeping the commit on `refs/cli-git/kept/<batch>`) or a record that names the batch.
///  Nothing is removed here:
///  the lock is left where it is,
///  and the side reference and the intent stay,
///  because the branch is theirs to move yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = await hold(recordOf(refused)); forgetThePushes(); return outcomes.map((outcome, i) => heldPlaces.includes(i) ? heldOutcome(held, commitOf(i)) : outcome)
/// ```
///
/// # Errors
///
/// `ReferenceLocked` when the record cannot be written,
/// which is the one way such a commit still ends,
/// with the lock named.
pub(crate) fn hold_the_batch(refused: ARefusedBatch<'_>) -> Result<Vec<Outcome>, FailureCode> {
    let holding: Holding<'_> = Holding {
        journal: refused.context.journal.as_path(),
        repository: refused.repository,
        common_dir: refused.first.common_dir.as_path(),
        git_dir: refused.first.git_dir.as_path(),
        index: refused.first.index.as_path(),
        reference: &refused.first.reference,
        seq: refused.seq,
        intent: refused.intent,
        locks: refused.locks,
        named_paths: refused.named_paths,
        reflog: crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_bytes_of(Path::new(refused.reflog.as_os_str())),
    };
    match hold(holding) {
        Ok(held_batch) => {
            refused.timing.hold += refused.held_at.elapsed();
            // Nothing landed, so nothing of this batch is owed: no push of it may run, and no index update is owed, since its
            //  branch has not moved. Both records are taken again when the branch actually moves (`held_commit_settle.rs`), and
            //  one left here would say a commit no branch names waits for a push, or that a commit that landed did not finish
            //  the index when no commit landed at all.
            forget_what_a_batch_owes(refused.intent);
            log(format!(
                "batch {} {} is held: the commit {} is kept, and {} has not moved yet because a lock stands in the way of its write. \
The branch moves as soon as the lock is gone. {}",
                refused.seq,
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(refused.repository),
                refused.new,
                refused.first.reference,
                refused.words
            ).as_str());
            let objects: PathBuf = refused.first.common_dir.join("objects");
            let short: String = short_name(
                refused.git,
                refused.repository,
                objects.as_path(),
                None,
                refused.new,
            );
            let held_now: usize = list(refused.first.git_dir.as_path()).0.len();
            let can_be_carried: bool = !crate::the_background_commit_helper::landing_commits::held_commit_replay_reads::cannot_be_carried(refused.git, &held_batch);
            refused.announce.announce(Announce::Holder(waiting(
                &held_batch,
                short.as_str(),
                held_batch.locks.as_slice(),
                refused.behind_earlier,
                can_be_carried,
            )));
            let mut outcomes: Vec<Outcome> = refused.outcomes;
            for (place, commit) in refused.held_places {
                let held_short: String = short_name(
                    refused.git,
                    refused.repository,
                    objects.as_path(),
                    None,
                    commit.as_str(),
                );
                if let Some(slot) = outcomes.get_mut(place) {
                    *slot = Outcome::Held {
                        commit,
                        words: answer(
                            &held_batch,
                            held_short.as_str(),
                            held_now,
                            refused.behind_earlier,
                            can_be_carried,
                        ),
                    };
                }
            }
            return Ok(outcomes);
        }
        // A record that cannot be written is a commit that could not be made durable: the words are the lock's own, and nothing
        //  was changed.
        Err(error) => {
            service_error_line(format!(
                "batch {} {} could not be held: the record that keeps its commit cannot be written ({error}), so the branch did not move and \
its commit is not kept; {} Run the commit again once the journal at {} can be written",
                refused.seq,
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(refused.repository),
                refused.words,
                refused.context.journal.display()
            ).as_str());
            refused.announce.announce(Announce::Holder(refused.words));
            // The commit was built and is on no branch, so it is kept where a commit that did not land is kept: the record
            //  that would have held it could not be written, and the person is told where the commit is
            //  (`end_a_batch_that_will_not_land`).
            end_a_batch_that_will_not_land(
                &DropTheBatch {
                    git: refused.git,
                    context: refused.context,
                    repository: refused.repository,
                    seq: refused.seq,
                    intent: refused.intent,
                    scratch: refused.scratch,
                },
                refused.announce,
            );
            return Err(FailureCode::ReferenceLocked);
        }
    }
}

/// What:
///  Puts what the landing waits for and how long in the journal.
/// Why:
///  A person reading the journal sees the lock a commit met,
///  the repository it belongs to,
///  and the bound is the margin the lock is judged at,
///  so the line names the seconds a holder has.
///  The commit is kept and nothing failed,
///  so the line never says the write was refused:
///  the line a lock raises says what waits,
/// what happens next,
/// and what,
/// if anything,
/// the person may do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// warn(`batch ${seq} in the repository at ${repo}: the write of ${ref} has not happened yet ...`)
/// ```
pub(crate) fn say_it_waits(
    seq: u64,
    repository: &Path,
    reference: &crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName,
    old: &str,
    within_bound: bool,
) {
    if !within_bound {
        return;
    }
    warn(format!(
        "batch {seq} {}: the write of {} has not happened yet, because the branch still names {old}, so a reference lock \
stands in the way. The commit is kept, and this landing keeps trying for {} seconds from its first try: if the lock goes before that, \
this command moves the branch before it answers, and otherwise the next command in that worktree moves it. Nothing is needed from you \
unless no Git process is using that repository, and then removing the lock lets the commit land.",
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(repository),
        reference.spoken(),
        crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::REFERENCE_LOCK_WAIT.as_secs()
    ).as_str());
}

/// What a landing knows when the wait for the locks ended and nothing stands:
/// the refusal this batch keeps meeting is Git's own.
pub struct GivenUp<'a> {
    /// How the landing runs Git.
    pub git: &'a GitContext,
    /// The journal and the Git settings of the landing.
    pub context: &'a LandContext,
    /// The worktree root.
    pub repository: &'a Path,
    /// The batch number.
    pub seq: u64,
    /// The batch's intent.
    pub intent: &'a Intent,
    /// The side reference that held the batch's commits.
    pub scratch: &'a str,
    /// The branch,
    /// by the bytes Git printed for its name.
    pub reference: &'a crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName,
    /// What Git said when it refused the write.
    pub stderr: &'a [u8],
    /// The clients of the batch.
    pub announce: &'a dyn Announcer,
}

/// What:
///  Gives a batch that will never land back,
///  and keeps the commit it built where a commit that did not land is kept,
///  so a commit the person is told was not made is still findable.
/// Why:
///   A commit no branch names and no reference names is one `git gc --prune=now` takes,
///  and the person is told the commit was not made and where it is kept
///  (the owner's rule "never discard user data").
///  The reference the batch held it on goes only once the kept reference names the commit,
///  and stays when that keep cannot be written
///  (`keep_an_unlanded_commit`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kept = keepAnUnlandedCommit(...); forgetTheBatch(); if (kept.named) updateRef(['-d', scratch, new])
/// ```
pub(crate) fn end_a_batch_that_will_not_land(
    drop: &DropTheBatch<'_>,
    announce: &dyn Announcer,
) {
    let new: &str = drop.intent.new.as_str();
    let kept: crate::the_background_commit_helper::landing_commits::the_commit_a_side_reference_did_not_keep::AKeptCommit =
        crate::the_background_commit_helper::landing_commits::the_commit_a_side_reference_did_not_keep::keep_an_unlanded_commit(
            drop.git,
            drop.repository,
            drop.seq,
            drop.scratch,
            new,
            announce,
        );
    forget_the_batch_that_will_not_land(drop);
    if kept.named {
        let _let_go =
            crate::the_background_commit_helper::landing_commits::the_commit_a_side_reference_did_not_keep::let_go_of_a_reference_only_while_it_names(
                drop.git,
                drop.repository,
                drop.scratch,
                new,
            );
    }
}

/// What:
///  Ends a batch whose refused write is Git's own,
/// not a lock's.
/// Why:
///  The wait ended and nothing stands,
///  so the words Git gave are what the person is told,
///  and the batch is given back with them.
///  This is the one way a commit whose branch write met a lock still ends with a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// tellTheClients(gitSaid); dropTheBatch(); return ReferenceLocked
/// ```
pub(crate) fn give_up(given: &GivenUp<'_>) -> FailureCode {
    let said: String = String::from_utf8_lossy(given.stderr).trim().to_string();
    service_error_line(format!(
        "batch {} {} could not move {}: {said}",
        given.seq,
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_life_lines::in_the_repository_at(given.repository),
        given.reference
    ).as_str());
    given.announce.announce(Announce::Holder(format!(
        "The wait for the lock has ended, and Git said: {said}"
    )));
    end_a_batch_that_will_not_land(
        &DropTheBatch {
            git: given.git,
            context: given.context,
            repository: given.repository,
            seq: given.seq,
            intent: given.intent,
            scratch: given.scratch,
        },
        given.announce,
    );
    return FailureCode::ReferenceLocked;
}

/// What a landing gives back when its batch will never land.
pub struct DropTheBatch<'a> {
    /// How the landing runs Git.
    pub git: &'a GitContext,
    /// The journal and the Git settings of the landing.
    pub context: &'a LandContext,
    /// The worktree root.
    pub repository: &'a Path,
    /// The batch number.
    pub seq: u64,
    /// The batch's intent.
    pub intent: &'a Intent,
    /// The side reference that held the batch's commits.
    pub scratch: &'a str,
}

/// What:
///  Gives back everything a batch that will never land took:
///  its intent,
///  what it owed,
///  the witness of the index it saw,
///  and the side reference that held its commit,
///  and only while that reference still names the commit this batch built.
/// Why:
///   Nothing of it will land,
///  so no record of it survives
///  and the objects it imported are left to Git's own pruning,
///  as they were before a commit could be held.
///  A command that reads a reference and then removes it by name alone removes whatever another command wrote in between,
///  and that may be the only name of another commit,
///  so the removal is Git's own compare-and-delete with the value that was read
///  (the owner's rule "never discard user data").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rm(intent); forgetWhatABatchOwes(intent); rm(start); updateRef(['-d', scratch, new])
/// ```
pub(crate) fn drop_the_batch(drop: &DropTheBatch<'_>) {
    forget_the_batch_that_will_not_land(drop);
    let _let_go =
        crate::the_background_commit_helper::landing_commits::the_commit_a_side_reference_did_not_keep::let_go_of_a_reference_only_while_it_names(
            drop.git,
            drop.repository,
            drop.scratch,
            drop.intent.new.as_str(),
        );
}

/// What:
///  The ending of a batch whose branch write Git never started:
///  the branch did not move,
///  so nothing of the batch lands and everything it took is given back.
/// Why:
///  A step that ended at its ceiling keeps the commit the side reference holds before this
///  (`keep_what_an_ended_step_built`),
///  so that reference is left where the keeping reads it and only the records go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// endABatchTheWriteNeverStarted(drop, code) // the records go; a ceiling step keeps the commit first
/// ```
pub(crate) fn end_a_batch_the_write_never_started(
    drop: &DropTheBatch<'_>,
    code: FailureCode,
    announce: &dyn Announcer,
) {
    if code == FailureCode::StepTooSlow {
        forget_the_batch_that_will_not_land(drop);
        return;
    }
    end_a_batch_that_will_not_land(drop, announce);
}

/// What:
///  The intent,
/// what the batch owes and the witness it saw:
/// everything a batch that will never land gives back,
///  except the side reference that holds what it built.
/// Why:
///   A landing that gives up before its branch move removes those three as its last step;
///  a step ended at its ceiling keeps the commit the reference holds first (`keep_what_an_ended_step_built`),
///  so that caller takes this and leaves the reference where the keeping reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rm(intent); forgetWhatABatchOwes(intent); rm(start)
/// ```
pub(crate) fn forget_the_batch_that_will_not_land(drop: &DropTheBatch<'_>) {
    let _intent_removed = std::fs::remove_file(batch_path(
        drop.context.journal.as_path(),
        drop.seq,
        OPEN_EXTENSION,
    ));
    forget_what_a_batch_owes(drop.intent);
    remove_start(drop.context.journal.as_path(), drop.seq);
}

/// Controls for giving a batch back,
/// and for keeping the commit it built as it is given back.
#[cfg(test)]
#[path = "service_land_hold_a_batch_tests.rs"]
mod tests;
