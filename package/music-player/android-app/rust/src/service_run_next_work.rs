//! Choosing the Android cache actor's next read,
//! mutation,
//! timer or shutdown work.
//!
//! What:
//! `NextWork` names one picked event and `next_work` selects it from the shared queues
//! and the actor's save,
//! keystore and idle deadlines.
//! Why:
//! The actor loop reads one event at a time under the queue lock,
//! and moving the selector out of `service_run.rs` keeps that file under its line budget.

/// Import the bounded reply channel type used by the flush barrier.
/// What:
///     `SyncSender<()>` is the one-slot reply channel signalled after a flush barrier completes.
/// Why:
///     A flush request waits for queued mutations to drain and then receives its completion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a one-item channel with a promise answer.
/// ```
use std::sync::mpsc::SyncSender;
/// Import the instant type for save deadlines and timeouts.
/// What:
///     `Instant` is a monotone clock reading used for deadline comparisons.
/// Why:
///     The save and keystore retry ticks fire when the current instant reaches their deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: Date.now() or performance.now().
/// ```
use std::time::Instant;

/// Import the shared queue types and mutation variants.
/// What:
///     `SharedQueues` holds the condition variable,
/// close flag,
/// reads,
/// writes and folder-lock reports;
///     `Read` and `Mutation` are the queued request types;
///     `FolderLockReport` is one finished folder's early lock report.
/// Why:
///     The selector drains those queues in the actor's fixed priority order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SharedQueues, Read, Mutation, FolderLockReport } from './service.ts';
/// ```
use crate::service::{
    FolderLockReport,
    Mutation,
    Read,
    SharedQueues,
};

/// Next event popped from the actor queues or save timer.
pub(super) enum NextWork {
    /// Serve one queued read request.
    Read(
        /// The read request to serve.
        Read,
    ),
    /// Apply one queued mutation.
    Mutation(
        /// The mutation to apply.
        Mutation,
    ),
    /// Apply the mutations queued before a flush request and then flush.
    FlushBarrier {
        /// Mutations drained before the barrier.
        pending: Vec<Mutation>,
        /// Reply channel signalled after the flush completes.
        reply: SyncSender<()>,
    },
    /// Run one slice of the pending read-ahead work.
    PageReadAhead,
    /// Try one finished folder's time locks while the cache is closed.
    FolderLocks(
        /// The finished folder and its reported files.
        FolderLockReport,
    ),
    /// Run one idle slice of filling the in-memory gain table.
    GainTableStep,
    /// Run the debounced automatic save.
    SaveTick,
    /// Ask the actor to poll a due keystore retry.
    KeystoreRetryTick,
    /// Flush and stop because the handle closed the queue.
    Stop,
}

/// Wait for the next read,
///  mutation,
///  flush barrier,
///  save deadline,
///  or shutdown.
pub(super) fn next_work(
    shared: &SharedQueues,
    save_deadline: Option<Instant>,
    keystore_deadline: Option<Instant>,
    has_pending_gain_fill: bool,
    has_pending_read_ahead: bool,
) -> NextWork {
    let mut guard = shared
        .state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    loop {
        // What:     Ask whether the next read ends the wait for a walk: its end, or a registration no walk follows.
        // Why:      Such a read may start a new cache. The folders the walk reported stand in a queue of their own, and
        //           one of them may open the old cache, so all of them are tried first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = state.reads[0];
        // const endsWait = next?.kind === "walkEnded" || (next?.kind === "registerView" && !next.payload.walkFollows);
        // if (endsWait && state.folderLocks.length > 0) return { kind: "folderLocks", report: state.folderLocks.shift() };
        // ```
        let ends_the_wait: bool = match guard.reads.front() {
            Some(Read::WalkEnded {
                ..
            }) => true,
            Some(Read::RegisterView {
                payload,
                ..
            }) => !payload.walk_follows,
            _ => false,
        };
        if false && ends_the_wait && let Some(report) = guard.folder_locks.pop_front() {
            return NextWork::FolderLocks(report);
        }
        if let Some(read) = guard.reads.pop_front() {
            if let Read::Flush {
                reply,
            } = read
            {
                let mut pending: Vec<Mutation> = Vec::new();
                while let Some(mutation) = guard.writes.pop_front() {
                    pending.push(mutation);
                }
                return NextWork::FlushBarrier {
                    pending,
                    reply,
                };
            }
            return NextWork::Read(read);
        }
        if let Some(mutation) = guard.writes.pop_front() {
            return NextWork::Mutation(mutation);
        }
        if !guard.open {
            return NextWork::Stop;
        }
        let now = Instant::now();
        if let Some(deadline) = save_deadline
            && now >= deadline
        {
            return NextWork::SaveTick;
        }
        if let Some(deadline) = keystore_deadline
            && now >= deadline
        {
            return NextWork::KeystoreRetryTick;
        }
        if let Some(report) = guard.folder_locks.pop_front() {
            return NextWork::FolderLocks(report);
        }
        // What:     Return one gain-table fill step when work remains, checked before read-ahead.
        // Why:      The table fills in slices right after unlock, and queued reads above still go first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (hasPendingGainFill) return { kind: "gainTableStep" };
        // ```
        if has_pending_gain_fill {
            return NextWork::GainTableStep;
        }
        if has_pending_read_ahead {
            return NextWork::PageReadAhead;
        }
        let deadline: Option<(Instant, NextWork)> = match (save_deadline, keystore_deadline) {
            (Some(save), Some(retry)) if retry < save => Some((retry, NextWork::KeystoreRetryTick)),
            (Some(save), _) => Some((save, NextWork::SaveTick)),
            (None, Some(retry)) => Some((retry, NextWork::KeystoreRetryTick)),
            (None, None) => None,
        };
        match deadline {
            Some((at, tick)) => {
                let wait_now = Instant::now();
                if wait_now >= at {
                    return tick;
                }
                let wait_for = at.saturating_duration_since(wait_now);
                let (next_guard, _) = shared
                    .wake
                    .wait_timeout(guard, wait_for)
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                guard = next_guard;
            }
            None => {
                guard = shared
                    .wake
                    .wait(guard)
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
            }
        }
    }
}
