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

/// Import the known-path answer set,
/// the read queue,
/// and the write queue.
use std::collections::{
    HashSet,
    VecDeque,
};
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
/// Import the bounded one-shot reply channel sender.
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

/// Read requests served strictly ahead of writes.
pub(super) enum Read {
    /// Look up one track's cached decision by path.
    GetPath {
        /// Path whose cached decision is requested.
        path: PathBuf,
        /// One-shot channel carrying the answer.
        reply: SyncSender<Option<Decision>>,
    },
    /// Check which of `paths` already carry an exact cached decision.
    KnownPaths {
        /// Paths checked against the saved cache and dirty overlay.
        paths: Vec<PathBuf>,
        /// One-shot channel carrying the exact cached paths.
        reply: SyncSender<HashSet<PathBuf>>,
    },
    /// Clear the page listing catalog at the start of a new folder scan.
    ResetPageCatalog,
    /// Append completed-folder listing chunks to their pages.
    AddPageListing {
        /// Per-page row chunks from one completed folder.
        pages: Vec<crate::peakcache::pages::PageListingChunk>,
    },
    /// Refresh the catalog's listing for paths that a watcher reported changed.
    RefreshListings {
        /// Paths whose current metadata should replace their catalog listing.
        paths: Vec<PathBuf>,
    },
    /// Look up a page's rows as one view using its full-listing clusters.
    LookupPage {
        /// Paths whose cached decisions are requested,
        /// in the caller's order.
        paths: Vec<PathBuf>,
        /// One-shot channel carrying the decisions and page-fit flag.
        reply: SyncSender<PageLookup>,
    },
    /// Report cumulative record-store reads and per-track lookups for tests and diagnostics.
    #[cfg(test)]
    Stats {
        /// One-shot channel carrying the cumulative counters.
        reply: SyncSender<CacheReadStats>,
    },
    /// Force an immediate flush of all unsaved writes and reply once persisted.
    #[cfg(test)]
    Flush {
        /// One-shot channel signalling that the flush finished.
        reply: SyncSender<()>,
    },
    /// Seal a selected track path under the working generation's secret.
    SealSelected {
        /// Plain relative path bytes to seal.
        plaintext: Vec<u8>,
        /// One-shot channel carrying the sealed bytes.
        reply: SyncSender<Option<Vec<u8>>>,
    },
    /// Open a sealed selected track path under any unlocked generation's secret.
    OpenSelected {
        /// Sealed bytes to open.
        sealed: Vec<u8>,
        /// One-shot channel carrying the plaintext bytes.
        reply: SyncSender<Option<Vec<u8>>>,
    },
    /// Try to unlock the library from the OS keystore alone.
    /// This does not create a generation.
    UnlockKeystore {
        /// One-shot channel carrying whether a retained generation opened from the keystore.
        reply: SyncSender<bool>,
    },
    /// Compute a keyed opaque 16-byte reference for a file's content.
    OpaqueRef {
        /// Path whose content reference is requested.
        path: PathBuf,
        /// One-shot channel carrying the keyed reference.
        reply: SyncSender<Option<[u8; 16]>>,
    },
    /// Try the keystore again after a system unlock prompt finished.
    RetryUnlock,
}

/// What:
///     `pub(super) struct CacheReadStats { store_reads, path_lookups }` is a snapshot of the actor's read counters.
/// Why:
///     A page read test subtracts two snapshots to prove a page costs one store read and no per-track lookup;
///     keeping both counters together makes the proof one round trip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CacheReadStats = { storeReads: [number, number, number]; pathLookups: number };
/// ```
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct CacheReadStats {
    /// Cumulative `(read calls, bytes read, seeks)` of the record stores.
    pub(crate) store_reads: (u64, u64, u64),
    /// Count of single-path `get_path` lookups served.
    pub(crate) path_lookups: u64,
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
struct SharedQueues {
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
            run::run(root, cleanup_legacy, test_answer, shared, events);
        });
        return (read_tx, write_tx);
    }

/// Wait for the next read,
/// write batch,
/// save deadline,
/// or shutdown.
fn next_work(
    shared: &SharedQueues,
    save_deadline: Option<Instant>,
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

/// In-memory page listing catalog owned by the actor.
#[path = "peakcache_service/page_catalog.rs"]
mod page_catalog;
/// Mutable actor state and the read-side operations.
#[path = "peakcache_service/actor.rs"]
mod actor;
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
/// Actor loop and on-disk library opening.
#[path = "peakcache_service/run.rs"]
mod run;

/// Unit tests for the encrypted peak-cache actor.
#[cfg(test)]
#[path = "peakcache_service_tests.rs"]
mod tests;
