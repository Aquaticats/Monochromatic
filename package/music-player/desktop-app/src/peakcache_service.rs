//! The encrypted peak-cache service actor.
//!
//! A dedicated `std::thread` owns the `truepeak_core::PrivacyCacheLibrary`
//! stored under `config_dir/peak-cache/`.
//! Reads drain strictly ahead of writes, and unsaved writes flush automatically
//! ~2 seconds after the last write, at most 10 seconds after the first unsaved write,
//! when unsaved bytes cross the budget threshold, on explicit `Flush`, and on shutdown.
//! No async runtime is required.

/// Import collections for queues, dirty overlay, and known-path sets.
use std::collections::{
    HashMap,
    HashSet,
    VecDeque,
};
/// Import path types for tracks and the cache root folder.
use std::path::{
    Path,
    PathBuf,
};
/// Import synchronization primitives and timeouts for the actor loop.
use std::sync::{
    Arc,
    Condvar,
    Mutex,
};
/// Import bounded reply channel sender.
use std::sync::mpsc::SyncSender;
/// Import thread spawning.
use std::thread;
/// Import duration and instant for debounced automatic saves.
use std::time::{
    Duration,
    Instant,
};

/// Import shared privacy-cache types from `truepeak-core`.
use truepeak_core::{
    CacheIdentity,
    ContentFormat,
    Decision,
    FileReadAt,
    KeystoreAnswer,
    PrivacyCacheLibrary,
    PrivacyCacheListed,
    cache_budget,
    content_id,
};

/// Save debounce delay after the most recent unsaved write (2 seconds).
const SAVE_DEBOUNCE: Duration = Duration::from_secs(2);
/// Maximum time unsaved writes may wait before forcing a save (10 seconds).
const SAVE_MAX_WAIT: Duration = Duration::from_secs(10);

/// Read requests served strictly ahead of writes.
pub(super) enum Read {
    /// Look up one track's cached decision by path.
    GetPath {
        path: PathBuf,
        reply: SyncSender<Option<Decision>>,
    },
    /// Check which of `paths` already carry an exact cached decision.
    KnownPaths {
        paths: Vec<PathBuf>,
        reply: SyncSender<HashSet<PathBuf>>,
    },
    /// Force an immediate flush of all unsaved writes and reply once persisted.
    #[cfg(test)]
    Flush {
        reply: SyncSender<()>,
    },
    /// Seal a selected track path under the working generation's secret.
    SealSelected {
        plaintext: Vec<u8>,
        reply: SyncSender<Option<Vec<u8>>>,
    },
    /// Open a sealed selected track path under any unlocked generation's secret.
    OpenSelected {
        sealed: Vec<u8>,
        reply: SyncSender<Option<Vec<u8>>>,
    },
    /// Compute a keyed opaque 16-byte reference for a file's content.
    OpaqueRef {
        path: PathBuf,
        reply: SyncSender<Option<[u8; 16]>>,
    },
}

/// Fire-and-forget write request storing one track's decision.
pub(super) struct Upsert {
    pub(super) path: PathBuf,
    pub(super) decision: Decision,
}

/// Write queue request variants.
pub(super) enum Write {
    /// Store or upgrade one track's decision.
    PutPath(Upsert),
    /// Rebuild folder time and Opus locks across one complete scanned unit.
    RelockUnit {
        paths: Vec<PathBuf>,
    },
}

/// Shared queues guarded by one mutex and woken by one condition variable.
struct QueueState {
    reads: VecDeque<Read>,
    writes: VecDeque<Write>,
    read_open: bool,
    write_open: bool,
}

/// Lock-and-condvar pair shared between the actor thread and all senders.
struct SharedQueues {
    state: Mutex<QueueState>,
    wake: Condvar,
}

/// Marks the read queue closed when the last `ReadSender` drops.
struct ReadLifetime {
    shared: Arc<SharedQueues>,
}

impl Drop for ReadLifetime {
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
    shared: Arc<SharedQueues>,
}

impl Drop for WriteLifetime {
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
    lifetime: Arc<ReadLifetime>,
}

impl ReadSender {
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
    lifetime: Arc<WriteLifetime>,
}

impl WriteSender {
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
    Read(Read),
    WriteBatch(Vec<Upsert>),
    RelockUnit(Vec<PathBuf>),
    #[cfg(test)]
    FlushBarrier {
        pending_writes: Vec<Upsert>,
        reply: SyncSender<()>,
    },
    SaveTick,
    Stop,
}

/// Spawn the actor thread for `root` (`None` runs degraded with no disk I/O).
    pub(super) fn spawn(
        root: Option<PathBuf>,
        cleanup_legacy: bool,
        test_secret: Option<[u8; 32]>,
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
            run(root, cleanup_legacy, test_secret, shared);
        });
        return (read_tx, write_tx);
    }

/// Wait for the next read, write batch, save deadline, or shutdown.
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

/// Mutable actor state owning the encrypted cache library, dirty read-your-writes overlay, and save schedule.
struct ActorState {
    library: Option<PrivacyCacheLibrary>,
    unlocked: bool,
    /// Decisions queued in `unsaved_*` awaiting the next `save()` (cleared on flush).
    dirty: HashMap<PathBuf, (u64, i128, Decision)>,
    first_dirty: Option<Instant>,
    last_dirty: Option<Instant>,
    test_secret: Option<[u8; 32]>,
}

impl ActorState {
    /// Compute the next automatic save deadline, if unsaved records exist.
    fn save_deadline(&self) -> Option<Instant> {
        let first = self.first_dirty?;
        let last = self.last_dirty.unwrap_or(first);
        let debounce_due = last + SAVE_DEBOUNCE;
        let max_due = first + SAVE_MAX_WAIT;
        return Some(debounce_due.min(max_due));
    }

    /// Ensure the library is unlocked for the given listed tracks.
    fn ensure_unlocked(
        &mut self,
        paths: &[PathBuf],
        listed: &[PrivacyCacheListed],
    ) -> bool {
        let Some(lib) = self.library.as_mut() else {
            return false;
        };
        if self.unlocked {
            return true;
        }
        let answer = match self.test_secret {
            Some(secret) => KeystoreAnswer::Opened(secret),
            None => super::keystore::load_quiet(),
        };
        let outcome = lib.unlock(listed, answer, &mut |idx| {
            let reader = FileReadAt::open(&paths[idx]).ok()?;
            return content_id(&reader, ContentFormat::Opus)
                .ok()
                .map(|pair| return pair.0);
        });
        match outcome {
            Ok(unlocked) => {
                if self.test_secret.is_none()
                    && let Some(secret) = unlocked.reseal
                {
                    let sealed_ok = super::keystore::seal(secret);
                    tracing::debug!(sealed_ok, "peak cache keystore reseal attempt finished");
                }
                tracing::info!(opened = ?unlocked.opened, previous_open = unlocked.previous_open, "peak cache unlocked");
                self.unlocked = true;
                return true;
            }
            Err(error) => {
                tracing::warn!(%error, "peak cache unlock failed; running degraded");
                return false;
            }
        }
    }

    /// Flush unsaved records to disk and clear dirty timestamps and overlay.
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
            tracing::warn!(%error, "encrypted peak cache save failed");
        }
        self.dirty.clear();
        self.first_dirty = None;
        self.last_dirty = None;
    }

    /// Look up one track's cached decision by path, checking the unsaved dirty overlay first.
    fn get_path(
        &mut self,
        path: &Path,
    ) -> Option<Decision> {
        let listed = super::listed_from_path(path)?;
        if let Some((size, mtime_ns, decision)) = self.dirty.get(path)
            && *size == listed.size
            && *mtime_ns == listed.mtime_ns
        {
            return Some(*decision);
        }
        let path_slice = [path.to_path_buf()];
        let listed_slice = [listed];
        if !self.ensure_unlocked(&path_slice, &listed_slice) {
            return None;
        }
        let lib = self.library.as_mut()?;
        let (found, _) = lib.lookup_page(&listed_slice).ok()?;
        return found[0].and_then(|track| return track.measured);
    }

    /// Return the subset of `paths` that already carry a final (non-estimate) decision.
    fn known_paths(
        &mut self,
        paths: &[PathBuf],
    ) -> HashSet<PathBuf> {
        let mut exact: HashSet<PathBuf> = HashSet::new();
        let mut valid_paths: Vec<PathBuf> = Vec::new();
        let mut listed: Vec<PrivacyCacheListed> = Vec::new();
        for path in paths {
            if let Some(item) = super::listed_from_path(path) {
                if let Some((size, mtime_ns, decision)) = self.dirty.get(path)
                    && *size == item.size
                    && *mtime_ns == item.mtime_ns
                    && decision.kind != truepeak_core::DecisionKind::ProbeEstimate
                {
                    exact.insert(path.clone());
                    continue;
                }
                valid_paths.push(path.clone());
                listed.push(item);
            }
        }
        if valid_paths.is_empty() || !self.ensure_unlocked(&valid_paths, &listed) {
            return exact;
        }
        let Some(lib) = self.library.as_mut() else {
            return exact;
        };
        if let Ok((found, _)) = lib.lookup_page(&listed) {
            for (idx, item) in found.into_iter().enumerate() {
                if let Some(track) = item
                    && let Some(decision) = track.measured
                    && decision.kind != truepeak_core::DecisionKind::ProbeEstimate
                {
                    exact.insert(valid_paths[idx].clone());
                }
            }
        }
        return exact;
    }

    /// Store a batch of track decisions, updating locks and saving if unsaved threshold is hit.
    fn put_batch(
        &mut self,
        batch: Vec<Upsert>,
    ) {
        if batch.is_empty() {
            return;
        }
        let mut paths: Vec<PathBuf> = Vec::with_capacity(batch.len());
        let mut listed: Vec<PrivacyCacheListed> = Vec::with_capacity(batch.len());
        let mut decisions: Vec<Decision> = Vec::with_capacity(batch.len());
        for item in batch {
            if let Some(meta) = super::listed_from_path(&item.path) {
                paths.push(item.path);
                listed.push(meta);
                decisions.push(item.decision);
            }
        }
        if paths.is_empty() || !self.ensure_unlocked(&paths, &listed) {
            return;
        }
        let Some(lib) = self.library.as_mut() else {
            return;
        };
        let Ok((found, clusters)) = lib.lookup_page(&listed) else {
            return;
        };
        for idx in 0..paths.len() {
            let cid = match found[idx] {
                Some(track) => track.content,
                None => {
                    let Ok(reader) = FileReadAt::open(&paths[idx]) else {
                        continue;
                    };
                    let Ok((resolved_cid, _)) = content_id(&reader, ContentFormat::from_name(&listed[idx].name)) else {
                        continue;
                    };
                    let _ = lib.resolve(&listed, &clusters, idx, resolved_cid);
                    resolved_cid
                }
            };
            // Respect exact-over-probe precedence against both saved store and dirty overlay.
            let existing_decision = found[idx]
                .and_then(|track| return track.measured)
                .or_else(|| {
                    let (size, mtime_ns, decision) = self.dirty.get(&paths[idx])?;
                    if *size == listed[idx].size && *mtime_ns == listed[idx].mtime_ns {
                        return Some(*decision);
                    }
                    return None;
                });
            let skip = existing_decision.is_some_and(|existing| {
                return existing.kind != truepeak_core::DecisionKind::ProbeEstimate
                    && decisions[idx].kind == truepeak_core::DecisionKind::ProbeEstimate;
            });
            if skip {
                continue;
            }
            if let Ok(Some(next_ver)) = lib.cache_mut().next_measure_version(cid) {
                lib.put_measurement(&listed, &clusters, idx, cid, decisions[idx], next_ver);
                self.dirty.insert(
                    paths[idx].clone(),
                    (listed[idx].size, listed[idx].mtime_ns, decisions[idx]),
                );
            }
        }
        let now = Instant::now();
        let over_threshold = lib.cache().unsaved_bytes() >= lib.cache().unsaved_threshold();
        if self.first_dirty.is_none() {
            self.first_dirty = Some(now);
        }
        self.last_dirty = Some(now);
        if over_threshold {
            self.flush();
        }
    }

    /// Rebuild folder time and Opus locks across one complete scanned unit.
    fn relock_unit(
        &mut self,
        paths: &[PathBuf],
    ) {
        if paths.is_empty() {
            return;
        }
        let mut valid_paths: Vec<PathBuf> = Vec::with_capacity(paths.len());
        let mut listed: Vec<PrivacyCacheListed> = Vec::with_capacity(paths.len());
        for path in paths {
            if let Some(meta) = super::listed_from_path(path) {
                valid_paths.push(path.clone());
                listed.push(meta);
            }
        }
        if valid_paths.is_empty() || !self.ensure_unlocked(&valid_paths, &listed) {
            return;
        }
        let Some(lib) = self.library.as_mut() else {
            return;
        };
        let mut fresh: Vec<bool> = Vec::with_capacity(listed.len());
        let mut contents: Vec<Option<u128>> = Vec::with_capacity(listed.len());
        for (idx, path) in valid_paths.iter().enumerate() {
            let format = ContentFormat::from_name(&listed[idx].name);
            let cid = FileReadAt::open(path)
                .ok()
                .and_then(|reader| {
                    return content_id(&reader, format)
                        .ok()
                        .map(|pair| return pair.0);
                });
            fresh.push(format == ContentFormat::Opus && cid.is_some());
            contents.push(cid);
        }
        match lib.relock(&listed, &fresh, &contents) {
            Ok(written) => {
                tracing::debug!(tracks = listed.len(), written, "rebuilt unit locks");
            }
            Err(error) => {
                tracing::warn!(%error, tracks = listed.len(), "failed to rebuild unit locks");
            }
        }
    }

    /// Seal a selected track path using the working generation's secret.
    fn seal_selected(
        &self,
        plaintext: &[u8],
    ) -> Option<Vec<u8>> {
        if !self.unlocked {
            return None;
        }
        return self.library.as_ref()?.seal_session_selected(plaintext);
    }

    /// Open a sealed selected track path using any open generation's secret.
    fn open_selected(
        &self,
        sealed: &[u8],
    ) -> Option<Vec<u8>> {
        if !self.unlocked {
            return None;
        }
        return self.library.as_ref()?.open_session_selected(sealed);
    }

    /// Compute a keyed opaque reference for a file's content.
    fn opaque_ref(
        &mut self,
        path: &Path,
    ) -> Option<[u8; 16]> {
        let listed = super::listed_from_path(path)?;
        let path_slice = [path.to_path_buf()];
        let listed_slice = [listed];
        if !self.ensure_unlocked(&path_slice, &listed_slice) {
            return None;
        }
        let format = ContentFormat::from_name(&listed_slice[0].name);
        let reader = FileReadAt::open(path).ok()?;
        let (cid, _) = content_id(&reader, format).ok()?;
        return self.library.as_ref()?.opaque_ref(cid);
    }
}

/// Open the encrypted cache library at `root`.
fn open_library(
    root: Option<PathBuf>,
    cleanup_legacy: bool,
    identity: CacheIdentity,
) -> Option<PrivacyCacheLibrary> {
    let Some(cache_dir) = root else {
        tracing::debug!("no cache root; running degraded (no persistence)");
        return None;
    };
    if cleanup_legacy && let Some(parent) = cache_dir.parent() {
        super::cleanup_legacy_plain_caches(parent);
    }
    let (cap, transient) = cache_budget::current();
    match PrivacyCacheLibrary::open(&cache_dir, identity, cap, transient) {
        Ok(lib) => return Some(lib),
        Err(error) => {
            tracing::warn!(path = %cache_dir.display(), %error, "encrypted peak cache open failed; running degraded");
            return None;
        }
    }
}

/// Actor loop serving reads strictly ahead of writes and flushing automatically.
fn run(
    root: Option<PathBuf>,
    cleanup_legacy: bool,
    test_secret: Option<[u8; 32]>,
    shared: Arc<SharedQueues>,
) {
    let identity = super::cache_identity();
    let library = open_library(root, cleanup_legacy, identity);
    let mut actor = ActorState {
        library,
        unlocked: false,
        dirty: HashMap::new(),
        first_dirty: None,
        last_dirty: None,
        test_secret,
    };
    tracing::info!(degraded = actor.library.is_none(), "encrypted peak cache actor started");
    loop {
        match next_work(&shared, actor.save_deadline()) {
            NextWork::Read(request) => match request {
                Read::GetPath {
                    path,
                    reply,
                } => {
                    let _ = reply.send(actor.get_path(&path));
                }
                Read::KnownPaths {
                    paths,
                    reply,
                } => {
                    let _ = reply.send(actor.known_paths(&paths));
                }
                #[cfg(test)]
                Read::Flush {
                    reply,
                } => {
                    actor.flush();
                    let _ = reply.send(());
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
                Read::OpaqueRef {
                    path,
                    reply,
                } => {
                    let _ = reply.send(actor.opaque_ref(&path));
                }
            },
            NextWork::WriteBatch(batch) => actor.put_batch(batch),
            #[cfg(test)]
            NextWork::FlushBarrier {
                pending_writes,
                reply,
            } => {
                if !pending_writes.is_empty() {
                    actor.put_batch(pending_writes);
                }
                actor.flush();
                let _ = reply.send(());
            }
            NextWork::RelockUnit(paths) => actor.relock_unit(&paths),
            NextWork::SaveTick => actor.flush(),
            NextWork::Stop => {
                actor.flush();
                break;
            }
        }
    }
    tracing::info!("encrypted peak cache actor stopped");
}

/// Unit tests for the encrypted peak-cache actor.
#[cfg(test)]
#[path = "peakcache_service_tests.rs"]
mod tests;
