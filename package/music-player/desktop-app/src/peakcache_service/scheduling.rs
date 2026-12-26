//! Work selection for the peak-cache actor thread.
//!
//! What:
//! Pops queued reads first,
//! then drained writes,
//! then returns a due save or keystore retry tick,
//! then one pending wide-page read-ahead row when the actor is otherwise idle,
//! and finally waits on the work condition until the next save or retry deadline.
//! Why:
//! Keeping the order in one function shows that a newer screen read always runs before the next read-ahead row,
//! and that read ahead never delays a due save or keystore retry.

/// Import the monotonic clock used to compare save and retry deadlines.
use std::time::Instant;

/// Import the test for a request that is served without a store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { passesWhileAsleep } from './queues';
/// ```
use super::queues::passes_while_asleep;
/// Import the queued request and work types owned by the service module.
use super::{
    Read,
    SharedQueues,
    Upsert,
    Write,
};

/// Next event popped from the actor queues,
/// pending read ahead,
/// or save timer.
pub(super) enum NextWork {
    /// Serve one read request ahead of any writes or read ahead.
    Read(
        /// The read request waiting on its reply sender.
        Read,
    ),
    /// Store one drained batch of writes.
    WriteBatch(
        /// The writes gathered from the queue for one commit.
        Vec<Upsert>,
    ),
    /// Start rebuilding locks for one complete scanned unit.
    RelockUnit(
        /// Paths belonging to the scanned unit.
        Vec<std::path::PathBuf>,
    ),
    /// Process one bounded slice of the pending lock rebuild.
    RelockSlice,
    /// Answer once every earlier queued write finished.
    WriteBarrier {
        /// Whether to save before answering.
        save: bool,
        /// One-shot channel signalling that the earlier writes finished.
        reply: std::sync::mpsc::SyncSender<()>,
    },
    #[cfg(test)]
    /// Drain pending writes before flushing for a test barrier.
    FlushBarrier {
        /// Writes drained ahead of the flush.
        pending_writes: Vec<Upsert>,
        /// One-shot channel signalling that the flush finished.
        reply: std::sync::mpsc::SyncSender<()>,
    },
    /// Resolve one planned read-ahead row when the queues are empty.
    ReadAhead,
    /// Look up one bounded slice of the gain table's fill order.
    GainFill,
    /// Preload the cache's stat records for the gain table.
    Preload,
    /// Flush unsaved writes at the save deadline.
    SaveTick,
    /// Ask the actor to poll a due keystore retry.
    RetryTick,
    /// Flush and stop after both senders closed.
    Stop,
}

/// Which work opens the store.
impl NextWork {
    /// What:
    ///     `needs_the_store` says whether this work reads or writes the cache's files.
    /// Why:
    ///     A sleeping cache sends none of it,
    ///     so the first of it opens the store.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// needsTheStore(): boolean
    /// ```
    pub(super) fn needs_the_store(&self) -> bool {
        // `match` picks the arm of the shape the work has.
        return match self {
            NextWork::Read(request) => !passes_while_asleep(request),
            NextWork::WriteBatch(_) | NextWork::RelockUnit(_) => true,
            // A test's flush barrier takes the queued writes with it.
            #[cfg(test)]
            NextWork::FlushBarrier {
                pending_writes,
                ..
            } => !pending_writes.is_empty(),
            _ => false,
        };
    }
}

/// Wait for the next read,
/// write batch,
/// read-ahead step,
/// save or retry deadline,
/// or shutdown.
pub(super) fn next_work(
    shared: &SharedQueues,
    save_deadline: Option<Instant>,
    retry_deadline: Option<Instant>,
    has_read_ahead: bool,
    wants_gain_fill: bool,
    wants_preload: bool,
    wants_relock: bool,
) -> NextWork {
    // What:     Lock the shared queue state for one decision.
    // Why:      Reads and writes arrive from other threads through this mutex.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const guard = shared.state.lock();
    // ```
    let mut guard = shared
        .state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    // What:     Repeat until a work item or a wait provides an event.
    // Why:      A chosen action inside the loop returns immediately; a wait resumes here on wakeup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    loop {
        // What:     Take the oldest queued read if one exists.
        // Why:      Screen and playing-track lookups run before writes and read ahead.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (guard.reads.length > 0) { ... }
        // ```
        if let Some(read) = guard.reads.pop_front() {
            #[cfg(test)]
            if let Read::Flush {
                reply,
            } = read
            {
                // Drain every queued write before flushing so Flush is a true persistence barrier.
                let mut pending_writes: Vec<Upsert> = Vec::new();
                while let Some(front) = guard.writes.front() {
                    if matches!(front, Write::PutPath(_))
                        && let Some(Write::PutPath(upsert)) = guard.writes.pop_front()
                    {
                        pending_writes.push(upsert);
                    } else {
                        break;
                    }
                }
                return NextWork::FlushBarrier {
                    pending_writes,
                    reply,
                };
            }
            return NextWork::Read(read);
        }
        // What:     Take one queued write or write batch when no read waits.
        // Why:      Measurements persist before read ahead spends time on the next row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (guard.writes.length > 0) { ... }
        // ```
        if let Some(first) = guard.writes.pop_front() {
            match first {
                Write::RelockUnit {
                    paths,
                } => {
                    return NextWork::RelockUnit(paths);
                }
                Write::Barrier {
                    save,
                    reply,
                } => {
                    if wants_relock {
                        guard.writes.push_front(Write::Barrier {
                            save,
                            reply,
                        });
                        return NextWork::RelockSlice;
                    }
                    return NextWork::WriteBarrier {
                        save,
                        reply,
                    };
                }
                Write::PutPath(upsert) => {
                    let mut batch: Vec<Upsert> = vec![upsert];
                    while let Some(front) = guard.writes.front() {
                        if matches!(front, Write::PutPath(_))
                            && let Some(Write::PutPath(next_upsert)) = guard.writes.pop_front()
                        {
                            batch.push(next_upsert);
                        } else {
                            break;
                        }
                    }
                    return NextWork::WriteBatch(batch);
                }
            }
        }
        // What:     Stop once both queue senders are gone.
        // Why:      Shutdown must not wait for a held read-ahead plan.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!guard.readOpen && !guard.writeOpen) return { kind: "stop" };
        // ```
        if !guard.read_open && !guard.write_open {
            return NextWork::Stop;
        }
        // What:     Take a due save tick before read ahead work.
        // Why:      Read ahead must run only when no save work is due.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (saveDeadline !== null && now() >= saveDeadline) return { kind: "saveTick" };
        // ```
        let now = Instant::now();
        if let Some(deadline) = save_deadline
            && now >= deadline
        {
            return NextWork::SaveTick;
        }
        // What:     Take a due keystore retry tick before read ahead work.
        // Why:      Read ahead must run only when no retry work is due, and a retry deadline wakes the loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (retryDeadline !== null && now() >= retryDeadline) return { kind: "retryTick" };
        // ```
        if let Some(deadline) = retry_deadline
            && now >= deadline
        {
            return NextWork::RetryTick;
        }
        // What:     Return one read-ahead row when the actor has an unheld one.
        // Why:      Work happens without waiting, and the next loop turn checks reads and deadlines first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (hasReadAhead) return { kind: "readAhead" };
        // ```
        if wants_relock {
            return NextWork::RelockSlice;
        }
        if has_read_ahead {
            return NextWork::ReadAhead;
        }
        // What:     Return the idle preload after the startable gains are in and a first screen was looked up.
        // Why:      The design places preload at idle between the startable fill and the rest of the library,
        //           and a pending preload must finish before the rest-of-library fill reads records.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (wantsPreload) return { kind: "preload" };
        // ```
        if wants_preload {
            return NextWork::Preload;
        }
        // What:     Return one gain-table fill slice before read ahead so the table fills while the actor is idle.
        // Why:      Other requests already ran first, so the slice yields the actor between slices.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (wantsGainFill) return { kind: "gainFill" };
        // ```
        if wants_gain_fill {
            return NextWork::GainFill;
        }
        // What:     Wait for a wakeup up to the earlier of the save and retry deadlines.
        // Why:      The actor blocks when it has no queued or read-ahead work and wakes on time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const deadline = minDeadline(saveDeadline, retryDeadline);
        // if (deadline !== null) { ... wait with timeout ... } else { ... wait ... }
        // ```
        let deadline: Option<(Instant, NextWork)> = match (save_deadline, retry_deadline) {
            (Some(save), Some(retry)) if retry < save => Some((retry, NextWork::RetryTick)),
            (Some(save), _) => Some((save, NextWork::SaveTick)),
            (None, Some(retry)) => Some((retry, NextWork::RetryTick)),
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
