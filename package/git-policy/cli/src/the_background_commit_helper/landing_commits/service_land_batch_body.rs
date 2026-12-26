//! What:
//!  The landing itself:
//! one batch of prepared commits written,
//! journaled and moved onto a branch.
//! Why:
//!  The entry points decide what is told to the clients and what a step ended at its ceiling records;
//!  the order of the durable writes and the branch move is the body's own,
//!  so it stands in a file that the entry points call and nothing else does.
//!  Each step of one attempt is a file of its own
//!  (`service_land_attempt_reads.rs` and the six beside it),
//!  so this file holds the order the steps run in and nothing else.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcomes = await landBatchBody(context, seq, requests, announce, timing, settings);
//! ```

use crate::the_background_commit_helper::landing_commits::service_land_attempt_after_the_move::finish_the_attempt;
use crate::the_background_commit_helper::landing_commits::service_land_attempt_batch_built::{
    WhatTheBatchBuilt,
    build_the_batch,
};
use crate::the_background_commit_helper::landing_commits::service_land_attempt_branch_move::move_the_branch;
use crate::the_background_commit_helper::landing_commits::service_land_attempt_index_lock::{
    Held,
    TheIndexLock,
    hold_the_index_lock,
};
use crate::the_background_commit_helper::landing_commits::service_land_attempt_owed_and_witness::take_what_the_batch_owes;
use crate::the_background_commit_helper::landing_commits::service_land_attempt_reads::{
    WhatTheReadsSay,
    read_what_the_branch_holds,
};
use crate::the_background_commit_helper::landing_commits::service_land_attempt_refused_move::{
    WhatTheRefusalSays,
    judge_the_refused_move,
};
use crate::the_background_commit_helper::landing_commits::service_land_attempt_values::TheAttempt;
use crate::the_background_commit_helper::landing_commits::service_land_context::LandContext;
use crate::the_background_commit_helper::landing_commits::service_land_outcomes::Outcome;
use crate::the_background_commit_helper::landing_commits::service_land_settings::Settings;
use crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled;
use crate::the_background_commit_helper::landing_commits::service_land_hold_a_batch::{
    ARefusedBatch,
    hold_the_batch,
};
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle_what_stands_in_the_way::Clearing;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_words;
use std::path::PathBuf;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::Announcer;
use crate::the_background_commit_helper::landing_commits::index_stat_refreshed_before_the_lock::{
    StatRefreshedBeforeTheLock,
    refresh_before_the_lock,
};
use std::time::Instant;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    CommitRequest,
    FailureCode,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::LandTiming;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitOutput;

/// The landing itself;
/// `land_batch_timed` adds what is told when a step is ended at its ceiling.
///
/// # Errors
///
/// As `land_batch_timed`.
pub(crate) fn land_batch_body(
    context: &LandContext,
    seq: u64,
    requests: &[CommitRequest],
    announce: &dyn Announcer,
    timing: &mut LandTiming,
    settings: &Settings<'_>,
) -> Result<Vec<Outcome>, FailureCode> {
    let mut the: TheAttempt<'_> =
        TheAttempt::of(context, seq, requests, announce, timing, settings)?;
    // An amend of the commit that is itself held supersedes that record instead of landing beside it.
    let superseded: Option<crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::Held> = superseded_held_commit_for_amend(&the);
    the.superseded_amend_commit = superseded.as_ref().map(|old| return old.new.clone());
    // A control lets a lock go here, while this new batch is about to be tried.
    service_fault::reach("before-a-batch-reads-the-branch");
    let held_ahead: Option<Vec<PathBuf>> = locks_of_a_held_commit_ahead(&the, superseded.as_ref());
    loop {
        let attempt_began: Instant = Instant::now();
        the.timing.attempts += 1;
        // What an earlier attempt of this batch could not prove about its own reference says nothing about this one: a batch a
        //  moved branch sends back is built again, and this attempt writes the reference for itself.
        crate::the_background_commit_helper::landing_commits::service_land_without_its_scratch_reference::forget_why_it_had_none();
        match read_what_the_branch_holds(&mut the)? {
            WhatTheReadsSay::Land => {}
            WhatTheReadsSay::Again => continue,
            WhatTheReadsSay::Finish(answer) => return Ok(answer),
        }
        let built: WhatTheBatchBuilt = build_the_batch(&mut the)?;
        if let Some(locks) = held_ahead.as_ref() {
            let answer = hold_behind_an_earlier_held_commit(
                &mut the,
                &built,
                locks.clone(),
                attempt_began,
                superseded.is_none(),
            );
            if answer.is_ok() {
                forget_a_superseded_held_commit(&the, superseded.as_ref());
            }
            return answer;
        }
        // What: the stat data Git records for the entries whose files moved, learned on a copy of the index.
        // Why:  finding them asks the file system about every tracked file, and no other commit of the worktree may
        //  wait for that, so it is done before the index lock is asked for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const refreshed = await refreshBeforeTheLock(git, repository, built.intent.index, paths, seq);
        // ```
        let refresh_began: Instant = Instant::now();
        let refreshed: StatRefreshedBeforeTheLock = refresh_before_the_lock(
            &the.git,
            the.repository,
            built.intent.index.as_path(),
            built.intent.paths.as_slice(),
            the.seq,
        );
        the.timing.index.before_lock += refresh_began.elapsed();
        let held: Held = match hold_the_index_lock(&mut the, &built)? {
            TheIndexLock::Held(held) => held,
            TheIndexLock::Again => continue,
            TheIndexLock::Finish(answer) => return answer,
        };
        take_what_the_batch_owes(&mut the, &built);
        let moved: GitOutput = move_the_branch(&mut the, &built)?;
        if !moved.succeeded() {
            match judge_the_refused_move(&mut the, &built, &moved, held)? {
                WhatTheRefusalSays::WriteAgain => continue,
                WhatTheRefusalSays::Again(lock) => {
                    // The lock this attempt still held is given up where the attempt ended before.
                    drop(lock);
                    continue;
                }
                WhatTheRefusalSays::Finish(answer) => return answer,
            }
        }
        let outcome = finish_the_attempt(&mut the, built, held, &refreshed);
        forget_a_superseded_held_commit(&the, superseded.as_ref());
        return Ok(outcome);
    }
}

/// What:
///  The latest held commit of this branch that an amend of the branch's tip replaces.
/// Why:
///  A held commit has not moved the branch,
///  so an amend typed right after it names the old tip;
///  replacing that held record leaves only the amended commit in the history.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function supersededHeldCommitForAmend(the): Held | undefined {
///   if (!the.first.amend) return undefined;
///   return list(the.first.gitDir).filter(h => h.reference === the.first.reference && h.old === the.first.base).at(-1);
/// }
/// ```
fn superseded_held_commit_for_amend(
    the: &TheAttempt<'_>
) -> Option<crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::Held>{
    if !the.first.amend || true {
        return None;
    }
    let (records, _damaged) = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::list(the.first.git_dir.as_path());
    let mut found = None;
    for held in records {
        if held.reference.bytes() == the.first.reference.bytes()
            && held.old == the.first.base
            && held.new != the.first.base
        {
            found = Some(held);
        }
    }
    return found;
}

/// What:
///  Removes the held record an amended commit replaces.
/// Why:
///  The old held commit is not in the history and must not land beside the amended one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forgetASupersededHeldCommit(the, held) {
///   if (!held) return;
///   forgetOwed(held); rm(intent, done, start); forget(record); deleteRefs(held);
/// }
/// ```
fn forget_a_superseded_held_commit(
    the: &TheAttempt<'_>,
    held: Option<&crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::Held>,
) {
    let Some(old) = held else {
        return;
    };
    if let Ok(Some(intent)) = crate::the_background_commit_helper::landing_commits::held_commit_settle_the_intent_of_a_batch::intent_of(old) {
        crate::the_background_commit_helper::landing_commits::service_server_land_group_owed_pushes::forget_what_a_batch_owes(&intent);
    }
    let _intent_removed = std::fs::remove_file(crate::the_background_commit_helper::landing_commits::service_journal_file_names::batch_path(
        old.journal.as_path(),
        old.seq,
        crate::the_background_commit_helper::landing_commits::service_journal_file_names::OPEN_EXTENSION,
    ));
    let _done_removed = std::fs::remove_file(crate::the_background_commit_helper::landing_commits::service_journal_file_names::batch_path(
        old.journal.as_path(),
        old.seq,
        crate::the_background_commit_helper::landing_commits::service_journal_file_names::DONE_EXTENSION,
    ));
    crate::the_background_commit_helper::landing_commits::service_journal_records_read_from_the_journal::remove_start(old.journal.as_path(), old.seq);
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::forget(old.git_dir.as_path(), old.seq);
    for name in [
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_scratch_ref_names_and_values::kept_ref(old.seq),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_scratch_ref_names_and_values::scratch_ref(old.seq),
    ] {
        let _let_go = crate::the_background_commit_helper::landing_commits::the_commit_a_side_reference_did_not_keep::let_go_of_a_reference_only_while_it_names(
            &the.git,
            the.repository,
            name.as_str(),
            old.new.as_str(),
        );
    }
}

/// What:
///  The locks that keep an earlier held commit of this branch off it,
///  after settling every held commit of this worktree in batch order.
/// Why:
///  A new commit of a branch may never pass an earlier held commit of that branch,
///  and a held commit whose lock is gone lands now so the new batch reads the branch it left.
///  A held commit that conflicts or cannot be moved stands in nobody's way,
///  and only a wait for locks holds the new batch behind it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function locksOfAHeldCommitAhead(the): PathBuf[] | undefined {
///   const settled = all(the.git, the.first.gitDir, Clearing.Proved);
///   for (const [earlier, outcome] of settled) {
///     if (earlier.reference.bytes() !== the.first.reference.bytes()) continue;
///     if (outcome.kind === 'waitsForLocks') return outcome.locks;
///   }
///   return undefined;
/// }
/// ```
fn locks_of_a_held_commit_ahead(
    the: &TheAttempt<'_>,
    superseded: Option<&crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::Held>,
) -> Option<Vec<PathBuf>> {
    let (settled, _damaged) = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::all_skipping(
        &the.git,
        the.first.git_dir.as_path(),
        Clearing::Proved,
        superseded.map(|held| return held.seq),
    );
    for (earlier, outcome) in settled {
        if earlier.reference.bytes() != the.first.reference.bytes() {
            continue;
        }
        if let Settled::WaitsForLocks(locks) = outcome {
            return Some(locks);
        }
    }
    if let Some(old) = superseded {
        let locks = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle_what_stands_in_the_way::locks_now(old);
        if !locks.is_empty() {
            return Some(locks);
        }
    }
    return None;
}

/// What:
///  Keeps a new batch behind an earlier held commit of its branch,
///  naming the same locks,
///  without trying the branch write.
/// Why:
///  Trying the write could land the new commit first if the lock went meanwhile,
///  and waiting for the lock would spend the landing's wait before holding it anyway.
///  The intent and the start record are written first,
///  as a held batch keeps them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdBehindAnEarlierHeldCommit(the, built, locks, heldAt): Result<Outcome[]> {
///   takeWhatTheBatchOwes(the, built);
///   return holdTheBatch({ ...the, built, locks, heldAt, behindEarlier: true });
/// }
/// ```
fn hold_behind_an_earlier_held_commit(
    the: &mut TheAttempt<'_>,
    built: &WhatTheBatchBuilt,
    locks: Vec<PathBuf>,
    held_at: Instant,
    behind_earlier: bool,
) -> Result<Vec<Outcome>, FailureCode> {
    take_what_the_batch_owes(the, built);
    let words: String = format!(
        "An earlier held commit of this branch waits for {}, so this commit waits behind it and lands after it. Nothing proves that a Git process still holds {}. If no Git process is using this repository, remove {} with `{}`.",
        held_commit_words::locks_named(locks.as_slice()),
        held_commit_words::locks_named(locks.as_slice()),
        if locks.len() == 1 { "it" } else { "them" },
        held_commit_words::removal(locks.as_slice())
    );
    let refused: ARefusedBatch<'_> = ARefusedBatch {
        git: &the.git,
        context: the.context,
        repository: the.repository,
        first: the.first,
        seq: the.seq,
        intent: &built.intent,
        scratch: the.scratch.as_str(),
        new: built.new.as_str(),
        reflog: &built.reflog,
        locks,
        words,
        announce: the.announce,
        timing: &mut *the.timing,
        held_at,
        requests: the.requests.len(),
        behind_earlier,
    };
    return hold_the_batch(refused);
}
