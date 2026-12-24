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
    loop {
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
        return Ok(finish_the_attempt(&mut the, built, held, &refreshed));
    }
}
