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
//! a task that was spawned without one)
//! nothing is remembered and every read answers its default,
//! which is what a thread-local gave a thread that never began a landing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const landing = new AsyncLocalStorage<LandingState>();
//! await landing.run(new LandingState(), () => landTheBatch());
//! ```

/// The state a read outside a landing is given,
/// which only a control asks for.
#[cfg(test)]
use crate::transaction::transaction_journal::state_of_no_landing;
/// The state a landing carries,
/// its reader and the task that carries it.
use crate::transaction::transaction_journal::{
    LANDING,
    LandingState,
    on_the_landing_state,
};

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
        return crate::foundation::current_step_record::with_the_next_write_named(body);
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
        return crate::foundation::current_step_record::with_the_next_write_named_with(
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
        crate::foundation::current_step_record::with_the_next_write_named_awaiting(future);
    return LANDING.scope(LandingState::new(), inside_the_record).await;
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
