//! The peak-cache service actor.
//!
//! A dedicated `std::thread` owns the shared `truepeak_core::DecisionCache`
//! (a synchronous SQLite `decisions.db` via `rusqlite`).
//! It drains two queues (reads and writes) with strict read bias,
//! so a controller lookup never queues behind a cold sweep's thousands of upserts.
//! Everything else in the player stays synchronous and reaches this actor through
//! `CacheHandle` (see `peakcache_handle.rs`);
//! no async runtime is needed anywhere in the app.
//! If the database cannot be opened the actor runs DEGRADED (reads answer `None`,
//! the exact set stays empty,
//! writes drop) so callers never hang.

/// What:
///      `use std::collections::{HashSet, VecDeque};`.
///  `HashSet` holds owned `u64` fingerprints for the `Known` reply.
///  `VecDeque` is a ring buffer queue with O(1) push-back and pop-front.
/// Why:
///       Separate read and write queues let the actor pop every queued read before any write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HashSet = Set<bigint>;
/// type VecDeque<T> = T[];
/// ```
use std::collections::{
    HashSet,
    VecDeque,
};

/// What:
///      `use std::path::PathBuf;`.
///  Owned filesystem path buffer.
/// Why:
///       The actor thread owns the database path after the caller returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::PathBuf;

/// What:
///      `use std::sync::{Arc, Condvar, Mutex};`.
///  `Arc` shares ownership of the queue state across threads;
///  `Mutex` serializes access to the queues;
///  `Condvar` parks the actor thread until a request arrives or all handles close.
/// Why:
///       Replaces Tokio channels and `select!` with standard library primitives and zero runtime deps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared queue guarded by a lock and a wakeup signal
/// ```
use std::sync::{
    Arc,
    Condvar,
    Mutex,
};

/// What:
///      `use std::sync::mpsc::SyncSender;`.
///  Bounded synchronous reply channel sender (`sync_channel(1)`).
/// Why:
///       A read request carries one reply sender;
///      the actor answers once without blocking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SyncSender<T> = (value: T) => void;
/// ```
use std::sync::mpsc::SyncSender;

/// What:
///      `use std::thread;`.
///  OS-thread spawning.
/// Why:
///       The actor runs on its own thread so disk I/O never blocks the engine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // std::thread ~ a dedicated Worker
/// ```
use std::thread;

/// What:
///      `use truepeak_core::{CacheIdentity, Decision, DecisionCache, WRITE_BATCH_LIMIT};`.
///  The shared cache identity tuple,
///      cached value,
///      SQLite store,
///      and batch bound.
/// Why:
///       The actor opens a `DecisionCache`,
///      keys every operation on the desktop's `CacheIdentity`,
///      and drains writes up to `WRITE_BATCH_LIMIT` per commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CacheIdentity, Decision, DecisionCache, WRITE_BATCH_LIMIT } from "truepeak-core";
/// ```
use truepeak_core::{
    CacheIdentity,
    Decision,
    DecisionCache,
    WRITE_BATCH_LIMIT,
};

/// What:
///      `pub(super) enum Read { Get { .. }, Known { .. } }`.
///  The two read requests the actor answers:
///  one point lookup,
///  one exact-decision fingerprint snapshot.
///  Each carries a `SyncSender` reply channel.
/// Why:
///       Reads sit in their own queue so the actor always serves them ahead of writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Read =
///   | { kind: "get"; fingerprint: bigint; reply: (v: Decision | null) => void }
///   | { kind: "known"; reply: (v: Set<bigint>) => void };
/// ```
pub(super) enum Read {
    /// Look up one decision by its fingerprint.
    Get {
        /// The cache key to look up.
        fingerprint: u64,
        /// Where the cached decision (or `None` on a miss) is sent.
        reply: SyncSender<Option<Decision>>,
    },
    /// Ask for a snapshot of every fingerprint whose decision is already exact.
    Known {
        /// Where the exact-fingerprint set is sent.
        reply: SyncSender<HashSet<u64>>,
    },
}

/// What:
///      `pub(super) struct Upsert { fingerprint: u64, decision: Decision }`.
///  One fire-and-forget write request:
///      store or upgrade a resolved decision.
/// Why:
///       Writes travel on a separate queue with no reply so workers never block on persistence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Upsert = { fingerprint: bigint; decision: Decision };
/// ```
pub(super) struct Upsert {
    /// The cache key.
    pub(super) fingerprint: u64,
    /// The gain decision to store (`Copy`).
    pub(super) decision: Decision,
}

/// What:
///      `pub(super) enum Write { Put(Upsert) }`.
///  One request on the write queue:
///      store a decision.
/// Why:
///       A replaced or edited file gets a new fingerprint and so a new decision (D113).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Write = { kind: "put"; upsert: Upsert };
/// ```
pub(super) enum Write {
    /// Store or replace one track's decision.
    Put(
        /// The decision to store.
        Upsert,
    ),
}

/// Shared queues guarded by one mutex and woken by one condition variable.
struct QueueState {
    /// Pending read requests (always drained before writes).
    reads: VecDeque<Read>,
    /// Pending write requests.
    writes: VecDeque<Write>,
    /// True while at least one `ReadSender` is alive.
    read_open: bool,
    /// True while at least one `WriteSender` is alive.
    write_open: bool,
}

/// Lock-and-condvar pair shared between the actor thread and all senders.
struct SharedQueues {
    /// Protected queue state.
    state: Mutex<QueueState>,
    /// Signaled whenever an item is pushed or a channel closes.
    wake: Condvar,
}

/// Drops the read side open flag once the last `ReadSender` is dropped.
struct ReadLifetime {
    /// Shared queue state to close on drop.
    shared: Arc<SharedQueues>,
}

/// What:
///      `impl Drop for ReadLifetime`.
///  Mark the read queue closed when the last reader sender goes away.
/// Why:
///       The actor must learn that no more reads can arrive so it can stop once writes are also closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // destructor: mark read side closed and wake the actor
/// ```
impl Drop for ReadLifetime {
    /// What:
    ///      `fn drop(&mut self)`.
    ///  Clear `read_open` and wake the actor thread.
    /// Why:
    ///       Without this signal a waiting actor would never learn the read senders are gone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// drop() { this.shared.readOpen = false; this.shared.wake.notify(); }
    /// ```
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

/// Drops the write side open flag once the last `WriteSender` is dropped.
struct WriteLifetime {
    /// Shared queue state to close on drop.
    shared: Arc<SharedQueues>,
}

/// What:
///      `impl Drop for WriteLifetime`.
///  Mark the write queue closed when the last writer sender goes away.
/// Why:
///       The actor must learn that no more writes can arrive so it can drain them and exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // destructor: mark write side closed and wake the actor
/// ```
impl Drop for WriteLifetime {
    /// What:
    ///      `fn drop(&mut self)`.
    ///  Clear `write_open` and wake the actor thread.
    /// Why:
    ///       Without this signal a waiting actor would never learn the write senders are gone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// drop() { this.shared.writeOpen = false; this.shared.wake.notify(); }
    /// ```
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

/// What:
///      `#[derive(Clone)] pub(super) struct ReadSender`.
///  Cloneable sender for the actor's read queue.
/// Why:
///       Closing the last clone marks `read_open = false` and wakes the actor to exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ReadSender { send(request: Read): boolean {} }
/// ```
#[derive(Clone)]
pub(super) struct ReadSender {
    /// Shared queue state and close-on-last-drop guard.
    lifetime: Arc<ReadLifetime>,
}

/// What:
///      `impl ReadSender`.
///  The cloning sender's one operation:
///  queue a read request.
/// Why:
///       Callers keep a clone each,
///  and the actor sees the read side close when the last clone drops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class ReadSender { send(request) {} }
/// ```
impl ReadSender {
    /// Enqueue one read request and wake the actor thread.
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

/// What:
///      `#[derive(Clone)] pub(super) struct WriteSender`.
///  Cloneable sender for the actor's write queue.
/// Why:
///       Closing the last clone marks `write_open = false` and wakes the actor to exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WriteSender { send(request: Write): boolean {} }
/// ```
#[derive(Clone)]
pub(super) struct WriteSender {
    /// Shared queue state and close-on-last-drop guard.
    lifetime: Arc<WriteLifetime>,
}

/// What:
///      `impl WriteSender`.
///  The cloning sender's one operation:
///  queue a write request.
/// Why:
///       Callers keep a clone each,
///  and the actor sees the write side close when the last clone drops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class WriteSender { send(request) {} }
/// ```
impl WriteSender {
    /// Enqueue one write request and wake the actor thread.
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

/// Next unit of work popped from the queues under the mutex.
enum NextWork {
    /// Serve one read request ahead of any pending writes.
    Read(
        /// The read request waiting on its reply sender.
        Read,
    ),
    /// Store one drained batch of writes in a single transaction.
    WriteBatch(
        /// The writes gathered from the queue for one commit.
        Vec<Upsert>,
    ),
    /// Both senders are gone and both queues are empty.
    Stop,
}

/// What:
///      `pub(super) fn spawn(path: Option<PathBuf>) -> (ReadSender, WriteSender)`.
///  Start the synchronous actor thread for the database at `path` (`None` => degraded)
///  and return the read and write senders.
/// Why:
///       The handle's constructors call this once and wrap the two senders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawn(path: string | null): [ReadSender, WriteSender] { ... }
/// ```
pub(super) fn spawn(path: Option<PathBuf>) -> (ReadSender, WriteSender) {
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
        run(path, shared);
    });
    return (read_tx, write_tx);
}

/// Wait for the next read (strict priority),
/// write batch,
/// or shutdown.
fn next_work(shared: &SharedQueues) -> NextWork {
    let mut guard = shared
        .state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    loop {
        if let Some(read) = guard.reads.pop_front() {
            return NextWork::Read(read);
        }
        if let Some(first) = guard.writes.pop_front() {
            return NextWork::WriteBatch(drain_writes(first, &mut guard.writes));
        }
        if !guard.read_open && !guard.write_open {
            return NextWork::Stop;
        }
        guard = shared
            .wake
            .wait(guard)
            .unwrap_or_else(std::sync::PoisonError::into_inner);
    }
}

/// Actor loop:
/// open the cache,
/// compute identity once,
/// serve reads ahead of writes until closed.
fn run(
    path: Option<PathBuf>,
    shared: Arc<SharedQueues>,
) {
    let cache = open_cache(path);
    let identity = super::cache_identity();
    tracing::info!(degraded = cache.is_none(), "peak cache actor started");
    loop {
        match next_work(&shared) {
            NextWork::Read(request) => serve_read(cache.as_ref(), identity, request),
            NextWork::WriteBatch(batch) => write_batch(cache.as_ref(), identity, batch),
            NextWork::Stop => break,
        }
    }
    tracing::info!("peak cache actor stopped");
}

/// Open the shared decision cache at `path`,
/// creating parent dirs,
/// or `None` on absence/failure.
fn open_cache(path: Option<PathBuf>) -> Option<DecisionCache> {
    let Some(cache_path) = path else {
        tracing::debug!("no cache path; running degraded (no persistence)");
        return None;
    };
    if let Some(parent) = cache_path.parent()
        && let Err(error) = std::fs::create_dir_all(parent)
    {
        tracing::debug!(error = %error, "could not create cache parent dir; open may still succeed");
    }
    let Some(path_str) = cache_path.to_str() else {
        tracing::warn!(path = %cache_path.display(), "cache path is not UTF-8; running degraded");
        return None;
    };
    match DecisionCache::open(path_str) {
        Ok(cache) => return Some(cache),
        Err(error) => {
            tracing::warn!(error = %error, "cache open failed; running degraded");
            return None;
        }
    }
}

/// Answer one read request on its reply channel.
fn serve_read(
    cache: Option<&DecisionCache>,
    identity: CacheIdentity,
    request: Read,
) {
    match request {
        Read::Get {
            fingerprint,
            reply,
        } => {
            let _ = reply.send(get(cache, identity, fingerprint));
        }
        Read::Known {
            reply,
        } => {
            let _ = reply.send(known(cache, identity));
        }
    }
}

/// Point-read a decision,
/// or `None` on miss/degraded/error.
fn get(
    cache: Option<&DecisionCache>,
    identity: CacheIdentity,
    fingerprint: u64,
) -> Option<Decision> {
    let decision_cache = cache?;
    match decision_cache.get(fingerprint, identity) {
        Ok(decision) => return decision,
        Err(error) => {
            tracing::warn!(error = %error, "cache get failed; treating as miss");
            return None;
        }
    }
}

/// Snapshot every exact-decision fingerprint,
/// or the empty set on degraded/error.
fn known(
    cache: Option<&DecisionCache>,
    identity: CacheIdentity,
) -> HashSet<u64> {
    let Some(decision_cache) = cache else {
        return HashSet::new();
    };
    match decision_cache.exact_fingerprints(identity) {
        Ok(set) => return set,
        Err(error) => {
            tracing::warn!(error = %error, "cache scan failed; empty skip-check");
            return HashSet::new();
        }
    }
}

/// Start a batch with `first`,
/// then pop waiting writes up to `WRITE_BATCH_LIMIT`.
pub(super) fn drain_writes(
    first: Write,
    queue: &mut VecDeque<Write>,
) -> Vec<Upsert> {
    let mut batch: Vec<Upsert> = Vec::new();
    match first {
        Write::Put(upsert) => batch.push(upsert),
    }
    while batch.len() < WRITE_BATCH_LIMIT {
        match queue.pop_front() {
            Some(Write::Put(upsert)) => batch.push(upsert),
            None => break,
        }
    }
    tracing::trace!(rows = batch.len(), "write batch drained");
    return batch;
}

/// Store or upgrade every decision of the batch in one transaction;
/// no-op when degraded.
fn write_batch(
    cache: Option<&DecisionCache>,
    identity: CacheIdentity,
    batch: Vec<Upsert>,
) {
    let Some(decision_cache) = cache else {
        tracing::debug!(rows = batch.len(), "degraded cache; write batch dropped");
        return;
    };
    let mut entries: Vec<(u64, Decision)> = Vec::with_capacity(batch.len());
    for upsert in batch {
        entries.push((upsert.fingerprint, upsert.decision));
    }
    if let Err(error) = decision_cache.put_batch(identity, &entries) {
        tracing::warn!(error = %error, "cache write batch failed; rows dropped");
    }
}

/// What:
///      `#[cfg(test)] #[path = "peakcache_service_tests.rs"] mod tests;`.
///  The test-only sibling module for the peak-cache actor.
/// Why:
///       Keep this file production-only while its tests still compile as part of the crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // peakcache_service_tests.ts
/// ```
#[cfg(test)]
#[path = "peakcache_service_tests.rs"]
mod tests;
