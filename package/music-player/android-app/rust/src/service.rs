//! The native encrypted true-peak cache service actor for Android.
//!
//! Kotlin holds one opaque `jlong` handle to a `TruePeakService`.
//! The service owns a dedicated `std::thread` holding `truepeak_core::PrivacyCacheLibrary`
//! under `filesDir/peak-cache/`.
//! Reads drain ahead of writes, with a dirty read-your-writes overlay and debounced saves
//! (~2 seconds after the last write, at most 10 seconds after the first unsaved write,
//! when unsaved bytes cross the threshold, on explicit `Flush`, and on shutdown).
//! On open, legacy plain `decisions.db*` and `track-durations*.tsv*` files are deleted
//! ("delete and re-measure").

/// Import collections for queues and the unsaved dirty overlay.
use std::collections::{
    HashMap,
    VecDeque,
};
/// Import path types for the cache root directory.
use std::path::{
    Path,
    PathBuf,
};
/// Import bounded reply channel primitives.
use std::sync::mpsc::{
    self,
    SyncSender,
};
/// Import synchronization primitives shared between the handle and actor thread.
use std::sync::{
    Arc,
    Condvar,
    Mutex,
};
/// Import OS thread spawning.
use std::thread;
/// Import timing types for debounced automatic saves.
use std::time::{
    Duration,
    Instant,
};

/// Import JNI 64-bit pointer handle type.
use jni::sys::jlong;

/// Import shared encrypted peak-cache types from `truepeak-core`.
use truepeak_core::{
    CacheIdentity,
    Decision,
    DecisionKind,
    KeystoreAnswer,
    PrivacyCacheLibrary,
    PrivacyCacheListed,
    cache_budget,
    default_policy,
    stack_id,
};

/// A stable text description of the Android decode stack that produces the PCM the meter reads.
const DECODER_STACK_DESCRIPTION: &str = "android:symphonia-0.6+opus-rev-5598766+f32le";
/// Save debounce delay after the most recent unsaved write (2 seconds).
const SAVE_DEBOUNCE: Duration = Duration::from_secs(2);
/// Maximum wait before unsaved writes are forced to disk (10 seconds).
const SAVE_MAX_WAIT: Duration = Duration::from_secs(10);

/// Hash the decoder-stack description with the shared crate's `stack_id`.
fn decoder_stack_id() -> u64 {
    return stack_id(DECODER_STACK_DESCRIPTION);
}

/// Build a `PrivacyCacheListed` entry from JNI metadata arguments.
pub(crate) fn listed_entry(
    folder: String,
    name: String,
    size: u64,
    mtime_ns: i128,
) -> PrivacyCacheListed {
    let folders = if folder.is_empty() {
        Vec::new()
    } else {
        vec![folder]
    };
    return PrivacyCacheListed {
        folder: folders,
        name,
        size,
        mtime_ns,
        btime_ns: None,
    };
}

/// Stable in-memory key for the dirty overlay (never persisted to disk).
fn dirty_key(listed: &PrivacyCacheListed) -> String {
    let folder = listed.folder.last().map_or("", String::as_str);
    return format!("{folder}\0{}", listed.name);
}

/// Read requests served ahead of queued mutations.
enum Read {
    Get {
        listed: PrivacyCacheListed,
        reply: SyncSender<Option<Decision>>,
    },
    SealSelected {
        plaintext: Vec<u8>,
        reply: SyncSender<Option<Vec<u8>>>,
    },
    OpenSelected {
        sealed: Vec<u8>,
        reply: SyncSender<Option<Vec<u8>>>,
    },
    TakeReseal {
        reply: SyncSender<Option<[u8; 32]>>,
    },
    Flush {
        reply: SyncSender<()>,
    },
}

/// One write storing a resolved decision and its content ID.
struct Write {
    listed: PrivacyCacheListed,
    content_id: u128,
    decision: Decision,
    applied: Option<SyncSender<()>>,
}

/// One removal writing a `Forgotten` tombstone for a track.
struct Forget {
    listed: PrivacyCacheListed,
    content_id: u128,
    reply: SyncSender<bool>,
}

/// Queued cache mutation variants.
enum Mutation {
    Write(Write),
    Forget(Forget),
}

/// Shared read and mutation queues guarded by one mutex.
struct QueueState {
    reads: VecDeque<Read>,
    writes: VecDeque<Mutation>,
    open: bool,
}

/// Lock-and-condvar pair shared between the actor thread and handle.
struct SharedQueues {
    state: Mutex<QueueState>,
    wake: Condvar,
}

/// Handle Kotlin holds as a `jlong` (`Arc<SharedQueues>` is `Send + Sync`).
pub struct TruePeakService {
    shared: Arc<SharedQueues>,
}

impl Drop for TruePeakService {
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

impl TruePeakService {
    /// Spawn the actor thread for `cache_root` with the normalized keystore answer from Kotlin.
    pub(crate) fn open(
        cache_root: String,
        keystore: KeystoreAnswer,
    ) -> TruePeakService {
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
            run(PathBuf::from(cache_root), keystore, worker_shared);
        });
        return TruePeakService {
            shared,
        };
    }

    /// Look up one track's cached decision without decoding.
    pub(crate) fn get(
        &self,
        listed: PrivacyCacheListed,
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
            guard.reads.push_back(Read::Get {
                listed,
                reply: reply_tx,
            });
            self.shared.wake.notify_one();
        }
        return reply_rx.recv().ok().flatten();
    }

    /// Queue a decision write (fire-and-forget when `wait` is false).
    pub(crate) fn put(
        &self,
        listed: PrivacyCacheListed,
        content_id: u128,
        decision: Decision,
        wait: bool,
    ) {
        let (applied_tx, applied_rx) = if wait {
            let (tx, rx) = mpsc::sync_channel(1);
            (Some(tx), Some(rx))
        } else {
            (None, None)
        };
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
                listed,
                content_id,
                decision,
                applied: applied_tx,
            }));
            self.shared.wake.notify_one();
        }
        if let Some(rx) = applied_rx {
            let _ = rx.recv();
        }
    }

    /// Write a `Forgotten` tombstone for a track so the next resolve re-measures it.
    pub(crate) fn forget(
        &self,
        listed: PrivacyCacheListed,
        content_id: u128,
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
                listed,
                content_id,
                reply: reply_tx,
            }));
            self.shared.wake.notify_one();
        }
        return reply_rx.recv().unwrap_or(false);
    }

    /// Seal selected-track bytes under the working generation's secret.
    pub(crate) fn seal_selected(
        &self,
        plaintext: Vec<u8>,
    ) -> Option<Vec<u8>> {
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
            guard.reads.push_back(Read::SealSelected {
                plaintext,
                reply: reply_tx,
            });
            self.shared.wake.notify_one();
        }
        return reply_rx.recv().ok().flatten();
    }

    /// Open sealed selected-track bytes under any unlocked generation's secret.
    pub(crate) fn open_selected(
        &self,
        sealed: Vec<u8>,
    ) -> Option<Vec<u8>> {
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
            guard.reads.push_back(Read::OpenSelected {
                sealed,
                reply: reply_tx,
            });
            self.shared.wake.notify_one();
        }
        return reply_rx.recv().ok().flatten();
    }

    /// Fetch once any secret that `PrivacyCacheLibrary::unlock` asked Kotlin to seal.
    pub(crate) fn take_reseal(&self) -> Option<[u8; 32]> {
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
            guard.reads.push_back(Read::TakeReseal {
                reply: reply_tx,
            });
            self.shared.wake.notify_one();
        }
        return reply_rx.recv().ok().flatten();
    }

    /// Drain queued mutations and flush all unsaved records to disk.
    pub(crate) fn flush(&self) {
        let (reply_tx, reply_rx) = mpsc::sync_channel(1);
        {
            let mut guard = self
                .shared
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if !guard.open {
                return;
            }
            guard.reads.push_back(Read::Flush {
                reply: reply_tx,
            });
            self.shared.wake.notify_one();
        }
        let _ = reply_rx.recv();
    }
}

/// Next event popped from the actor queues or save timer.
enum NextWork {
    Read(Read),
    Mutation(Mutation),
    FlushBarrier {
        pending: Vec<Mutation>,
        reply: SyncSender<()>,
    },
    SaveTick,
    Stop,
}

/// Wait for the next read, mutation, flush barrier, save deadline, or shutdown.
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

/// Delete legacy unencrypted SQLite and plain duration files ("delete and re-measure").
fn cleanup_legacy_plain_files(files_dir: &Path) {
    let legacy = [
        "decisions.db",
        "decisions.db-wal",
        "decisions.db-shm",
        "track-durations.tsv",
        "track-durations.tsv.tmp",
        "track-durations-v2.tsv",
        "track-durations-v2.tsv.tmp",
    ];
    for name in legacy {
        let candidate = files_dir.join(name);
        if candidate.exists() {
            match std::fs::remove_file(&candidate) {
                Ok(()) => tracing::info!(path = %candidate.display(), "deleted legacy plain cache file"),
                Err(error) => tracing::warn!(path = %candidate.display(), %error, "failed to delete legacy plain cache file"),
            }
        }
    }
}

/// Mutable state owned exclusively by the actor thread.
struct ActorState {
    library: Option<PrivacyCacheLibrary>,
    unlocked: bool,
    keystore: KeystoreAnswer,
    pending_reseal: Option<[u8; 32]>,
    dirty: HashMap<String, (u64, i128, Option<Decision>)>,
    first_dirty: Option<Instant>,
    last_dirty: Option<Instant>,
}

impl ActorState {
    fn save_deadline(&self) -> Option<Instant> {
        let first = self.first_dirty?;
        let last = self.last_dirty.unwrap_or(first);
        return Some((last + SAVE_DEBOUNCE).min(first + SAVE_MAX_WAIT));
    }

    fn ensure_unlocked(
        &mut self,
        view: &[PrivacyCacheListed],
    ) -> bool {
        let Some(lib) = self.library.as_mut() else {
            return false;
        };
        if self.unlocked {
            return true;
        }
        let outcome = lib.unlock(view, self.keystore, &mut |_| return None);
        match outcome {
            Ok(unlocked) => {
                if let Some(secret) = unlocked.reseal {
                    self.pending_reseal = Some(secret);
                }
                tracing::info!(
                    opened = ?unlocked.opened,
                    previous_open = unlocked.previous_open,
                    "android encrypted peak cache unlocked"
                );
                self.unlocked = true;
                return true;
            }
            Err(error) => {
                tracing::warn!(%error, "android encrypted peak cache unlock failed; running degraded");
                return false;
            }
        }
    }

    fn flush(&mut self) {
        if !self.unlocked {
            return;
        }
        let Some(lib) = self.library.as_mut() else {
            return;
        };
        if lib.cache().unsaved_bytes() == 0 {
            self.dirty.clear();
            self.first_dirty = None;
            self.last_dirty = None;
            return;
        }
        if let Err(error) = lib.save() {
            tracing::warn!(%error, "android encrypted peak cache save failed");
        }
        self.dirty.clear();
        self.first_dirty = None;
        self.last_dirty = None;
    }

    fn mark_dirty(&mut self) {
        let now = Instant::now();
        if self.first_dirty.is_none() {
            self.first_dirty = Some(now);
        }
        self.last_dirty = Some(now);
        let over_threshold = self
            .library
            .as_ref()
            .is_some_and(|lib| return lib.cache().unsaved_bytes() >= lib.cache().unsaved_threshold());
        if over_threshold {
            self.flush();
        }
    }

    fn get(
        &mut self,
        listed: &PrivacyCacheListed,
    ) -> Option<Decision> {
        let key = dirty_key(listed);
        if let Some((size, mtime_ns, maybe_decision)) = self.dirty.get(&key)
            && *size == listed.size
            && *mtime_ns == listed.mtime_ns
        {
            return *maybe_decision;
        }
        let view = std::slice::from_ref(listed);
        if !self.ensure_unlocked(view) {
            return None;
        }
        let lib = self.library.as_mut()?;
        let (found, _) = lib.lookup_page(view).ok()?;
        return found[0].and_then(|track| return track.measured);
    }

    fn put(
        &mut self,
        request: Write,
    ) {
        let view = std::slice::from_ref(&request.listed);
        if self.ensure_unlocked(view)
            && let Some(lib) = self.library.as_mut()
            && let Ok((found, clusters)) = lib.lookup_page(view)
        {
            let key = dirty_key(&request.listed);
            let existing = found[0]
                .and_then(|track| return track.measured)
                .or_else(|| {
                    let (size, mtime_ns, dec) = self.dirty.get(&key)?;
                    if *size == request.listed.size && *mtime_ns == request.listed.mtime_ns {
                        return *dec;
                    }
                    return None;
                });
            let skip = existing.is_some_and(|prev| {
                return prev.kind != DecisionKind::ProbeEstimate
                    && request.decision.kind == DecisionKind::ProbeEstimate;
            });
            if !skip {
                if found[0].is_none() {
                    let _ = lib.resolve(view, &clusters, 0, request.content_id);
                }
                if let Ok(Some(next_ver)) = lib.cache_mut().next_measure_version(request.content_id) {
                    lib.put_measurement(
                        view,
                        &clusters,
                        0,
                        request.content_id,
                        request.decision,
                        next_ver,
                    );
                    self.dirty.insert(
                        key,
                        (request.listed.size, request.listed.mtime_ns, Some(request.decision)),
                    );
                    self.mark_dirty();
                }
            }
        }
        if let Some(applied) = request.applied {
            let _ = applied.send(());
        }
    }

    fn forget(
        &mut self,
        request: &Forget,
    ) -> bool {
        let view = std::slice::from_ref(&request.listed);
        if !self.ensure_unlocked(view) {
            return false;
        }
        let Some(lib) = self.library.as_mut() else {
            return false;
        };
        let Ok((_, clusters)) = lib.lookup_page(view) else {
            return false;
        };
        let Ok(Some(next_ver)) = lib.cache_mut().next_measure_version(request.content_id) else {
            return false;
        };
        lib.cache_mut()
            .forget_measurement(view, &clusters, 0, request.content_id, next_ver);
        self.dirty.insert(
            dirty_key(&request.listed),
            (request.listed.size, request.listed.mtime_ns, None),
        );
        self.mark_dirty();
        return true;
    }

    fn apply_mutation(
        &mut self,
        mutation: Mutation,
    ) {
        match mutation {
            Mutation::Write(request) => self.put(request),
            Mutation::Forget(request) => {
                let removed = self.forget(&request);
                let _ = request.reply.send(removed);
            }
        }
    }

    fn seal_selected(
        &mut self,
        plaintext: &[u8],
    ) -> Option<Vec<u8>> {
        if !self.unlocked && !self.ensure_unlocked(&[]) {
            return None;
        }
        return self.library.as_ref()?.seal_session_selected(plaintext);
    }

    fn open_selected(
        &mut self,
        sealed: &[u8],
    ) -> Option<Vec<u8>> {
        if !self.unlocked && !self.ensure_unlocked(&[]) {
            return None;
        }
        return self.library.as_ref()?.open_session_selected(sealed);
    }
}

/// Open the encrypted cache library at `cache_root`.
fn open_library(
    cache_root: &Path,
    identity: CacheIdentity,
) -> Option<PrivacyCacheLibrary> {
    if let Some(files_dir) = cache_root.parent() {
        cleanup_legacy_plain_files(files_dir);
    }
    let (cap, transient) = cache_budget::current();
    match PrivacyCacheLibrary::open(cache_root, identity, cap, transient) {
        Ok(lib) => return Some(lib),
        Err(error) => {
            tracing::warn!(path = %cache_root.display(), %error, "android encrypted cache open failed; running degraded");
            return None;
        }
    }
}

/// Actor loop serving reads ahead of mutations and debouncing saves.
fn run(
    cache_root: PathBuf,
    keystore: KeystoreAnswer,
    shared: Arc<SharedQueues>,
) {
    let identity = default_policy().cache_identity(decoder_stack_id());
    let library = open_library(&cache_root, identity);
    let mut actor = ActorState {
        library,
        unlocked: false,
        keystore,
        pending_reseal: None,
        dirty: HashMap::new(),
        first_dirty: None,
        last_dirty: None,
    };
    tracing::info!(degraded = actor.library.is_none(), "truepeak service actor started");
    loop {
        match next_work(&shared, actor.save_deadline()) {
            NextWork::Read(request) => match request {
                Read::Get {
                    listed,
                    reply,
                } => {
                    let _ = reply.send(actor.get(&listed));
                }
                Read::SealSelected {
                    plaintext,
                    reply,
                } => {
                    let _ = reply.send(actor.seal_selected(&plaintext));
                }
                Read::OpenSelected {
                    sealed,
                    reply,
                } => {
                    let _ = reply.send(actor.open_selected(&sealed));
                }
                Read::TakeReseal {
                    reply,
                } => {
                    let _ = reply.send(actor.pending_reseal.take());
                }
                Read::Flush {
                    reply,
                } => {
                    actor.flush();
                    let _ = reply.send(());
                }
            },
            NextWork::Mutation(mutation) => actor.apply_mutation(mutation),
            NextWork::FlushBarrier {
                pending,
                reply,
            } => {
                for mutation in pending {
                    actor.apply_mutation(mutation);
                }
                actor.flush();
                let _ = reply.send(());
            }
            NextWork::SaveTick => actor.flush(),
            NextWork::Stop => {
                actor.flush();
                break;
            }
        }
    }
    tracing::info!("truepeak service actor stopped");
}

/// Rebuild a shared reference from the opaque handle, or `None` for the `0` sentinel.
pub(crate) fn service_ref<'a>(handle: jlong) -> Option<&'a TruePeakService> {
    if handle == 0 {
        return None;
    }
    return Some(unsafe { &*(handle as *const TruePeakService) });
}
