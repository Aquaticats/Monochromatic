//! Queue plumbing for the encrypted peak-cache actor.
//!
//! What:
//! `SharedQueues` owns the mutex and condition variable behind the read and write queues,
//! and `ReadSender`,
//! `WriteSender` and `WakeSender` enqueue work.
//! Why:
//! keeping the queue machinery in its own file keeps the service module within the code-line budget
//! while the actor remains the single owner of cache state.

/// Import the double-ended queue type used for both work queues.
use std::collections::VecDeque;
/// Import the owned path type for queued write requests.
use std::path::PathBuf;
/// Import the flag that says whether the cache sleeps,
/// read by every sender without taking the queue lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let asleep: boolean; // shared between threads
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// Import shared ownership,
/// the queue mutex,
/// and the wake condition variable.
use std::sync::{
    Arc,
    Condvar,
    Mutex,
};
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
    /// Answer once every earlier queued write finished,
    /// the locks being built included.
    Barrier {
        /// Whether to save what is held in memory before answering.
        save: bool,
        /// One-shot channel signalling that the earlier writes finished.
        reply: std::sync::mpsc::SyncSender<()>,
    },
}

/// Shared queues guarded by one mutex and woken by one condition variable.
pub(super) struct QueueState {
    /// Pending read requests drained ahead of writes.
    pub(super) reads: VecDeque<Read>,
    /// Pending write requests.
    pub(super) writes: VecDeque<Write>,
    /// Whether any read sender still exists.
    pub(super) read_open: bool,
    /// Whether any write sender still exists.
    pub(super) write_open: bool,
}

/// Lock-and-condvar pair shared between the actor thread and all senders.
pub(crate) struct SharedQueues {
    /// Queue state behind the mutex.
    pub(super) state: Mutex<QueueState>,
    /// Wakeup condition variable for the actor thread.
    pub(super) wake: Condvar,
    /// Whether the cache sleeps:
    /// while the music folder holds the levels,
    /// whatever would make the actor open its store is dropped at the sender.
    pub(super) asleep: AtomicBool,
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
            asleep: AtomicBool::new(false),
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

/// Watching whether the actor of these queues still runs.
#[cfg(test)]
impl ReadSender {
    /// What:
    ///     `watch_queues` gives a `Weak`,
    ///     a reference that does not keep the queues alive.
    /// Why:
    ///     They are freed once the actor thread ended and every sender dropped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// watchQueues(): WeakRef<SharedQueues>
    /// ```
    pub(crate) fn watch_queues(&self) -> std::sync::Weak<SharedQueues> {
        return Arc::downgrade(&self.lifetime.shared);
    }
}

/// What:
///     `passes_while_asleep` says whether a read request may reach a sleeping cache.
///     `matches!(value, A | B)` is `true` when `value` has one of the named shapes.
/// Why:
///     The table of gains in memory is kept up while the cache sleeps;
///     everything else would open the store or ask the keystore.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const passesWhileAsleep = (r: Read) => ['recordGains', 'forgetGains', 'setMemoryCap'].includes(r.kind);
/// ```
pub(super) fn passes_while_asleep(request: &Read) -> bool {
    // Test builds count the actor's work through `Stats`, which must not wake it.
    #[cfg(test)]
    if matches!(request, Read::Stats { .. }) {
        return true;
    }
    return matches!(
        request,
        Read::RecordGains { .. } | Read::ForgetGains { .. } | Read::SetMemoryCap { .. }
    );
}

/// Sleep and wake of the whole cache,
/// shared by every clone of the sender.
impl ReadSender {
    /// What:
    ///     `set_asleep` puts the cache to sleep or wakes it.
    ///     `Ordering::Release` makes the change visible to a thread that reads the flag afterwards.
    /// Why:
    ///     The controller decides this once it knows where the levels of the open folder live.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setAsleep(asleep: boolean): void
    /// ```
    pub(crate) fn set_asleep(
        &self,
        asleep: bool,
    ) {
        self.lifetime.shared.asleep.store(asleep, Ordering::Release);
    }

    /// What:
    ///     `is_asleep` reads that flag.
    /// Why:
    ///     The controller shows no keystore notice and seals no name while the cache sleeps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isAsleep(): boolean
    /// ```
    pub(crate) fn is_asleep(&self) -> bool {
        return self.lifetime.shared.asleep.load(Ordering::Acquire);
    }
}

/// Queue one read request and wake the actor thread.
impl ReadSender {
    /// Push one read request onto the queue,
    /// unless the cache sleeps and the request is not one for the table of gains:
    /// then `false`,
    /// which every caller already takes as "the cache answers nothing".
    pub(crate) fn send(
        &self,
        request: Read,
    ) -> bool {
        if self.is_asleep() && !passes_while_asleep(&request) {
            return false;
        }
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
        // A sleeping cache stores nothing: the levels stand in the music folder.
        if self.lifetime.shared.asleep.load(Ordering::Acquire) {
            return false;
        }
        self.send_even_asleep(request);
        return true;
    }

    /// Push one write request whether the cache sleeps or not,
    /// for a request that stores nothing new.
    pub(crate) fn send_even_asleep(
        &self,
        request: Write,
    ) {
        let mut guard = self
            .lifetime
            .shared
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.writes.push_back(request);
        self.lifetime.shared.wake.notify_one();
    }
}
