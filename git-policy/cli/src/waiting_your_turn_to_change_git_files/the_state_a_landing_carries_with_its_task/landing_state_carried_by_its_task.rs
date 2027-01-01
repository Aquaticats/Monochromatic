//! What:
//!  The state one landing keeps while it runs,
//! carried by the task (or the one thread,
//! in the synchronous service loop) that runs the landing,
//! never by the thread the code happens to be on.
//! Why:
//!  The owner chose "Rewrite per-thread state" (`doc/planning/git-policy-cli-full-tokio.md`,
//! "The owner's answers at 2026-11-07",
//! choice 4):
//! each `thread_local!` of the service's landing becomes a value that travels with its task,
//! because on a multi-thread runtime a task changes worker thread at every `.await`
//! and a thread-local then reads another worker's copy,
//! while two tasks that interleave on one thread would overwrite one operation's state with another's.
//! One owner per piece of state,
//! no lock:
//! the values are `Cell`s and `RefCell`s that only the task that owns the scope touches,
//! and a `RefCell` is `Send`,
//! so a task that holds them can move between workers.
//! Outside a scope (the wrapper's own commands,
//! the service's other threads,
//! a task that was spawned without one) nothing is remembered and every read answers its default,
//! which is what a thread-local gave a thread that never began a landing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const landing = new AsyncLocalStorage<LandingState>();
//! await landing.run(new LandingState(), () => landTheBatch());
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_durable_syncs::SyncFigure;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::making_a_commits_records_reach_the_disk_in_the_background::service_durable_the_background_sync_thread::Pending;
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_prestage_the_markers_made_ahead::Slot;
use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::LockMetadata;
use std::cell::{
    Cell,
    RefCell,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

tokio::task_local! {
    /// The state of the landing the current task (or the scoped synchronous call) runs.
    static LANDING: LandingState;
}

/// The lock that outlasted a wait,
/// and how long that wait was.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Refused {
    /// Device,
    /// inode and change time of the lock file.
    pub(crate) identity: LockMetadata,
    /// How long the commits that waited for this file waited in all.
    pub(crate) waited: Duration,
}

/// What one landing remembers,
/// each item named for the module that owns its meaning.
pub struct LandingState {
    /// The sentence of the last Git step this landing ended at its ceiling (`service_land_git_steps_and_import_stream.rs`).
    pub(crate) ceiling_step: RefCell<Option<String>>,
    /// The tip a batch built whose own side reference did not keep it,
    /// and why,
    /// so the landing that answers the batch keeps it and tells the person where
    /// (`service_land_git_steps_and_import_stream.rs`,
    /// `keep_what_a_side_reference_write_left`).
    pub(crate) unproven_side_ref_tip: RefCell<Option<(String, String)>>,
    /// Why the write of this batch's own scratch reference was not proven,
    /// for the batch that lands without it
    /// (`service_land_without_its_scratch_reference.rs`).
    pub(crate) without_its_scratch_reference: RefCell<Option<String>>,
    /// The claims this landing placed that could not be read back,
    /// with the marker text each was written from
    /// (`service_index_claim.rs`).
    pub(crate) abandoned_claims: RefCell<Vec<(PathBuf, String)>>,
    /// The lock this landing last gave up on (`service_index_refused_lock.rs`).
    pub(crate) refused_lock: RefCell<Option<Refused>>,
    /// How many locks this landing's holders could not settle (`service_index_ownership.rs`).
    pub(crate) unsettled_locks: Cell<usize>,
    /// How many name comparisons the proofs of this landing made (`service_built_checks.rs`),
    /// counted by controls only.
    #[cfg(test)]
    pub(crate) name_steps: Cell<u64>,
    /// The markers made ahead for the next batches (`service_index_prestage.rs`):
    /// the one the next landing takes and the one after it.
    pub(crate) prestaged_markers: RefCell<Vec<Slot>>,
    /// Whether this landing queues its syncs (`true`) or makes them where it asks (`false`) (`service_durable.rs`).
    pub(crate) deferring_syncs: Cell<bool>,
    /// Whether the index this landing writes is flushed before it is installed.
    pub(crate) index_hardened: Cell<bool>,
    /// The syncs this landing has queued so far.
    pub(crate) queued_syncs: RefCell<Vec<Pending>>,
    /// Every sync this landing made or handed to the background so far,
    /// in the order it asked for them (`service_durable.rs`).
    pub(crate) syncs: RefCell<Vec<SyncFigure>>,
    /// The bytes of each commit this landing already asked Git for,
    /// by commit name,
    /// so one commit read for its objects and again for its reflog row costs one Git start
    /// (`service_object_questions_left_to_git.rs`).
    /// It holds one landing's reads at a time:
    /// the landing begins with `forget_the_commits_read_by_an_earlier_landing`,
    /// because this state belongs to the service's whole loop
    /// (`service_land.rs`,
    /// `land_batch_timed`).
    commits_read: RefCell<HashMap<String, Vec<u8>>>,
}

impl LandingState {
    /// The state of a landing that has done nothing yet:
    /// nothing remembered,
    /// syncs made where they are asked for,
    /// and the index hardened.
    pub(crate) fn new() -> Self {
        return Self {
            ceiling_step: RefCell::new(None),
            unproven_side_ref_tip: RefCell::new(None),
            without_its_scratch_reference: RefCell::new(None),
            abandoned_claims: RefCell::new(Vec::new()),
            refused_lock: RefCell::new(None),
            unsettled_locks: Cell::new(0),
            #[cfg(test)]
            name_steps: Cell::new(0),
            prestaged_markers: RefCell::new(Vec::new()),
            deferring_syncs: Cell::new(false),
            index_hardened: Cell::new(true),
            queued_syncs: RefCell::new(Vec::new()),
            syncs: RefCell::new(Vec::new()),
            commits_read: RefCell::new(HashMap::new()),
        };
    }
}

/// What:
///  Runs `body` with a fresh landing state that `on_the_landing_state` reaches from inside it,
/// on the calling thread.
/// Why:
///  The synchronous service loop is the one landing today;
/// it enters the scope once and everything it calls on its thread shares the state.
/// A scope inside a scope shadows the outer one,
/// so two operations on one thread never share an item.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// landing.run(new LandingState(), body)
/// ```
pub fn in_a_landing<Output>(body: impl FnOnce() -> Output) -> Output {
    // What: the landing's own state, and the slot the record of a step that is never ended writes into.
    // Why:  both belong to the landing that runs, so one call starts both and no caller can start one without the other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // landing.run(new LandingState(), () => theNextWrite.run(undefined, body));
    // ```
    #[cfg_attr(
        dylint_lib = "monochromatic_lint_closure",
        expect(
            avoidable_closure,
            reason = "`tokio::task::LocalKey::sync_scope` accepts only a callable with no arguments, and this one must carry the caller's body into the record's own scope; see package/git-policy/cli/doc/closure-lint-suppressions.md"
        )
    )]
    let output: Output = LANDING.sync_scope(LandingState::new(), || {
        return crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::with_the_next_write_named(body);
    });
    return output;
}

/// What:
///  `in_a_landing` for a body that is a named function and the state it reads.
/// Why:
///  A closure that captures state is reported by the closure lint unless its callee needs it past the call;
/// `LocalKey::sync_scope` accepts only a callable,
/// so this one function carries the closure
/// (`package/git-policy/cli/doc/closure-lint-suppressions.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// landing.run(new LandingState(), () => body(arguments))
/// ```
pub fn in_a_landing_with<Arguments, Output>(
    arguments: Arguments,
    body: fn(Arguments) -> Output,
) -> Output {
    #[cfg_attr(
        dylint_lib = "monochromatic_lint_closure",
        expect(
            avoidable_closure,
            reason = "`tokio::task::LocalKey::sync_scope` accepts only a callable with no arguments, and it must carry the arguments and the function; see package/git-policy/cli/doc/closure-lint-suppressions.md"
        )
    )]
    let output: Output = LANDING.sync_scope(LandingState::new(), move || {
        return crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::with_the_next_write_named_with(
            arguments, body,
        );
    });
    return output;
}

/// What:
///  Awaits `future` with a fresh landing state that follows the future wherever the runtime moves it.
/// Why:
///  The state belongs to the task,
/// not to the worker thread it runs on at the moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await landing.run(new LandingState(), () => future)
/// ```
pub async fn in_a_landing_task<Output>(
    future: impl std::future::Future<Output = Output>
) -> Output {
    // The record's slot is entered inside the landing's own scope, so one call starts both.
    let inside_the_record =
        crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::with_the_next_write_named_awaiting(future);
    return LANDING.scope(LandingState::new(), inside_the_record).await;
}

/// A state that belongs to no landing:
/// what a read outside a landing is given.
fn state_of_no_landing() -> LandingState {
    return LandingState::new();
}

/// What:
///  Applies `apply` to the state of the landing this code runs in and `arguments`;
/// outside any landing it applies it to a fresh state that is dropped afterwards.
/// Why:
///  A read outside a landing answers the default and a write is not kept:
/// the wrapper's own commands and the service's other threads never began a landing,
/// as a thread that never wrote a thread-local read its initial value.
/// A named function and its arguments,
/// not a closure,
/// because the closure lint asks for that;
/// `LocalKey::try_with` accepts only a callable,
/// so this one function carries the closure
/// (`package/git-policy/cli/doc/closure-lint-suppressions.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// apply(landing.getStore() ?? new LandingState(), arguments)
/// ```
pub fn on_the_landing_state<Arguments, Output>(
    arguments: Arguments,
    apply: fn(&LandingState, Arguments) -> Output,
) -> Output {
    // The arguments wait in an `Option`: whichever of the two paths runs takes them.
    let mut waiting: Option<Arguments> = Some(arguments);
    #[cfg_attr(
        dylint_lib = "monochromatic_lint_closure",
        expect(
            avoidable_closure,
            reason = "`tokio::task::LocalKey::try_with` accepts only a callable taking the value, and it must carry the arguments and the function; see package/git-policy/cli/doc/closure-lint-suppressions.md"
        )
    )]
    let inside: Option<Output> = LANDING
        .try_with(|state| {
            let Some(carried) = waiting.take() else {
                unreachable!("the closure runs once")
            };
            return apply(state, carried);
        })
        .ok();
    return match inside {
        Some(output) => output,
        None => {
            let Some(carried) = waiting.take() else {
                unreachable!("a missed scope never ran the closure")
            };
            apply(&state_of_no_landing(), carried)
        }
    };
}

/// The controls' way to the state of the landing:
/// a closure over it,
/// where the production code passes a named function.
#[cfg(test)]
pub fn with_the_landing_state<Output, Use: FnOnce(&LandingState) -> Output>(
    use_state: Use
) -> Output {
    // The closure waits in an `Option` for whichever of the two paths runs.
    let mut waiting: Option<Use> = Some(use_state);
    let inside: Option<Output> = LANDING
        .try_with(|state| {
            let Some(use_it) = waiting.take() else {
                unreachable!("the closure runs once")
            };
            return use_it(state);
        })
        .ok();
    return match inside {
        Some(output) => output,
        None => {
            let Some(use_it) = waiting.take() else {
                unreachable!("a missed scope never ran the closure")
            };
            use_it(&state_of_no_landing())
        }
    };
}

/// What:
///  The bytes of `name` this landing has already asked Git for,
///  or `None` when it has not asked.
/// Why:
///  A landing reads one commit for the objects a batch lands and again for the reflog row of a one-commit batch;
///  both questions want the same bytes,
///  and Git's answer for a commit does not change between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// landing.commitsRead.get(name)
/// ```
pub(crate) fn commit_bytes_already_read(name: &str) -> Option<Vec<u8>> {
    return on_the_landing_state(name, the_commit_bytes_already_read);
}

/// The read `commit_bytes_already_read` makes.
fn the_commit_bytes_already_read(
    state: &LandingState,
    name: &str,
) -> Option<Vec<u8>> {
    return state.commits_read.borrow().get(name).cloned();
}

/// What:
///  Keeps the bytes of `name` for the rest of this landing.
/// Why:
///  A caller keeps only the bytes of a read Git made:
///  a start that failed answers nothing,
///  and a later question may start Git where that one could not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// landing.commitsRead.set(name, bytes)
/// ```
pub(crate) fn remember_commit_bytes(
    name: &str,
    bytes: &[u8],
) {
    on_the_landing_state((name, bytes), keep_the_commit_bytes);
}

/// The write `remember_commit_bytes` makes.
fn keep_the_commit_bytes(
    state: &LandingState,
    read: (&str, &[u8]),
) {
    let (name, bytes) = read;
    state
        .commits_read
        .borrow_mut()
        .insert(name.to_owned(), bytes.to_vec());
}

/// What:
///  Empty the memory of commits read,
///  so this landing asks Git about a commit an earlier one asked about.
/// Why:
///  The state below belongs to the service's loop,
/// which enters it once,
///  so without this the bytes of a commit outlive the landing that read them.
///  A replace ref added to a commit after a landing read it changes what Git answers for that name,
///  and an amend of that commit then stands on the replaced commit's parents where Git reads none
///  (`service_land.rs`,
///  `land_batch_timed`).
///  Emptying it also bounds what a service holds:
/// one landing's commits,
/// never the run's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// landing.commitsRead.clear()
/// ```
pub(crate) fn forget_the_commits_read_by_an_earlier_landing() {
    return on_the_landing_state((), forget_every_commit_read);
}

/// The write `forget_the_commits_read_by_an_earlier_landing` makes.
fn forget_every_commit_read(
    state: &LandingState,
    _nothing: (),
) {
    state.commits_read.borrow_mut().clear();
}

/// What:
///  Keeps the sentence of a step the system refused,
///  for the line the landing logs before it answers `unavailable`.
/// Why:
///  The steps answer only a failure code,
///  and without the sentence nothing says which step failed or what the system answered.
///  The first sentence stays:
///  what fails after it is the cleanup of the step that failed,
///  and the person reads why the commit was not made.
pub(crate) fn keep_the_words_of_a_failed_step(
    state: &LandingState,
    sentence: String,
) {
    let mut kept: std::cell::RefMut<'_, Option<String>> = state.ceiling_step.borrow_mut();
    if kept.is_none() {
        *kept = Some(sentence);
    }
}

/// Whether the caller runs inside a landing's scope.
pub fn inside_a_landing() -> bool {
    return LANDING.try_with(ignore_the_state).is_ok();
}

/// Does nothing with a landing's state;
/// `inside_a_landing` only asks whether there is one.
fn ignore_the_state(_state: &LandingState) {}

/// The controls of the landing's scope.
#[cfg(test)]
#[path = "landing_state_carried_by_its_task_tests.rs"]
mod tests;
