//! What:
//!  The removal of the markers a service made ahead,
//!  done by a thread the stop starts,
//!  and asked for once the work in flight has settled,
//!  with a bound on the wait for its answer.
//! Why:
//!  The sweep is the only step between the line that says the service ends and the raise of the signal that ends it
//!  that can wait on another thread or in the kernel:
//!  it takes the step a prestage making holds across a file's creation and its write
//!  (`service_index_prestage.rs`),
//!  and it makes up to `MARKERS_MADE_AHEAD` removals.
//!  A thread that does not answer for the grace the last-resort alarm leaves
//!  ended the service through that alarm instead of its own shutdown,
//!  which the release gate met on 2026-11-15
//!  (`a_stop_during_a_hung_branch_write_ends_the_service_within_the_bound_and_keeps_the_commit_on_its_side_ref`).
//!  The thread is started when the stop is told,
//!  a settle bound before the line:
//!  a thread started where the sweep is asked for would put its own start
//!  (a stack to map,
//!  which can wait in the kernel while a container reclaims its memory) inside the grace the alarm leaves,
//!  and that is a step after the line that no ceiling of this module bounds.
//!  The answer is awaited as a future of the runtime,
//!  not waited for on a worker,
//!  so a sweep that does not answer holds no task that would end its wait.
//!  A sweep that gives no answer within the bound is left behind:
//!  it ends with the process,
//!  and what it did not reach is the next acquisition's to remove,
//!  which the shutdown's own line says (`service_server_shutdown_after_a_stop.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sweep = startTheSweepAtTheStop(); // the thread waits for one ask
//! // … the work in flight settles …
//! if (await sweep.ask(SWEEP_CEILING) !== 'completely') sayWhichRemovalWasLeft();
//! ```
//!
//! Limits:
//!  A marker the sweep does not reach stays in the Git directory under a staging name that no Git command reads,
//!  and the next acquisition of that index removes it
//!  (`SPEC.md`,
//!  "Removing the lock and what is made durable").

use std::sync::mpsc::{
    Receiver,
    Sender,
    channel,
};
use std::time::Duration;
use tokio::sync::oneshot;

/// The thread name the sweep carries in a process listing,
/// so a sweep a stop left behind is recognisable there.
const SWEEP_THREAD_NAME: &str = "cli-git-stop-sweep";

/// How the removal of the markers ended for the stop that asked for it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Swept {
    /// The thread removed the markers the service had made ahead.
    Completely,
    /// The thread had not answered at the bound,
    /// so the markers it did not reach are left where they are.
    AtTheBound,
    /// No thread could be started for the sweep,
    /// so nothing was removed.
    NoThread,
}

/// What:
///  The thread a stop's sweep runs on,
///  and the two messages of its one hand-over.
/// Why:
///   The thread is started at the stop and asked at the end,
/// so nothing about starting it stands between the service's own line and its end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheSweepOfMarkersAtTheStop { async ask(ceiling): 'completely' | 'at the bound' | 'no thread' }
/// ```
pub(crate) struct TheSweepOfMarkersAtTheStop {
    /// The message that asks for the sweep.
    ask: Sender<()>,
    /// The message that says the sweep is done,
    /// awaited as a future so no worker of the runtime waits on it.
    done: Option<oneshot::Receiver<()>>,
    /// Whether a thread was started:
    /// a system that refused one has nothing to ask,
    /// and no marker is removed.
    started: bool,
}

impl TheSweepOfMarkersAtTheStop {
    /// What:
    ///  Asks the thread to remove the markers made ahead,
    ///  and waits for its answer no longer than `ceiling`.
    /// Why:
    ///   The stop may not wait on the sweep for ever,
    /// and a sweep the system refused must be told apart from one that did not answer in time:
    /// the first removed nothing at all and the second may have removed some of it,
    /// which is what the line the stop writes then says.
    /// The wait is a timer of the runtime over a channel's future,
    /// so the task that ends it is not the worker that would be held by a blocking receive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await sweep.ask(SWEEP_CEILING)
    /// ```
    ///
    /// @param ceiling - the longest the stop waits for the answer
    ///
    /// @returns whether the sweep finished,
    /// gave no answer at the bound,
    /// or never ran
    ///
    /// @example
    /// ```ts
    /// sweep.ask(SWEEP_CEILING);
    /// ```
    pub(crate) async fn ask(
        &mut self,
        ceiling: Duration,
    ) -> Swept {
        if !self.started {
            return Swept::NoThread;
        }
        if self.ask.send(()).is_err() {
            // The thread is gone before it was asked, which is the same answer as a system that refused it.
            return Swept::NoThread;
        }
        let Some(done): Option<oneshot::Receiver<()>> = self.done.take() else {
            return Swept::NoThread;
        };
        return match tokio::time::timeout(ceiling, done).await {
            Ok(Ok(())) => Swept::Completely,
            // The thread ended without answering, which tells the stop nothing it can act on.
            Ok(Err(_answered_nothing)) => Swept::AtTheBound,
            Err(_elapsed) => Swept::AtTheBound,
        };
    }
}

/// What:
///  Starts the thread that will remove the markers made ahead when the stop asks,
///  and gives back the two ends of that one hand-over.
/// Why:
///   The thread must exist before the grace begins,
/// and a system that refuses one is answered as such rather than made to fail the stop:
/// the markers are then left for the next acquisition,
/// which the shutdown says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [ask, done] = startTheThread() // the body waits for ask, then removes, then answers
/// ```
///
/// @returns the thread's two ends,
/// and whether there is a thread at all
///
/// @example
/// ```ts
/// const sweep = start_the_sweep_at_the_stop();
/// ```
pub(crate) fn start_the_sweep_at_the_stop() -> TheSweepOfMarkersAtTheStop {
    return start_the_sweep_with(crate::service_index_prestage::remove_the_file_made_ahead);
}

/// `start_the_sweep_at_the_stop` with the removal given,
/// which a control replaces with a body that answers at once or never answers.
fn start_the_sweep_with<Remove>(remove: Remove) -> TheSweepOfMarkersAtTheStop
where
    Remove: FnOnce() + Send + 'static,
{
    let (ask, asked): (Sender<()>, Receiver<()>) = channel();
    let (answered, done): (oneshot::Sender<()>, oneshot::Receiver<()>) = oneshot::channel();
    let spawned = crate::the_room_a_thread_start_needs::start_a_thread(
        crate::the_room_a_thread_start_needs::AThreadToStart {
            name: Some(SWEEP_THREAD_NAME),
            what: "sweep the markers at the stop",
        },
        move || {
            // A service whose stop never asks for the sweep leaves this thread waiting here until the process ends,
            //  and nothing else waits for it.
            if asked.recv().is_err() {
                return;
            }
            remove();
            // A caller that stopped waiting is gone with its receiver, and the answer goes with the send.
            let _answered: Result<(), ()> = answered.send(());
        },
    );
    return TheSweepOfMarkersAtTheStop {
        ask,
        done: Some(done),
        started: spawned.is_ok(),
    };
}

/// A sweep with no thread of its own,
/// so a control reads what the stop says for a system that refused one.
#[cfg(test)]
fn a_sweep_that_was_never_started() -> TheSweepOfMarkersAtTheStop {
    let (ask, _asked): (Sender<()>, Receiver<()>) = channel();
    let (_answered, done): (oneshot::Sender<()>, oneshot::Receiver<()>) = oneshot::channel();
    return TheSweepOfMarkersAtTheStop {
        ask,
        done: Some(done),
        started: false,
    };
}

/// The two ends of the hand-over are a control in the test module.
#[cfg(test)]
#[path = "service_sweep_of_the_markers_at_the_stop_tests.rs"]
mod tests;
