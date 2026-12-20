//! The encrypted peak-cache service actor.
//!
//! A dedicated `std::thread` owns the `truepeak_core::PrivacyCacheLibrary` stored under `config_dir/peak-cache/`.
//! Reads drain strictly ahead of writes,
//! and unsaved writes flush automatically ~2 seconds after the last write,
//! at most 10 seconds after the first unsaved write,
//! when unsaved bytes cross the budget threshold,
//! on explicit `Flush`,
//! and on shutdown.
//! No async runtime is required.

/// Import the write queue.
use std::collections::VecDeque;
/// Import the owned path type for queue requests.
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
/// Import thread spawning.
use std::thread;
/// Import duration and instant for debounced automatic saves.
use std::time::{
    Duration,
    Instant,
};

/// Import the cached decision type carried by requests and replies.
use truepeak_core::Decision;
/// Import the keystore answer type passed by test-only actors.
use truepeak_core::KeystoreAnswer;
/// Import the quiet keystore source and retry clock types used by the spawn functions.
use self::keystore_retry::{
    KeystoreSource,
    RetryClock,
};

/// Save debounce delay after the most recent unsaved write (2 seconds).
const SAVE_DEBOUNCE: Duration = Duration::from_secs(2);
/// Maximum time unsaved writes may wait before forcing a save (10 seconds).
const SAVE_MAX_WAIT: Duration = Duration::from_secs(10);

/// What:
///     `pub(crate) struct PageLookup` carries one page lookup's per-path decisions and whether the page's records
///     were prefetched whole in one read.
/// Why:
///     The desktop sweep reports page rows and decides whether to look up the rest of a page depending on that flag;
///     wide pages stop after the screen rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PageLookup = { decisions: (Decision | null)[]; wholePage: boolean };
/// ```
#[derive(Clone, Debug, Default)]
pub(crate) struct PageLookup {
    /// One cached decision per requested path,
    /// in the requested order.
    pub(crate) decisions: Vec<Option<Decision>>,
    /// True when every requested catalog page was brought into the chunk cache whole by one page read.
    pub(crate) whole_page: bool,
}

/// Re-export the read request list defined in the sibling file.
pub(super) use self::read_requests::Read;

/// What:
///     `pub(super) struct CacheReadStats { store_reads, path_lookups, folder_lock_attempts }` is a snapshot of the
///     actor's read counters.
/// Why:
///     A page read test subtracts two snapshots to prove a page costs one store read and no per-track lookup,
///     and the lock test counts how many finished folders tried their time locks in one walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CacheReadStats = { storeReads: [number, number, number]; pathLookups: number; folderLockAttempts: number };
/// ```
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CacheReadStats {
    /// Cumulative `(read calls, bytes read, seeks)` of the record stores.
    pub(crate) store_reads: (u64, u64, u64),
    /// Count of single-path `get_path` lookups served.
    pub(crate) path_lookups: u64,
    /// Count of finished folders whose time locks this listing tried.
    pub(crate) folder_lock_attempts: u64,
}

/// Fire-and-forget write request storing one track's decision.
pub(super) struct Upsert {
    /// Path of the track whose decision is stored.
    pub(super) path: PathBuf,
    /// Decision to store for that track.
    pub(super) decision: Decision,
}

/// Write queue request variants.
pub(super) enum Write {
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
pub(super) struct SharedQueues {
    /// Queue state behind the mutex.
    state: Mutex<QueueState>,
    /// Wakeup condition variable for the actor thread.
    wake: Condvar,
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
pub(super) struct ReadSender {
    /// Shared read-side lifetime handle.
    lifetime: Arc<ReadLifetime>,
}

/// Queue one read request and wake the actor thread.
impl ReadSender {
    /// Push one read request onto the queue.
    pub(super) fn send(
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
pub(super) struct WriteSender {
    /// Shared write-side lifetime handle.
    lifetime: Arc<WriteLifetime>,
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
pub(super) struct WakeSender {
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
    pub(super) fn from_shared(shared: &Arc<SharedQueues>) -> Self {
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
    pub(super) fn send_read(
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
    pub(super) fn send(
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
enum NextWork {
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

/// Spawn the actor thread for `root` (`None` runs degraded with no disk I/O).
    #[cfg(test)]
    pub(super) fn spawn(
        root: Option<PathBuf>,
        cleanup_legacy: bool,
        test_secret: Option<[u8; 32]>,
    ) -> (ReadSender, WriteSender) {
        return spawn_with_events(
            root,
            cleanup_legacy,
            test_secret.map(KeystoreAnswer::Opened),
            crate::peakcache_events::noop_keystore_notice_sink(),
        );
    }

/// Spawn the actor thread with an explicit test keystore answer and notice-event callback.
/// What:
///     `spawn_with_events` starts the actor with `test_answer` used instead of the OS keystore
///     and reports every keystore notice event through `events`.
/// Why:
///     production passes no test answer and the window's notice sink,
///     while restore tests need deterministic NeedsYou and Opened answers.
///
#[allow(clippy::needless_pass_by_value)]
pub(super) fn spawn_with_events(
    root: Option<PathBuf>,
    cleanup_legacy: bool,
    test_answer: Option<KeystoreAnswer>,
    events: crate::peakcache_events::KeystoreNoticeSink,
) -> (ReadSender, WriteSender) {
    let (source, is_test) = match test_answer {
        Some(answer) => (keystore_retry::constant_keystore_source(answer), true),
        None => (keystore_retry::production_keystore_source(), false),
    };
    return spawn_with_keystore_source(
        root,
        cleanup_legacy,
        source,
        is_test,
        RetryClock::production(),
        events,
    );
}

/// Spawn the actor thread with an explicit quiet keystore source and retry clock.
/// What:
///     `spawn_with_keystore_source` starts the actor with `source` answering quiet keystore calls
///     and `clock` driving retry time.
/// Why:
///     production uses the platform source and monotone clock,
///     while tests answer for the keystore and move their own clock.
///
#[allow(clippy::needless_pass_by_value)]
pub(super) fn spawn_with_keystore_source(
    root: Option<PathBuf>,
    cleanup_legacy: bool,
    source: KeystoreSource,
    is_test: bool,
    clock: RetryClock,
    events: crate::peakcache_events::KeystoreNoticeSink,
) -> (ReadSender, WriteSender) {
        let shared = Arc::new(SharedQueues {
            state: Mutex::new(QueueState {
                reads: VecDeque::new(),
                writes: VecDeque::new(),
                read_open: true,
                write_open: true,
            }),
            wake: Condvar::new(),
        });
        let read_tx = ReadSender {
            lifetime: Arc::new(ReadLifetime {
                shared: Arc::clone(&shared),
            }),
        };
        let write_tx = WriteSender {
            lifetime: Arc::new(WriteLifetime {
                shared: Arc::clone(&shared),
            }),
        };
        thread::spawn(move || {
            run::run(root, cleanup_legacy, source, is_test, clock, shared, events);
        });
        return (read_tx, write_tx);
    }

/// Wait for the next read,
/// write batch,
/// save or retry deadline,
/// or shutdown.
fn next_work(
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

/// In-memory page listing catalog owned by the actor.
#[path = "peakcache_service/page_catalog.rs"]
mod page_catalog;
/// Read requests served strictly ahead of writes.
#[path = "peakcache_service/read_requests.rs"]
mod read_requests;
/// Mutable actor state and the read-side operations.
#[path = "peakcache_service/actor.rs"]
mod actor;
/// Listing-time lock attempts and end-of-listing fallback.
#[path = "peakcache_service/actor_listing.rs"]
mod actor_listing;
/// Quiet keystore retries and listing initial asks.
#[path = "peakcache_service/actor_keystore_retry.rs"]
mod actor_keystore_retry;
/// Page listing,
/// cluster,
/// and lookup operations of the actor state.
#[path = "peakcache_service/actor_pages.rs"]
mod actor_pages;
/// Write-side operations of the actor state.
#[path = "peakcache_service/actor_writes.rs"]
mod actor_writes;
/// Keystore notice events reported by the actor.
#[path = "peakcache_service/keystore_events.rs"]
mod keystore_events;
/// Quiet keystore retry timing and its test clock.
#[path = "peakcache_service/keystore_retry.rs"]
pub(crate) mod keystore_retry;
/// Actor loop and on-disk library opening.
#[path = "peakcache_service/run.rs"]
mod run;

/// Unit tests for the encrypted peak-cache actor.
#[cfg(test)]
#[path = "peakcache_service_tests.rs"]
mod tests;
