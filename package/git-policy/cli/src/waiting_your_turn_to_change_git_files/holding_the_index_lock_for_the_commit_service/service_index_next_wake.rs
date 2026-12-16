//! What:
//!  How long one wait for a held index lock blocks before it looks again,
//!  and the record of the spans it chose on the calling thread.
//! Why:
//!  The wait blocks on an inotify watch set before the first attempt,
//!  so the only timer it has is the repetition of the holder's line,
//!  and where no watch can be set a poll pace;
//!  the span is the smaller of the time to that repetition and the time to the ceiling,
//!  so a wait never sleeps past the end of its own ceiling:
//!  `service_index_attempts.rs` asks for that span,
//!  and `service_index_watch.rs` holds the poll pace it falls back on.
//!  A control that says how soon a wait looks again cannot read the clock:
//!  a thread the scheduler holds makes a wait that asked for the poll pace look slow,
//!  and one held just after a sleep makes a wait that asked for the notice interval look quick,
//!  so the chosen span is the event,
//!  and it is kept per thread because a run of `cargo test` is many tests as threads of one process.
//!  The file was split from the attempts' own file when the one walk of the process table a look makes
//!  put that file over the repository linter's `rust/max-lines`
//!  (`AGENTS.md` rule `MXL`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function untilNextWake(toNoticeMs, toCeilingMs, watched): number { const wake = Math.min(toNoticeMs, watched ? toCeilingMs : Math.min(POLL_PAUSE_MS, toCeilingMs)); const chosen = Math.max(wake, 1); noteTheWaitChosen(chosen); return chosen; }
//! ```

/// The poll pace a wait keeps where no watch can be set,
///  re-exported so this file names it here.
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::watching_the_lock_folder::POLL_PAUSE;
/// The cell that holds this thread's chosen spans,
///  which only a build for the controls has.
#[cfg(test)]
use std::cell::RefCell;
/// A span of time,
///  which is all this file hands back.
use std::time::Duration;

// What:
//  The waits `until_next_wake` chose on this thread,
//  in the order they were chosen,
//  and which nothing in the release executable reads.
// Why:
//   A control reads the span a wait chose rather than the clock it took,
//  because the clock says what the host did and the span says what the code asked for.
// Gotcha:
//  These lines are a plain comment and not a doc comment,
//  because rustdoc documents nothing above a macro call and the compiler warns about the attempt.
//
// In TS you'd write (pseudocode):
// ```ts
// const waitsChosenOnThisThread: number[] = [];
// ```
#[cfg(test)]
std::thread_local! {
    /// The waits `until_next_wake` chose on this thread,
    /// in the order they were chosen.
    static WAITS_CHOSEN: RefCell<Vec<Duration>> = const { RefCell::new(Vec::new()) };
}

/// What:
///  The waits `until_next_wake` has chosen on the calling thread since `forget_waits_chosen`,
///  which nothing in the release executable has.
/// Why:
///   A control that says how soon a wait looks again reads the spans the wait asked for,
///  and it starts its own reading from an empty list so another control's spans are not counted here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitsChosenByThisThread(): number[];
/// ```
#[cfg(test)]
pub(crate) fn waits_chosen_by_this_thread() -> Vec<Duration> {
    return WAITS_CHOSEN.with(|chosen: &RefCell<Vec<Duration>>| {
        return chosen.borrow().clone();
    });
}

/// What:
///  Forget the waits chosen on the calling thread so far,
///  with nothing in the release executable.
/// Why:
///   The record is one list of the whole thread,
///  and a control that counts spans reads only the ones its own wait chose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forgetWaitsChosen(): void { waitsChosenOnThisThread.length = 0; }
/// ```
#[cfg(test)]
pub(crate) fn forget_waits_chosen() {
    WAITS_CHOSEN.with(|chosen: &RefCell<Vec<Duration>>| chosen.borrow_mut().clear());
}

/// What:
///  Note for the controls the wait `wake` is about to be taken,
///  with nothing in the release executable.
/// Why:
///   The choices are the wait's own reading of the host,
///  and a control of them reads what the wait asked for rather than what it got.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteTheWaitChosen(wakeMs: number): void { waitsChosenOnThisThread.push(wakeMs); }
/// ```
#[cfg(test)]
fn note_the_wait_chosen(wake: Duration) {
    WAITS_CHOSEN.with(|chosen: &RefCell<Vec<Duration>>| chosen.borrow_mut().push(wake));
}

/// What:
///  How long the wait blocks before it looks again:
///  the time to the next repetition of the holder's line,
///  and where no watch can be set no longer than the poll pause,
///  and never longer than the time left to the ceiling.
/// Why:
///   The wait has no timer but the repetition of the holder's line and the poll pace,
///  so this span is the whole of its pacing,
///  and a span that slept past the ceiling would make a commit wait longer than it was told.
///  The floor of one millisecond keeps a span the clock has already closed from becoming a spin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function untilNextWake(toNoticeMs, toCeilingMs, watched) { const wake = Math.min(toNoticeMs, watched ? toCeilingMs : Math.min(POLL_PAUSE_MS, toCeilingMs)); return Math.max(wake, 1); }
/// ```
pub(crate) fn until_next_wake(
    to_notice: Duration,
    to_ceiling: Duration,
    watched: bool,
) -> Duration {
    // What: the span the wait asked for, before the floor below is applied.
    // Why: the next repetition and the ceiling are both deadlines the wait must not sleep past.
    let wake: Duration = if watched {
        to_notice.min(to_ceiling)
    } else {
        to_notice.min(POLL_PAUSE).min(to_ceiling)
    };
    // What: the same span, floored at one millisecond.
    // Why: a deadline already passed would otherwise ask for no wait at all, and the loop would spin.
    let chosen: Duration = wake.max(Duration::from_millis(1));
    #[cfg(test)]
    note_the_wait_chosen(chosen);
    // What: the span the wait blocks for.
    // Why: the caller takes it to its watch, or to its sleep where no watch can be set.
    return chosen;
}
