//! What:
//!  Lands one group of queued requests as a batch and answers each client:
//! settles open batches first,
//! answers repeats and requests landed before,
//! numbers the batch,
//! lands it,
//! and logs every answer with its timings.
//! Why:
//!  The landing thread of `service_server.rs` calls it once per group;
//! it is the largest step of the service,
//! so its parts each stand in a file of this folder and the loop that feeds it stays short.
//!
//! The parts of one landing,
//! each a file of this folder,
//! in the order they build on each other:
//!
//! - `service_server_land_group_the_batches_left_open.rs`:
//!   the batches an earlier service left open,
//!   settled before this one lands.
//! - `service_server_land_group_the_words_a_client_waits_with.rs`:
//!   what the landing waits for and the place each request of the batch has.
//! - `service_server_land_group_the_answers_to_a_batch.rs`:
//!   what each request of a landed batch came to,
//!   the repeats answered from it,
//!   and the note that names the repository to the next service.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await landGroup(context, instance, seq, group, landed, captures);
//! ```
/// What one landed batch tells its requests.
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_land_group_the_answers_to_a_batch::TheAnswersToABatch;
use crate::the_background_commit_helper::settling_the_batches_an_earlier_service_left_open::service_server_land_group_the_batches_left_open::settle_open_batches;
/// The words a client of one batch waits with.
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_land_group_the_words_a_client_waits_with::{
    AnnounceToStreams,
    place_notices,
    waited_since_accepted,
};

use crate::the_background_commit_helper::landing_commits::service_captures::CaptureMemory;
use crate::the_background_commit_helper::landing_commits::service_land::land_batch_timed_with_held_ahead;
use crate::the_background_commit_helper::landing_commits::service_land_context::LandContext;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::storage_failure;
use crate::the_background_commit_helper::landing_commits::service_journal::{
    BatchClaim,
    claim_batch,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    CommitRequest,
    FailureCode,
    ServiceMessage,
};
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_land_group_answer_log::{
    BatchTimes,
    log_answer,
};
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_queue_types_and_send::Queued;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::LandTiming;
use std::collections::HashMap;
use std::time::{
    Duration,
    Instant,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error as service_error_line;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;

/// Lands one group of jobs that share a branch,
/// and answers each client.
/// `place_after` is the wait a batch's first request must have borne before it is told it is next
/// (`wait_ceilings.rs`,
/// `WAITING_NOTICE_AFTER`),
/// and `note_ceiling` the wait its note to the next service is granted
/// (`wait_ceilings.rs`,
/// `LANDING_WATCH_NOTE_CEILING`).
/// Records the identities of the requests whose scratch tree the landing did not read for good,
/// because the answer sent their client back to read the private index of the attempt it captured
/// (`service_prepare_ready_shapes.rs`,
/// `HandedBackTree`):
/// those trees stay where they are until the client that owns them removes them.
pub(crate) fn land_group(
    context: &LandContext,
    instance: Option<&str>,
    own_git_dir: Option<&std::path::Path>,
    seq: &mut u64,
    group: Vec<Queued>,
    landed: &mut HashMap<String, String>,
    captures: &mut CaptureMemory,
    place_after: Duration,
    note_ceiling: Duration,
    handed_back: &mut std::collections::HashSet<String>,
    drawn: &std::sync::Arc<crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_shadow_draw::DrawnShadows>,
) {
    let group_began: Instant = Instant::now();
    // Requests this service already landed are answered from memory; the rest are still to land.
    let mut again: Vec<Queued> = Vec::new();
    let mut pending: Vec<Queued> = Vec::new();
    for queued in group {
        if landed.contains_key(&queued.0.id) {
            again.push(queued);
        } else {
            pending.push(queued);
        }
    }
    let unlanded: BatchTimes = BatchTimes::not_landed(group_began);
    for (request, stream, arrival) in again {
        stream.send(&ServiceMessage::Landed {
            id: request.id.clone(),
            commit: landed[&request.id].clone(),
            already: true,
            landing: None,
        });
        log_answer(&unlanded, &request, &arrival, 1, "already");
    }
    // The same request sent twice into one batch (a client that reconnected) is landed once and answered twice.
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    // The first request of an identity is fresh; each later one with the same identity is a repeat.
    let mut fresh: Vec<Queued> = Vec::new();
    let mut repeats: Vec<Queued> = Vec::new();
    for queued in pending {
        if seen.insert(queued.0.id.clone()) {
            fresh.push(queued);
        } else {
            repeats.push(queued);
        }
    }
    if fresh.is_empty() {
        return;
    }
    // What:
    //  A request whose client is gone before its commit lands is not made.
    // Why:
    //  A commit exists for the person who asked for it,
    //  and nothing reads the answer of a client that went away,
    //  while native Git makes no commit for a command that was ended.
    // This is the first of the two places the landing asks:
    //  the body asks again while it waits for another program's index lock,
    //  which is where a person's interrupt lands.
    //  The tree stays for a client that reconnects and sends the same request again,
    //  and the sweep takes it by age otherwise (`service_prepare_ready_shapes.rs`).
    let mut present: Vec<Queued> = Vec::with_capacity(fresh.len());
    for queued in fresh {
        if queued.1.client_is_gone() {
            log(format!(
                "dropped the request {} whose client is gone before its commit landed",
                queued.0.id
            )
            .as_str());
            handed_back.insert(queued.0.id.clone());
        } else {
            present.push(queued);
        }
    }
    fresh = present;
    if fresh.is_empty() {
        return;
    }
    // A batch whose branch moved but whose index update had to give up (another program held Git's index lock the whole
    //  time) left its intent open; settling it first puts the index right before anything else changes it.
    let settling: Instant = Instant::now();
    let _settled = settle_open_batches(context, instance, own_git_dir);
    let settle: Duration = settling.elapsed();
    // A request whose identity an open batch with a held record already names is answered with that record's held answer:
    //  its commit is made and kept, and holding it a second time would land a second commit whose change the tip already holds.
    let mut held_again: Vec<Queued> = Vec::new();
    let mut held_details: Vec<(String, String)> = Vec::new();
    let mut landable: Vec<Queued> = Vec::new();
    for queued in fresh {
        if let Some((held, commit)) = crate::the_background_commit_helper::sending_the_commit_request_and_settling_what_landed::service_commit_looking_for_what_landed::a_held_record_of(
            context.journal.as_path(),
            queued.0.git_dir.as_path(),
            queued.0.id.as_str(),
        ) {
            let objects: std::path::PathBuf = held.common_dir.join("objects");
            let short: String = crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::landed_summary::short_name(
                &context.git,
                held.repository.as_path(),
                objects.as_path(),
                None,
                commit.as_str(),
            );
            let waiting_count: usize = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::list(held.git_dir.as_path()).0.len();
            let words: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_words::answer(
                &held,
                short.as_str(),
                waiting_count,
                crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle_what_stands_in_the_way::after_an_earlier(&held),
                !crate::the_background_commit_helper::landing_commits::held_commit_replay::cannot_be_carried(&context.git, &held),
            );
            held_details.push((commit, words));
            held_again.push(queued);
        } else {
            landable.push(queued);
        }
    }
    for (position, (queued, (commit, words))) in held_again.iter().zip(held_details).enumerate() {
        let (request, stream, arrival) = queued;
        stream.send(&ServiceMessage::Held {
            id: request.id.clone(),
            commit,
            words,
        });
        log_answer(&unlanded, request, arrival, position + 1, "held-again");
    }
    fresh = landable;
    if fresh.is_empty() {
        return;
    }
    // The number is taken from the journal, not from this service's count alone: another service of the same journal may count
    //  from the same clock reading, and two landings with one number would overwrite each other's records.
    let claim: BatchClaim = match claim_batch(context.journal.as_path(), *seq + 1) {
        Ok(claim) => claim,
        Err(error) => {
            let code: FailureCode = storage_failure(&error);
            service_error_line(
                format!(
                    "no batch number could be taken in {}: {error}",
                    context.journal.display()
                )
                .as_str(),
            );
            for (position, (request, stream, arrival)) in fresh.iter().enumerate() {
                stream.send(&ServiceMessage::Failed {
                    id: request.id.clone(),
                    code,
                    cause: None,
                });
                log_answer(
                    &unlanded,
                    request,
                    arrival,
                    position + 1,
                    format!("failed:{}", code.word()).as_str(),
                );
            }
            return;
        }
    };
    *seq = claim.seq();
    // The first request of a batch has waited since its connection was accepted; the wait that matters for being told
    //  it is next is the one it has borne when the batch begins to land.
    let waited: Duration = fresh.first().map_or(Duration::ZERO, waited_since_accepted);
    for (number, of) in place_notices(fresh.len(), waited, place_after) {
        let Some((_, stream, _)) = fresh.get(number - 1) else {
            continue;
        };
        stream.send(&ServiceMessage::Position {
            number,
            of,
        });
    }
    let mut requests: Vec<CommitRequest> = Vec::new();
    for (request, _, _) in &fresh {
        requests.push((**request).clone());
    }
    let announce: AnnounceToStreams<'_> = AnnounceToStreams {
        fresh: fresh.as_slice(),
    };
    // The next commit in this worktree takes a finished private repository instead of making one. The fill runs beside this
    //  landing, on the service's own workers, so the commit that waits for the answer below pays nothing for it.
    if let Some(first) = requests.first() {
        crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_shadow_pool_fill::start(&context.git, first);
        // What: The scratch trees a killed command left are collected while this landing runs.
        // Why:  The collection lists the repository scratch directory and asks the file system about every entry, which was
        //       the largest single cause of a commit's own time in the records of 2026-11-11 (13,482 ms of 48). The commit
        //       that makes its tree no longer collects, so the work is here, beside the loop, on a thread of its own.
        crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_repository_scratch_sweep::start(first.common_dir.as_path());
    }
    let mut landing: LandTiming = LandTiming::default();
    let landing_began: Instant = Instant::now();
    let held_ahead: Option<Vec<std::path::PathBuf>> = requests
        .first()
        .and_then(|first| return locks_of_a_held_commit_ahead(context, first));
    let result = land_batch_timed_with_held_ahead(
        context,
        *seq,
        &requests,
        &announce,
        &mut landing,
        held_ahead,
    );
    // What: The next commit in this worktree is handed a finished shadow the service renamed out of the pool before it asked.
    // Why:  The rename is the call that waited seconds on this volume, and doing it here — on a thread of its own, after this
    //       landing — takes it off every commit's wait while leaving every check the claim makes with the commit. It runs
    //       after the landing rather than before it so that the fill this landing started has made its member by then,
    //       and it makes one itself when the pool is still empty (`draw_one`).
    if let Some(first) = requests.first() {
        crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_shadow_draw::start(&context.git, first, drawn);
    }
    // What: The claim the service kept on a drawn tree a commit was handed goes once that commit's request names it.
    // Why:  The request is sent only after the commit has built in the tree and taken its own claim, so the tree stays held
    //       by the commit from here on, and the service's claim on a tree this landing is about to remove is no longer needed
    //       (`service_shadow_draw.rs`, `hand_out`; `shadow_drawn.rs`, `HandedShadow`).
    for request in &requests {
        if let Some(handed) = request.shadow.as_deref() {
            let _let_go: bool = drawn.let_go_of(handed);
        }
    }
    // The intent or the finished batch keeps the number now; a landing that wrote none gives the number back.
    drop(claim);
    // How many requests were still waiting when this landing finished: the batch's own are still unanswered here, so they come
    //  out of the count, and what is left is how many commits queued behind this landing.
    let waiting: usize = crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_reply::Reply::waiting();
    let queued_behind: usize = waiting.saturating_sub(fresh.len());
    let times: BatchTimes = BatchTimes {
        batch: *seq,
        size: fresh.len(),
        group_began,
        settle,
        landing,
        land_total: landing_began.elapsed(),
        landed_at: Instant::now(),
        queued_behind,
    };
    let mut answers: TheAnswersToABatch<'_> = TheAnswersToABatch::of(
        context,
        instance,
        note_ceiling,
        &times,
        landed,
        handed_back,
        captures,
    );
    match result {
        Ok(outcomes) => {
            let _cleared = crate::waiting_your_turn_to_change_git_files::keeping_one_commit_on_the_wrappers_own_side_reference::the_answer_of_one_git_step_of_a_side_reference::take_ceiling_step();
            // What this batch landed is remembered before any answer, so a commit sent back in the same batch is told about it.
            answers.remember_what_landed(fresh.as_slice(), outcomes.as_slice());
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::reach("before-ack");
            answers.answer_the_repeats(fresh.as_slice(), repeats.as_slice(), outcomes.as_slice());
            for (position, ((request, stream, arrival), outcome)) in
                fresh.iter().zip(outcomes).enumerate()
            {
                let word: &str = answers.answer(request, stream, outcome);
                log_answer(&times, request, arrival, position + 1, word);
            }
        }
        Err(code) => {
            // What: the sentence a failed step kept, logged before the answers that name only the code.
            // Why:  without it a landing that answered `unavailable` left no line saying which step failed or what the system answered.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const sentence = takeCeilingStep(); if (sentence) serviceError(`batch ${seq} failed with ${code}: ${sentence}`)
            // ```
            let sentence: Option<String> = crate::waiting_your_turn_to_change_git_files::keeping_one_commit_on_the_wrappers_own_side_reference::the_answer_of_one_git_step_of_a_side_reference::take_ceiling_step();
            if let Some(words) = sentence.as_deref() {
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error(
                    format!(
                        "batch {} in {} failed with {} before its commit landed: {words}",
                        *seq,
                        context.journal.display(),
                        code.word()
                    )
                    .as_str(),
                );
            }
            for (position, (request, stream, arrival)) in fresh.iter().enumerate() {
                stream.send(&ServiceMessage::Failed {
                    id: request.id.clone(),
                    code,
                    cause: None,
                });
                log_answer(
                    &times,
                    request,
                    arrival,
                    position + 1,
                    format!("failed:{}", code.word()).as_str(),
                );
            }
        }
    }
}

/// What a batch tells its requests is controlled in the test module.
#[cfg(test)]
#[path = "service_server_land_group_tests.rs"]
mod tests;

/// What:
///  The locks that keep an earlier held commit of this branch off it,
///  after settling every held commit of this worktree in batch order.
/// Why:
///  A new commit of a branch may never pass an earlier held commit of that branch,
///  and a held commit whose lock is gone lands now so the new batch reads the branch it left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function locksOfAHeldCommitAhead(context, first): PathBuf[] | undefined {
///   const settled = all(context.forTheRepository(first.gitDir, first.repository).git, first.gitDir, Clearing.Proved);
///   for (const [earlier, outcome] of settled) if (outcome.kind === 'waitsForLocks' && earlier.reference === first.reference) return outcome.locks;
/// }
/// ```
fn locks_of_a_held_commit_ahead(
    context: &LandContext,
    first: &CommitRequest,
) -> Option<Vec<std::path::PathBuf>> {
    let named: LandContext =
        context.for_the_repository(first.git_dir.as_path(), first.repository.as_path());
    let (settled, _damaged) = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::all(
        &named.git,
        first.git_dir.as_path(),
        crate::whether_a_settlement_may_clear_a_reference_lock::clearing::Clearing::Proved,
    );
    for (earlier, outcome) in settled {
        if earlier.reference.bytes() != first.reference.bytes() {
            continue;
        }
        if let crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled::WaitsForLocks(locks) = outcome {
            return Some(locks);
        }
    }
    return None;
}
