//! The native true-peak service handle and its JNI entry points.
//!
//! Kotlin holds one opaque `jlong` handle to a `TruePeakService`.
//! The service owns a dedicated thread holding the shared `truepeak_core::DecisionCache`
//! (a synchronous SQLite `decisions.db` via `rusqlite` in the app-private dir).
//! Because a SQLite connection is `Send` and not `Sync`,
//! the connection never leaves that thread:
//! the handle holds only read and write senders (both `Send + Sync`),
//! so a `&TruePeakService` shared across the foreground and warming JNI threads is sound.
//! Cache reads and writes cross the queues;
//! the blocking decode and shared-resolver call happen on the JNI calling thread.

/// What:
///      `use std::collections::VecDeque;`.
///  The standard library's growable ring buffer,
///  a queue that pushes at the back and pops at the front in constant time.
///  Its siblings are `Vec<T>`,
///  which only pops at one end efficiently,
///  and `LinkedList<T>`,
///  which walks pointers and allocates per entry.
/// Why:
///       The actor keeps pending reads and mutations in queues it pushes behind and pops ahead,
///  so each request costs constant time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type VecDeque<T> = T[];
/// ```
use std::collections::VecDeque;
/// What:
///      `use std::sync::mpsc::{self, SyncSender};`.
///  `mpsc` is the standard library's multi-producer,
///  single-consumer channel module,
///  and `SyncSender<T>` is its bounded sending end,
///  the sibling of the unbounded `Sender<T>` and of the receiving `Receiver<T>`.
///  `self` imports the module itself so `mpsc::sync_channel` can be called.
/// Why:
///       Each query or mutation that needs an answer carries a one-slot reply channel,
///  and `SyncSender` bounds it so a request cannot queue unlimited replies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SyncSender<T> = (value: T) => void;
/// ```
use std::sync::mpsc::{
    self,
    SyncSender,
};
/// What:
///      `use std::sync::{Arc, Condvar, Mutex};`.
///  `Arc` shares ownership of one value across threads,
///  with siblings `Rc` (single-threaded) and `Box` (one owner).
///  `Mutex` guards the shared queues so one thread reads or changes them at a time,
///  with sibling `RwLock` (many readers at once).
///  `Condvar` parks the actor until a request arrives or the handle closes.
/// Why:
///       The handle and its dedicated actor thread share the request queues without an async runtime,
///  and `Arc` is needed over `Rc` because the actor runs on another thread.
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
///      `use std::thread;`.
///  The standard library's operating-system thread module,
///  used here for `thread::spawn`.
/// Why:
///       The database connection is owned by one dedicated actor thread,
///  so SQLite work never blocks the JNI calling thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // std::thread ~ a dedicated Worker
/// ```
use std::thread;

/// What:
///      `use jni::sys::jlong;`.
///  `jni` is the Rust binding for the Java Native Interface,
///  and `jlong` is the JNI 64-bit signed integer type,
///  the sibling of the narrower `jint` and of `jdouble` for floats.
/// Why:
///       Kotlin hands the `TruePeakService` pointer across JNI as a `jlong`,
///  and a pointer needs the 64-bit width that `jlong` gives on every target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type jlong = number; // 64-bit signed
/// ```
use jni::sys::jlong;

/// What:
///      `use truepeak_core::{CacheIdentity, Decision, DecisionCache, default_policy, stack_id};`.
///  The shared true-peak crate's cache identity tuple,
///  stored value,
///  synchronous SQLite store,
///  default policy,
///  and decoder-stack identifier helper.
/// Why:
///       The Android service opens a `DecisionCache`,
///  keys every operation on the `CacheIdentity` derived from `default_policy` and the decoder stack,
///  and stores each resolved `Decision` through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CacheIdentity, Decision, DecisionCache, default_policy, stack_id } from "truepeak-core";
/// ```
use truepeak_core::{
    CacheIdentity,
    Decision,
    DecisionCache,
    default_policy,
    stack_id,
};

/// A stable text description of the Android decode stack that produces the PCM the meter reads.
const DECODER_STACK_DESCRIPTION: &str = "android:symphonia-0.6+opus-rev-5598766+f32le";

/// Hash the decoder-stack description with the shared crate's `stack_id`.
fn decoder_stack_id() -> u64 {
    return stack_id(DECODER_STACK_DESCRIPTION);
}

/// One point-read request carrying its reply channel.
struct Read {
    /// The cache key to look up.
    fingerprint: u64,
    /// Where the decision (or a miss) goes.
    reply: SyncSender<Option<Decision>>,
}

/// One upsert,
/// optionally acknowledged.
struct Write {
    /// The cache key.
    fingerprint: u64,
    /// The decision to store (`Copy`).
    decision: Decision,
    /// Sent once the upsert has run,
    /// when the caller waits for it.
    applied: Option<SyncSender<()>>,
}

/// One removal of a track's stored decision,
/// answered with whether a row was removed.
struct Forget {
    /// The cache key of the decision to remove.
    fingerprint: u64,
    /// Carries whether a row was removed back to the caller.
    reply: SyncSender<bool>,
}

/// Everything that changes the cache,
/// in the order it was sent.
enum Mutation {
    /// Store or upgrade one decision.
    Write(
        /// The decision to store.
        Write,
    ),
    /// Remove one decision.
    Forget(
        /// The track whose decision to remove.
        Forget,
    ),
}

/// Shared read and mutation queues guarded by one mutex.
struct QueueState {
    /// Pending point reads (served ahead of mutations).
    reads: VecDeque<Read>,
    /// Pending writes and removals in FIFO order.
    writes: VecDeque<Mutation>,
    /// True until the owning `TruePeakService` is dropped.
    open: bool,
}

/// Lock-and-condvar pair shared between the actor thread and the handle.
struct SharedQueues {
    /// Protected queue state.
    state: Mutex<QueueState>,
    /// Wakes the actor on enqueue or shutdown.
    wake: Condvar,
}

/// The handle Kotlin holds as a `jlong`:
/// `Arc<SharedQueues>` is `Send + Sync`.
pub struct TruePeakService {
    /// Shared queue state signaled closed on drop.
    shared: Arc<SharedQueues>,
}

/// What:
///      `impl Drop for TruePeakService`.
///  Close the service when the last Kotlin handle is dropped.
/// Why:
///       The actor thread must stop once no caller can send it work,
///  so dropping the handle clears `open` and wakes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a destructor that signals the worker thread to stop
/// ```
impl Drop for TruePeakService {
    /// What:
    ///      `fn drop(&mut self)`.
    ///  Clear the shared `open` flag and wake the actor.
    /// Why:
    ///       The actor exits only after seeing `open` false and both queues empty,
    ///  so a dropped handle lets the thread finish instead of waiting forever.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// close() { this.shared.open = false; this.shared.wake.notify(); }
    /// ```
    fn drop(&mut self) {
        let mut guard = self
            .shared
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.open = false;
        self.shared.wake.notify_one();
    }
}

/// What:
///      `impl TruePeakService`.
///  The handle Kotlin holds:
///  open,
///  read,
///  write,
///  wait for a write,
///  and remove one decision.
/// Why:
///       Each method queues its request on the shared state and wakes the single actor,
///  so callers never touch the SQLite connection directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TruePeakService { open() {} get() {} put() {} putAndWait() {} forget() {} }
/// ```
impl TruePeakService {
    /// Spawn the synchronous actor thread for `db_path` and return a handle.
    pub(crate) fn open(db_path: String) -> TruePeakService {
        let shared = Arc::new(SharedQueues {
            state: Mutex::new(QueueState {
                reads: VecDeque::new(),
                writes: VecDeque::new(),
                open: true,
            }),
            wake: Condvar::new(),
        });
        let worker_shared = Arc::clone(&shared);
        thread::spawn(move || {
            run(db_path, worker_shared);
        });
        return TruePeakService {
            shared,
        };
    }

    /// Block briefly for one cached decision,
    /// or `None` on miss/closed actor.
    pub(crate) fn get(
        &self,
        fingerprint: u64,
    ) -> Option<Decision> {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        {
            let mut guard = self
                .shared
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if !guard.open {
                return None;
            }
            guard.reads.push_back(Read {
                fingerprint,
                reply: reply_tx,
            });
            self.shared.wake.notify_one();
        }
        return reply_rx.recv().ok().flatten();
    }

    /// Fire-and-forget a decision to the actor.
    pub(crate) fn put(
        &self,
        fingerprint: u64,
        decision: Decision,
    ) {
        let mut guard = self
            .shared
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if !guard.open {
            return;
        }
        guard.writes.push_back(Mutation::Write(Write {
            fingerprint,
            decision,
            applied: None,
        }));
        self.shared.wake.notify_one();
    }

    /// Store a decision and block until the actor has applied it.
    pub(crate) fn put_and_wait(
        &self,
        fingerprint: u64,
        decision: Decision,
    ) {
        let (applied_tx, applied_rx) = mpsc::sync_channel(1);
        {
            let mut guard = self
                .shared
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if !guard.open {
                return;
            }
            guard.writes.push_back(Mutation::Write(Write {
                fingerprint,
                decision,
                applied: Some(applied_tx),
            }));
            self.shared.wake.notify_one();
        }
        let _ = applied_rx.recv();
    }

    /// Remove one track's stored decision and block until it is gone.
    pub(crate) fn forget(
        &self,
        fingerprint: u64,
    ) -> bool {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        {
            let mut guard = self
                .shared
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if !guard.open {
                return false;
            }
            guard.writes.push_back(Mutation::Forget(Forget {
                fingerprint,
                reply: reply_tx,
            }));
            self.shared.wake.notify_one();
        }
        return reply_rx.recv().unwrap_or(false);
    }
}

/// Next request popped under the mutex (strict read bias).
enum NextWork {
    /// Serve one point read ahead of queued mutations.
    Read(
        /// The point-read request waiting on its reply sender.
        Read,
    ),
    /// Apply one queued mutation in FIFO order.
    Mutation(
        /// The write or removal request to run next.
        Mutation,
    ),
    /// Handle dropped and both queues drained.
    Stop,
}

/// Wait for the next read,
/// mutation,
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
        if let Some(mutation) = guard.writes.pop_front() {
            return NextWork::Mutation(mutation);
        }
        if !guard.open {
            return NextWork::Stop;
        }
        guard = shared
            .wake
            .wait(guard)
            .unwrap_or_else(std::sync::PoisonError::into_inner);
    }
}

/// Actor body:
/// open the cache,
/// compute identity,
/// serve reads ahead of mutations until dropped.
fn run(
    db_path: String,
    shared: Arc<SharedQueues>,
) {
    let cache = open_cache(&db_path);
    let identity = default_policy().cache_identity(decoder_stack_id());
    tracing::info!(degraded = cache.is_none(), "truepeak service actor started");
    loop {
        match next_work(&shared) {
            NextWork::Read(request) => {
                let _ = request
                    .reply
                    .send(get(cache.as_ref(), identity, request.fingerprint));
            }
            NextWork::Mutation(mutation) => match mutation {
                Mutation::Write(request) => put(cache.as_ref(), identity, request),
                Mutation::Forget(request) => {
                    let removed = forget(cache.as_ref(), identity, request.fingerprint);
                    let _ = request.reply.send(removed);
                }
            },
            NextWork::Stop => break,
        }
    }
    tracing::info!("truepeak service actor stopped");
}

/// Open the shared decision cache,
/// or `None` on failure (degraded).
fn open_cache(db_path: &str) -> Option<DecisionCache> {
    match DecisionCache::open(db_path) {
        Ok(cache) => return Some(cache),
        Err(error) => {
            tracing::warn!(error = %error, "cache open failed; running degraded");
            return None;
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
    return decision_cache.get(fingerprint, identity).ok().flatten();
}

/// Store one decision;
/// no-op when degraded.
fn put(
    cache: Option<&DecisionCache>,
    identity: CacheIdentity,
    request: Write,
) {
    if let Some(decision_cache) = cache
        && let Err(error) = decision_cache.put(request.fingerprint, identity, &request.decision)
    {
        tracing::warn!(error = %error, "cache put failed; write dropped");
    }
    if let Some(applied) = request.applied {
        let _ = applied.send(());
    }
}

/// Remove one track's row;
/// a degraded run has nothing stored,
/// so nothing is removed.
fn forget(
    cache: Option<&DecisionCache>,
    identity: CacheIdentity,
    fingerprint: u64,
) -> bool {
    let Some(decision_cache) = cache else {
        return false;
    };
    match decision_cache.remove(fingerprint, identity) {
        Ok(removed) => return removed,
        Err(error) => {
            tracing::warn!(error = %error, "cache remove failed; decision kept");
            return false;
        }
    }
}

/// Rebuild a shared reference from the opaque handle,
/// or `None` for the `0` sentinel.
pub(crate) fn service_ref<'a>(handle: jlong) -> Option<&'a TruePeakService> {
    if handle == 0 {
        return None;
    }
    return Some(unsafe { &*(handle as *const TruePeakService) });
}
