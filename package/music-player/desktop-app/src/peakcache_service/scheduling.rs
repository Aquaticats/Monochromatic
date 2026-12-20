//! Work selection for the peak-cache actor thread.
//!
//! What:
//! Pops queued reads first,
//! then drained writes,
//! then one pending wide-page read-ahead row when the actor is otherwise idle,
//! and finally waits on the work condition or returns a save tick or stop.
//! Why:
//! Keeping the order in one function shows that a newer screen read always runs before the next read-ahead row.

/// Import the monotonic clock used to compare the save deadline.
use std::time::Instant;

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
    /// Rebuild locks for one complete scanned unit.
    RelockUnit(
        /// Paths belonging to the scanned unit.
        Vec<std::path::PathBuf>,
    ),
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
    /// Flush unsaved writes at the save deadline.
    SaveTick,
    /// Flush and stop after both senders closed.
    Stop,
}

/// Wait for the next read,
/// write batch,
/// read-ahead step,
/// save deadline,
/// or shutdown.
pub(super) fn next_work(
    shared: &SharedQueues,
    save_deadline: Option<Instant>,
    has_read_ahead: bool,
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
            if let Read::Flush { reply } = read {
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
                Write::RelockUnit { paths } => {
                    return NextWork::RelockUnit(paths);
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
        // What:     Return one read-ahead row when the actor has an unheld one.
        // Why:      Work happens without waiting, and the next loop turn checks reads first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (hasReadAhead) return { kind: "readAhead" };
        // ```
        if has_read_ahead {
            return NextWork::ReadAhead;
        }
        // What:     Wait for a wakeup up to the next save deadline.
        // Why:      The actor blocks when it has no queued or read-ahead work and flushes on time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (saveDeadline !== null) { ... wait with timeout ... } else { ... wait ... }
        // ```
        match save_deadline {
            Some(deadline) => {
                let now = Instant::now();
                if now >= deadline {
                    return NextWork::SaveTick;
                }
                let wait_for = deadline.saturating_duration_since(now);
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
