//! The work the service does after a landing:
//! push,
//! tidy-up and review.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_claim_renewal.rs`:
//!   the renewal that keeps the claims of a shared work directory from looking abandoned while their holder works.
//! - `service_claim_renewal_running.rs`:
//!   the task of a running claim renewal,
//!   its driver for controls,
//!   and its stop.
//! - `service_claim_watch_note_within_a_ceiling.rs`:
//!   the wait a landing gives the note that names its repository to the next service.
//! - `finished_work_records_that_go_in_time.rs`:
//!   the sweep that removes finished work records once the longest reader of each kind is gone.
//! - `failed_work_records_that_say_why_and_go_in_time.rs`:
//!   the sweep that removes failed records nothing can use any more,
//!   and the one line for each kind that failed lately that `doctor` prints.
//! - `service_hold_retry.rs`:
//!   a forwarded index writer started again when the commit service took the index before its Git did.
//! - `service_retry.rs`:
//!   the repositories the service looks at again when a claim another instance holds may have run out.
//! - `service_review.rs`:
//!   the service's handler for a review work item,
//!   bounded by a call deadline and a total budget.
//! - `service_work_acceptable_records_and_claims.rs`:
//!   which records are acceptable work,
//!   and what becomes of the claims this instance holds.
//! - `service_work_branch_is_gone.rs`:
//!   the notice for a push whose branch the person deleted.
//! - `service_work_branch_questions.rs`:
//!   whether a branch exists and the commit it names,
//!   which the service's push asks before it sends anything.
//! - `service_work_drain_claims_by_kind.rs`:
//!   the claimed items of one batch of the drain,
//!   sorted into one list per kind of work.
//! - `service_work_drained_and_replanning.rs`:
//!   what one drain hands back,
//!   and the retry state it works with.
//! - `service_work_given_up_notices.rs`:
//!   the words a person reads when the service gave up on a push or a relink.
//! - `service_work_handlers_and_verdicts.rs`:
//!   one method per kind of work with its awaiting twin.
//! - `service_work_handlers_replanning_and_acceptance.rs`:
//!   the one name a caller uses for all of the files listed before it here.
//! - `service_work_planned_retry.rs`:
//!   the words and the plan of a push that is tried again.
//! - `service_work_push_environment.rs`:
//!   the environment every Git child of a service push receives,
//!   and where its program search list comes from.
//! - `service_work_git_handlers.rs`:
//!   the handlers that run real Git:
//!   the settings a round copies,
//!   the Git one push runs,
//!   and the review a landed commit is given.
//! - `service_work_pushes.rs`:
//!   the push of one branch:
//!   the commit it may send,
//!   the records that hold it back,
//!   and the words each answer comes to.
//! - `service_work_storage_step_awaited.rs`:
//!   how one storage step of a drain runs as a job of the blocking pool,
//!   and the words a step that got no place is refused with.
//! - `service_work_storage_awaited.rs`:
//!   the storage steps of one drain that leave a push's record for the person,
//!   each a job of the blocking pool awaited by a task.
//! - `service_work_drain_look_again.rs`:
//!   when the caller of one drain of a work directory must look at it again.
//! - `service_work_the_line_of_a_try.rs`:
//!   the journal line of one try of a push the retry plan made.
//! - `service_work_drains_awaiting_the_due_push_retries.rs`:
//!   the pushes a round runs again because their retry is due,
//!   and the programs a record's end gives up.
//! - `service_work_storage_claims_awaited.rs`:
//!   the storage steps that touch the queue's own records,
//!   from the claim of a directory to the claims another instance let run out.
//! - `service_work_drain_housekeeping_and_upkeep.rs`:
//!   the housekeeping one round of the drain may start,
//!   the upkeep it runs on the items it holds,
//!   and what it leaves for a later round.
//! - `service_work_settling_a_verdict.rs`:
//!   what a drained push's verdict does to its records,
//!   its retry plan and the person.
//! - `service_work_settling_with_words.rs`:
//!   how one item whose kind answers with words is settled,
//!   with the line the person reads for it.
//! - `service_work_drain_landed_sweeps.rs`:
//!   the drain's step that runs the landed sweeps a merge handed over.
//! - `service_work_landed_sweep.rs`:
//!   the service's own run of one landed sweep and the notices it records.
//! - `service_work_unreachable_repository_plans.rs`:     
//!   the plans of a repository that is gone or cannot be reached.
//! - `service_work_looks_beside_the_drain.rs`:
//!   the two looks that run beside the repository's other work:
//!   the set-aside clones and the unfinished adds.
//! - `what_counts_as_a_copied_function.rs`:
//!   the two limits shared by the copy check and the functions index:
//!   the smallest counted function body and the left-out `doc/` folder.
//! - `service_work_functions_index_files.rs`:
//!   the reading and publishing half of the functions index of main:
//!   which paths count,
//!   the main commit and the changed records,
//!   the scanner pass over the blobs,
//!   and the one-rename publish.
//! - `service_work_functions_index.rs`:
//!   the repository's one index of the functions on `main`,
//!   built anew or brought forward over the files that differ from the commit it names.
//! - `service_work_maintenance.rs`:
//!   the automatic upkeep a landed commit runs:
//!   Git's maintenance in a repository that may be shallow,
//!   the kept references pruned and the removal plans passed,
//!   the functions index brought up to date,
//!   and the looks started beside the drain.
//! - `service_work_worktree_upkeep.rs`:
//!   the worktree work a landed commit leaves:
//!   trash,
//!   Cargo build directories,
//!   and a removal's subvolume.
//! - `the_memory_one_round_keeps.rs`:
//!   the bytes one repository's drain holds at its peak,
//!   and the measurement those bytes are rounded up from.
//! - `service_work_items_side_by_side.rs`:
//!   which items of one batch of that drain run at once and how many of them.
//! - `service_work_drain_waves_of_one_kind.rs`:
//!   the bodies a wave of one kind asks of its handler,
//!   and the line one answer that is done writes.
//! - `service_work_drain_deletes_subvolumes.rs`:
//!   the drain's step that deletes the subvolumes a removal handed over
//!   and runs the landed sweeps.
//! - `service_work_drain_pushes_of_each_branch.rs`:
//!   the push step of one round:
//!   the pushes grouped by branch,
//!   the branches run beside each other,
//!   and each settled as its own answer comes.
//! - `service_work_drain_housekeeping_may_start.rs`:
//!   the round's housekeeping bound carried as a named type.
//! - `service_work_drain_what_a_look_left.rs`:
//!   what one look left waiting,
//!   its kind order and the housekeeping it names still pending.
//! - `service_work_drain_frees_space.rs`:
//!   the round's subvolume deletes,
//!   landed sweeps and trashes.
//! - `service_work_drain_pending_claims.rs`:
//!   drains the pending items of one work directory.
//! - `service_work_drains_awaiting.rs`:
//!   the drains of one directory and of a common directory,
//!   awaited by a task of the runtime.
//! - `service_round.rs`:
//!   the drain of several repositories of one round,
//!   side by side and without a lock.
//! - `service_work.rs`:
//!   the service's consumer of after-commit push and upkeep work.
//! - `service_work_run_round.rs`:
//!   runs one round of the service's work over several directories.
//! - `service_work_slow_lane_waited.rs`:
//!   the lane of the work a person waits for,
//!   whose every wake starts a look of its own.
//! - `service_work_slow_lane.rs`:
//!   the service's work that can take minutes:
//!   a lane of its own,
//!   beside the round that serves the person's pushes.
//! - `service_sweeping_lock_holder_records_beside_it.rs`:
//!   the task of a serving service that sweeps the whole folder of lock-holder records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // after_commit_work_of_the_service/index.ts: one `export * from './file'` per module below.
//! ```
/// The repositories the service looks at again when a claim another instance holds may have run out.
pub mod service_retry;

/// The wait a landing gives the note that names its repository to the next service.
pub mod service_claim_watch_note_within_a_ceiling;

/// The sweep that removes finished work records once no reader of their kind needs them.
pub mod finished_work_records_that_go_in_time;

/// The sweep that removes failed work records nothing can use any more,
/// and the one line for each kind that failed lately that `doctor` prints.
pub mod failed_work_records_that_say_why_and_go_in_time;

/// The words and the names the index lock uses:
/// the path of a lock,
/// how often a holder's line is repeated,
/// what the wait tells the clients,
/// why a wait gave up,
/// and the code a storage error stands for.
/// The bytes one repository's drain holds at its peak.
pub mod the_memory_one_round_keeps;

/// A forwarded index writer started again when the commit service took the index before its Git did.
pub mod service_hold_retry;

/// The renewal that keeps the claims of a shared work directory from looking abandoned while their holder works.
pub mod service_claim_renewal;

/// The task of a running claim renewal,
/// its driver for controls,
/// and its stop.
pub mod service_claim_renewal_running;

/// The service's consumer of after-commit push and upkeep work.
pub mod service_work;

/// The handlers that run real Git:
/// the settings a round copies,
/// the Git one push runs,
/// and the review a landed commit is given.
pub mod service_work_git_handlers;

/// The push of one branch:
/// the commit it may send,
/// the records that hold it back,
/// and the words each answer comes to.
pub mod service_work_pushes;

/// The two limits shared by the copy check and the functions index:
/// the smallest counted function body and the left-out `doc/` folder.
pub(crate) mod what_counts_as_a_copied_function;

/// The reading and publishing half of the functions index of main.
pub(crate) mod service_work_functions_index_files;

/// The repository's one index of the functions on `main`,
/// built anew or brought forward over the files that differ from the commit it names.
pub(crate) mod service_work_functions_index;

/// The automatic upkeep a landed commit runs:
/// Git's maintenance in a repository that may be shallow,
/// the kept references pruned and the removal plans passed,
/// the functions index brought up to date,
/// and the looks started beside the drain.
mod service_work_maintenance;

/// The worktree work a landed commit leaves:
/// trash,
/// Cargo build directories,
/// and a removal's subvolume.
pub mod service_work_worktree_upkeep;

/// The service's run of one landed sweep a merge handed over,
/// and the notices it records for what was removed and what was left.
pub mod service_work_landed_sweep;

/// The drain's step that runs the landed sweeps a merge handed over.
pub mod service_work_drain_landed_sweeps;

/// The notice for a push whose branch the person deleted.
pub mod service_work_branch_is_gone;

/// Whether a branch exists and the commit it names,
/// which the service's push asks before it sends anything.
pub mod service_work_branch_questions;

/// What a handler came to,
/// and what runs each kind of work.
pub mod service_work_handlers_and_verdicts;

/// The work directory,
/// which records are acceptable work,
/// and what becomes of the claims this instance holds.
pub mod service_work_acceptable_records_and_claims;

/// The words a person reads when the service gave up on a push or a relink.
pub mod service_work_given_up_notices;

/// What one drain hands back,
/// and the retry state it works with.
pub mod service_work_drained_and_replanning;

/// The words and the plan of a push that is tried again.
pub mod service_work_planned_retry;

/// The plans of a repository that is gone or cannot be reached.
pub mod service_work_unreachable_repository_plans;

/// The one name a caller uses for the files listed before it here:
/// the kinds,
/// handlers,
/// acceptance rules,
/// settling and replanning of the service's work.
pub mod service_work_handlers_replanning_and_acceptance;

/// The bodies a wave of one kind asks of its handler,
/// and the line one answer that is done writes.
pub mod service_work_drain_waves_of_one_kind;

/// The push step of one round:
/// the pushes grouped by branch,
/// the branches run beside each other,
/// and each settled as its own answer comes.
pub mod service_work_drain_pushes_of_each_branch;

/// The claimed items of one batch of the drain,
/// sorted into one list per kind of work.
pub mod service_work_drain_claims_by_kind;

/// The housekeeping one round of the drain may start,
/// the upkeep it runs on the items it holds,
/// and what it leaves for a later round.
pub mod service_work_drain_housekeeping_and_upkeep;

/// When the caller of one drain of a work directory must look at it again.
pub mod service_work_drain_look_again;

/// The round's housekeeping bound carried as a named type.
pub mod service_work_drain_housekeeping_may_start;

/// What one look left waiting,
/// its kind order and the housekeeping it names still pending.
pub mod service_work_drain_what_a_look_left;

/// The round's subvolume deletes,
/// landed sweeps and trashes.
pub mod service_work_drain_frees_space;

/// Drains the pending items of one work directory.
pub mod service_work_drain_pending_claims;

/// Which items of one batch of that drain run at once and how many of them.
pub mod service_work_items_side_by_side;

/// The drain's step that deletes the subvolumes a removal handed over.
pub mod service_work_drain_deletes_subvolumes;

/// What a drained push's verdict does to its records,
/// its retry plan and the person.
pub mod service_work_settling_a_verdict;

/// The environment every Git child of a service push receives,
/// and where its program search list comes from.
pub mod service_work_push_environment;

/// How one item whose kind answers with words is settled,
/// with the line the person reads for it.
pub mod service_work_settling_with_words;

/// How one storage step of a drain runs as a job of the blocking pool,
/// and the words a step that got no place is refused with.
pub mod service_work_storage_step_awaited;

/// The storage steps that touch the queue's own records,
/// from the claim of a directory to the claims another instance let run out.
pub mod service_work_storage_claims_awaited;

/// The storage steps of one drain that leave a push's record for the person,
/// each a job of the blocking pool awaited by a task.
pub mod service_work_storage_awaited;

/// The drains of one directory and of a common directory,
/// awaited by a task of the runtime.
/// The pushes a round runs again because their retry is due,
/// and the programs a record's end gives up.
pub mod service_work_drains_awaiting_the_due_push_retries;

/// The journal line of one try of a push the retry plan made.
mod service_work_the_line_of_a_try;

pub mod service_work_drains_awaiting;

/// The lane of the work a person waits for,
/// whose every wake starts a look of its own.
pub mod service_work_slow_lane_waited;

/// The service's work that can take minutes:
/// a lane of its own,
/// beside the round that serves the person's pushes.
pub mod service_work_slow_lane;

/// Runs one round of the service's work over several directories.
pub mod service_work_run_round;

/// The drain of several repositories of one round,
/// side by side and without a lock.
pub mod service_round;

/// The service's handler for a review work item,
/// bounded by a call deadline and a total budget.
pub mod service_review;

/// The task of a serving service that sweeps the whole folder of lock-holder records.
pub(crate) mod service_sweeping_lock_holder_records_beside_it;

/// The two looks that run beside the repository's other work:
/// the look through the set-aside clones and the tries at unfinished adds.
pub mod service_work_looks_beside_the_drain;
