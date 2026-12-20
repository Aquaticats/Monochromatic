//! Queue plumbing for the encrypted peak-cache actor.
//!
//! What:
//! `SharedQueues` owns the mutex and condition variable behind the read and write queues,
//! `ReadSender`,
//! `WriteSender` and `WakeSender` enqueue work,
//! and `next_work` waits for the next request,
//! write batch,
//! save or retry deadline,
//! or shutdown.
//! Why:
//! keeping the queue machinery in its own file keeps the service module within the code-line budget
//! while the actor remains the single owner of cache state.

/// Import the double-ended queue type used for both work queues.
use std::collections::VecDeque;
/// Import the owned path type for queued write requests.
use std::path::PathBuf;
/// Import shared ownership,
/// the queue mutex,
/// and the wake condition variable.
use std::sync::{
    Arc,
    Condvar,
    Mutex,
};
/// Import the bounded one-shot reply channel sender used by the test flush barrier.
#[cfg(test)]
use std::sync::mpsc::SyncSender;
/// Import the instant type for save and retry deadlines.
use std::time::Instant;

/// Import the cached decision type carried by queued writes.
use truepeak_core::Decision;

/// Import the read request enum queued by senders.
use super::read_requests::Read;

/// Fire-and-forget write request storing one track's decision.
pub(crate) struct Upsert {
    /// Path of the track whose decision is stored.
    pub(crate) path: PathBuf,
    /// Decision to store for that track.
    pub(crate) decision: Decision,
}

/// Write queue request variants.
pub(crate) enum Write {
    /// Store or upgrade one track's decision.
    PutPath(
        /// The queued upsert for one track.
        Upsert,
    ),
    /// Rebuild folder time and Opus locks across one complete scanned unit.
    RelockUnit {
        /// Paths belonging to the scanned unit.
        paths: Vec<PathBuf>,
    },
}

/// Shared queues guarded by one mutex and woken by one condition variable.
struct QueueState {
    /// Pending read requests drained ahead of writes.
    reads: VecDeque<Read>,
    /// Pending write requests.
    writes: VecDeque<Write>,
    /// Whether any read sender still exists.
    read_open: bool,
    /// Whether any write sender still exists.
    write_open: bool,
}

/// Lock-and-condvar pair shared between the actor thread and all senders.
pub(crate) struct SharedQueues {
    /// Queue state behind the mutex.
    state: Mutex<QueueState>,
    /// Wakeup condition variable for the actor thread.
    wake: Condvar,
}

/// Methods that build the shared queues.
impl SharedQueues {
    /// What:
    ///     `SharedQueues::new` builds empty open queues with their wake condition variable.
    /// Why:
    ///     the service spawn function needs one owner of the queues before it starts the actor thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): SharedQueues { return { state: { reads: [], writes: [], readOpen: true, writeOpen: true }, wake: new Condvar() }; }
    /// ```
    pub(crate) fn new() -> Self {
        return Self {
            state: Mutex::new(QueueState {
                reads: VecDeque::new(),
                writes: VecDeque::new(),
                read_open: true,
                write_open: true,
            }),
            wake: Condvar::new(),
        };
    }
}

/// Marks the read queue closed when the last `ReadSender` drops.
struct ReadLifetime {
    /// Queues whose read side closes with this lifetime.
    shared: Arc<SharedQueues>,
}

/// Mark the read queue closed and wake the actor when the last read sender drops.
impl Drop for ReadLifetime {
    /// Clear the read-open flag and wake the actor thread.
    fn drop(&mut self) {
        let mut guard = self
            .shared
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.read_open = false;
        self.shared.wake.notify_one();
    }
}

/// Marks the write queue closed when the last `WriteSender` drops.
struct WriteLifetime {
    /// Queues whose write side closes with this lifetime.
    shared: Arc<SharedQueues>,
}

/// Mark the write queue closed and wake the actor when the last write sender drops.
impl Drop for WriteLifetime {
    /// Clear the write-open flag and wake the actor thread.
    fn drop(&mut self) {
        let mut guard = self
            .shared
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.write_open = false;
        self.shared.wake.notify_one();
    }
}

/// Cloneable sender for the read queue.
#[derive(Clone)]
pub(crate) struct ReadSender {
    /// Shared read-side lifetime handle.
    lifetime: Arc<ReadLifetime>,
}

/// Methods that build a read queue sender.
impl ReadSender {
    /// What:
    ///     `ReadSender::new` attaches one sender lifetime to `shared`.
    /// Why:
    ///     the service spawn function builds the sender and moves the queues to the actor thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(shared: SharedQueues): ReadSender { return { lifetime: { shared } }; }
    /// ```
    pub(crate) fn new(shared: &Arc<SharedQueues>) -> Self {
        return Self {
            lifetime: Arc::new(ReadLifetime {
                shared: Arc::clone(shared),
            }),
        };
    }
}

/// Queue one read request and wake the actor thread.
impl ReadSender {
    /// Push one read request onto the queue.
    pub(crate) fn send(
        &self,
        request: Read,
    ) -> bool {
        let mut guard = self
            .lifetime
            .shared
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.reads.push_back(request);
        self.lifetime.shared.wake.notify_one();
        return true;
    }
}

/// Cloneable sender for the write queue.
#[derive(Clone)]
pub(crate) struct WriteSender {
    /// Shared write-side lifetime handle.
    lifetime: Arc<WriteLifetime>,
}

/// Methods that build a write queue sender.
impl WriteSender {
    /// What:
    ///     `WriteSender::new` attaches one sender lifetime to `shared`.
    /// Why:
    ///     the service spawn function builds the sender and moves the queues to the actor thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(shared: SharedQueues): WriteSender { return { lifetime: { shared } }; }
    /// ```
    pub(crate) fn new(shared: &Arc<SharedQueues>) -> Self {
        return Self {
            lifetime: Arc::new(WriteLifetime {
                shared: Arc::clone(shared),
            }),
        };
    }
}

/// Cloneable sender that queues an internal read request without keeping the actor open.
/// What:
///     `WakeSender` pushes a request onto the actor's read queue and wakes it,
///     holding only the shared queues.
/// Why:
///     a worker thread spawned by the actor sends its keystore answer back through the same queue
///     and must not keep the actor alive after every handle has dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WakeSender { sendRead(request: Read): void { this.shared.reads.push(request); this.shared.wake.notifyOne(); } }
/// ```
#[derive(Clone)]
pub(crate) struct WakeSender {
    /// Shared queues and wake condition variable.
    shared: Arc<SharedQueues>,
}

/// Methods that queue an internal actor request.
impl WakeSender {
    /// What:
    ///     `WakeSender::from_shared` builds a sender over the actor's shared queues.
    /// Why:
    ///     the actor loop creates it once from the queues it already owns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static fromShared(shared: SharedQueues): WakeSender { return { shared }; }
    /// ```
    pub(crate) fn from_shared(shared: &Arc<SharedQueues>) -> Self {
        return Self {
            shared: Arc::clone(shared),
        };
    }

    /// What:
    ///     `send_read` appends one read request and wakes the actor thread.
    /// Why:
    ///     a worker's keystore answer reaches the single actor owner without a new lock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sendRead(request: Read): void { const guard = lock(this.shared.state); guard.reads.push(request); this.shared.wake.notifyOne(); }
    /// ```
    pub(crate) fn send_read(
        &self,
        request: Read,
    ) {
        let mut guard = self
            .shared
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.reads.push_back(request);
        self.shared.wake.notify_one();
    }
}

/// Queue one write request and wake the actor thread.
impl WriteSender {
    /// Push one write request onto the queue.
    pub(crate) fn send(
        &self,
        request: Write,
    ) -> bool {
        let mut guard = self
            .lifetime
            .shared
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.writes.push_back(request);
        self.lifetime.shared.wake.notify_one();
        return true;
    }
}

/// Next event popped from the actor queues or save timer.
pub(crate) enum NextWork {
    /// Serve one read request ahead of any pending writes.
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
        Vec<PathBuf>,
    ),
    #[cfg(test)]
    /// Drain pending writes before flushing for a test barrier.
    FlushBarrier {
        /// Writes drained ahead of the flush.
        pending_writes: Vec<Upsert>,
        /// One-shot channel signalling that the flush finished.
        reply: SyncSender<()>,
    },
    /// Flush unsaved writes at the save deadline.
    SaveTick,
    /// Ask the actor to poll a due keystore retry.
    RetryTick,
    /// Flush and stop after both senders closed.
    Stop,
}

/// Wait for the next read,
/// write batch,
/// save or retry deadline,
/// or shutdown.
pub(crate) fn next_work(
    shared: &SharedQueues,
    save_deadline: Option<Instant>,
    retry_deadline: Option<Instant>,
) -> NextWork {
    let mut guard = shared
        .state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    loop {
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
        if !guard.read_open && !guard.write_open {
            return NextWork::Stop;
        }
        let now = Instant::now();
        let deadline: Option<(Instant, NextWork)> = match (save_deadline, retry_deadline) {
            (Some(save), Some(retry)) if retry < save => Some((retry, NextWork::RetryTick)),
            (Some(save), _) => Some((save, NextWork::SaveTick)),
            (None, Some(retry)) => Some((retry, NextWork::RetryTick)),
            (None, None) => None,
        };
        match deadline {
            Some((at, tick)) => {
                if now >= at {
                    return tick;
                }
                let wait_for = at.saturating_duration_since(now);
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
