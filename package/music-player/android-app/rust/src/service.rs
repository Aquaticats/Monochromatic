//! The native encrypted true-peak cache service handle for Android.
//!
//! Kotlin holds one opaque `jlong` handle to a `TruePeakService`.
//! The handle queues reads and mutations for the actor thread that owns the
//! `truepeak_core::PrivacyCacheLibrary` under `filesDir/peak-cache/`.
//! The actor state lives in `service_actor.rs`,
//! and its event loop lives in `service_run.rs`.
//! Reads drain ahead of writes,
//! with a dirty read-your-writes overlay and debounced saves
//! (~2 seconds after the last write,
//! at most 10 seconds after the first unsaved write,
//! when unsaved bytes cross the threshold,
//! on explicit `Flush`,
//! and on shutdown).
//! On open,
//! legacy plain `decisions.db*` and `track-durations*.tsv*` files are deleted
//! ("delete and re-measure").

/// Import the double-ended queue that holds pending reads and mutations.
use std::collections::VecDeque;
/// Import the bounded reply channel sender used by queued requests.
use std::sync::mpsc::SyncSender;
/// Import synchronization primitives shared between the handle and actor thread.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// Import the shared ownership,
/// condition variable and mutex used between the handle and actor thread.
use std::sync::{
    Arc,
    Condvar,
    Mutex,
};

/// Import JNI 64-bit pointer handle type.
use jni::sys::jlong;

/// Import shared encrypted peak-cache types from `truepeak-core`.
use truepeak_core::{
    Decision,
    GainsOfTracksReader,
    PrivacyCacheListed,
    track_gain_key,
};

/// Import the Android view payload the actor stores for lock recovery.
use crate::service_views::ViewPayload;
/// Import the quiet keystore call outcome carried back by worker answers.
use crate::service_keystore::KeystoreCallOutcome;

/// Handle methods that queue requests for the actor.
#[path = "service_handle.rs"]
mod handle;
/// Handle method that queues the memory limit change without waiting for a reply.
#[path = "service_handle_memory.rs"]
mod handle_memory;
/// Handle methods that queue page reads for the actor.
#[path = "service_handle_pages.rs"]
mod handle_pages;
/// Handle methods that queue view,
/// track,
/// selection and flush requests for the actor.
#[path = "service_handle_requests.rs"]
mod handle_requests;

/// One page answer:
/// the per-row cached decisions
/// and whether the page fit one read.
pub(crate) struct PageReply {
    /// Cached decisions in page order,
    /// empty when the caller gets no rows.
    pub(crate) decisions: Vec<Option<Decision>>,
    /// True when every page record came in one read.
    pub(crate) whole_page: bool,
}

/// What:
///     `StartableRequest` names the tracks that can start next without copying whole pages.
/// Why:
///     The player sends it on every scroll and start,
///     so it holds page identities and only the visible rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartableRequest = {
///   saved: string | null; playingPage: string | null; openPage: string | null;
///   visiblePage: string[]; visibleSearch: string[];
/// };
/// ```
#[derive(Clone, Debug)]
pub(crate) struct StartableRequest {
    /// Saved or selected track address,
    /// or None when nothing is selected.
    pub(crate) saved: Option<String>,
    /// Page identity of the folder being played,
    /// or None when no track is playing.
    pub(crate) playing_page: Option<String>,
    /// Page identity of the open page,
    /// or None when none is open.
    pub(crate) open_page: Option<String>,
    /// Track addresses of the visible open-page rows,
    /// at most one screenful.
    pub(crate) visible_page: Vec<String>,
    /// Track addresses of the visible Search result rows,
    /// at most one screenful.
    pub(crate) visible_search: Vec<String>,
}

/// What:
///     `SelectedOpenState` is the three-way answer to opening sealed selected-track bytes:
///     the opened plaintext,
///     still locked for now,
///     or unlocked with no retained secret that opens those bytes.
/// Why:
///     "locked for now" and "nothing saved" must stay different answers from this call to the app.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SelectedOpenState =
///   | { kind: "opened"; plaintext: Uint8Array }
///   | { kind: "locked" }
///   | { kind: "unusable" };
/// ```
pub(crate) enum SelectedOpenState {
    /// The cache opened the bytes with a retained generation secret.
    Opened(
        /// Plaintext bytes the sealed selection carried.
        Vec<u8>,
    ),
    /// The cache is not unlocked yet,
    /// so no answer whether the bytes open exists.
    Locked,
    /// The cache is unlocked and no retained generation secret opens the bytes.
    Unusable,
}

/// Read requests served ahead of queued mutations.
pub(crate) enum Read {
    /// Look up one track's cached decision.
    Get {
        /// Unit view the track belongs to.
        unit: String,
        /// Track metadata that forms the cache lookup key.
        listed: PrivacyCacheListed,
        /// One-slot reply channel for the cached decision.
        reply: SyncSender<Option<Decision>>,
    },
    /// Look up a page's cached decisions in one view read.
    GetPage {
        /// Unit view the page belongs to.
        unit: String,
        /// Page rows in page order.
        listed: Vec<PrivacyCacheListed>,
        /// Visible screen position and row count,
        /// or `None` for a sweep asking for the whole page.
        screen: Option<(usize, usize)>,
        /// One-slot reply channel for the page answer.
        reply: SyncSender<PageReply>,
    },
    /// Look up the rows around one screen for read ahead.
    PageAhead {
        /// Unit view the page belongs to.
        unit: String,
        /// Page rows in page order.
        listed: Vec<PrivacyCacheListed>,
        /// Visible screen position and row count.
        screen: Option<(usize, usize)>,
        /// One-slot reply channel for the page answer.
        reply: SyncSender<PageReply>,
    },
    /// Register one view's metadata and attempt to unlock with its locks and opener.
    RegisterView {
        /// View metadata,
        /// content URIs,
        /// and descriptor opener.
        payload: ViewPayload,
        /// One-slot reply channel for whether the library is unlocked.
        reply: SyncSender<bool>,
    },
    /// Seal the selected track's plaintext under the working secret.
    SealSelected {
        /// Selected-track bytes to seal.
        plaintext: Vec<u8>,
        /// One-slot reply channel for the sealed bytes.
        reply: SyncSender<Option<Vec<u8>>>,
    },
    /// Open the selected track's sealed bytes under any unlocked secret.
    OpenSelected {
        /// Sealed selected-track bytes to open.
        sealed: Vec<u8>,
        /// Whether a locked cache holds the reply until the cache unlocks or the keystore settles.
        wait_for_unlock: bool,
        /// One-slot reply channel for the three-way opening answer.
        reply: SyncSender<SelectedOpenState>,
    },
    /// Tell the actor an unseen folder walk ended and try the whole listing's locks once more.
    WalkEnded {
        /// Unit identity whose unseen walk ended.
        unit: String,
    },
    /// Wait until the cache unlocks or the keystore settles without unlocking it.
    AwaitUnlocked {
        /// One-slot reply channel carrying whether the cache is unlocked.
        reply: SyncSender<bool>,
    },
    /// Drain queued mutations and save all unsaved records to disk.
    Flush {
        /// One-slot reply channel signalled after the flush completes.
        reply: SyncSender<()>,
    },
    /// A worker's quiet outcome to the service's first keystore ask.
    KeystoreInitialAnswer {
        /// Identifier of the first quiet ask this outcome belongs to.
        id: u64,
        /// Quiet keystore outcome read on the worker thread.
        outcome: KeystoreCallOutcome,
    },
    /// A worker's quiet outcome to one scheduled keystore retry.
    KeystoreRetryAnswer {
        /// Attempt number the retry schedule marked in flight.
        attempt: u64,
        /// Quiet keystore outcome read on the worker thread.
        outcome: KeystoreCallOutcome,
    },
    /// A worker's quiet outcome to one late retry after the window ended while the call still ran.
    KeystoreLateAnswer {
        /// Attempt number the actor marked in flight for this late call.
        attempt: u64,
        /// Quiet keystore outcome read on the worker thread.
        outcome: KeystoreCallOutcome,
    },
    /// A worker's result from sealing one recovered secret.
    KeystoreSealFinished {
        /// Attempt number the actor marked in flight for this seal.
        attempt: u64,
        /// Secret the worker tried to seal.
        secret: [u8; 32],
        /// Whether the platform keystore wrote the new seal.
        sealed: bool,
    },
    /// Levels read from the music folder facts file,
    /// recorded without a reply.
    MusicFolderLevels {
        /// Levels to record in the shared gain table.
        levels: Vec<crate::service_actor_music_folder::MusicFolderLevel>,
    },
    /// Tracks whose music-folder level left the facts and must leave the table.
    MusicFolderForgotten {
        /// Track addresses whose old levels must be removed.
        uris: Vec<String>,
    },
    /// The player's startable tracks,
    /// sent without a reply.
    SetStartableTracks {
        /// Named pages plus the saved track and visible rows that can start next.
        request: StartableRequest,
    },
    /// The memory limit for the cache and gain table,
    /// sent without a reply.
    SetMemoryLimit {
        /// Chosen whole megabytes,
        /// or `None` for Automatic.
        megabytes: Option<usize>,
    },
    /// A host-test hold that keeps the actor busy until the test drops its release sender.
    #[cfg(test)]
    Hold {
        /// Signal sent once the actor has entered the hold.
        started: SyncSender<()>,
        /// Receiving end closed when the test releases the actor.
        release: std::sync::mpsc::Receiver<()>,
    },
}

/// One write storing a resolved decision and its content ID.
pub(crate) struct Write {
    /// Unit view the track belongs to.
    pub(crate) unit: String,
    /// Track metadata that forms the cache lookup key.
    pub(crate) listed: PrivacyCacheListed,
    /// The track's 128-bit content ID used for measurement versioning.
    pub(crate) content_id: u128,
    /// The resolved decision to store.
    pub(crate) decision: Decision,
    /// Optional reply channel signalled after the write is applied.
    pub(crate) applied: Option<SyncSender<()>>,
}

/// What:
///     `FolderLockReport` carries one finished folder's path components and files from the listing
///     to the actor's early time-lock attempt.
/// Why:
///     The actor needs only names,
///     sizes and times to try a folder's time locks without opening music.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderLockReport = { folder: string[]; files: PrivacyCacheListed[] };
/// ```
pub(crate) struct FolderLockReport {
    /// Folder path components relative to the library unit;
    /// empty means the unit root.
    pub(crate) folder: Vec<String>,
    /// Files the listing found in this folder.
    pub(crate) files: Vec<PrivacyCacheListed>,
}

/// One removal writing a `Forgotten` tombstone for a track.
pub(crate) struct Forget {
    /// Unit view the track belongs to.
    pub(crate) unit: String,
    /// Track metadata that forms the cache lookup key.
    pub(crate) listed: PrivacyCacheListed,
    /// The track's 128-bit content ID used for measurement versioning.
    pub(crate) content_id: u128,
    /// One-slot reply channel for whether the tombstone was applied.
    pub(crate) reply: SyncSender<bool>,
}

/// Queued cache mutation variants.
pub(crate) enum Mutation {
    /// Queue a decision write for the actor thread.
    Write(
        /// Decision write payload.
        Write,
    ),
    /// Queue a `Forgotten` tombstone for the actor thread.
    Forget(
        /// Tombstone payload.
        Forget,
    ),
    /// Append locks for one registered unit view after its lookups.
    FinishView {
        /// Unit view whose lookups finished.
        unit: String,
        /// One-slot reply channel for how many lock records were written.
        reply: SyncSender<u64>,
    },
}

/// Shared read and mutation queues guarded by one mutex.
pub(crate) struct QueueState {
    /// Reads served ahead of queued mutations.
    pub(crate) reads: VecDeque<Read>,
    /// Mutations waiting for the actor thread.
    pub(crate) writes: VecDeque<Mutation>,
    /// Finished folder reports waiting for an early time-lock attempt.
    pub(crate) folder_locks: VecDeque<FolderLockReport>,
    /// Whether the handle still accepts new work.
    pub(crate) open: bool,
}

/// Lock-and-condvar pair shared between the actor thread and handle.
pub(crate) struct SharedQueues {
    /// Guarded queue state.
    pub(crate) state: Mutex<QueueState>,
    /// Wakeup signal for the actor thread.
    pub(crate) wake: Condvar,
    /// Whether the actor last reported the cache unlocked;
    /// read lock-free by the JNI handle.
    pub(crate) cache_open: AtomicBool,
}

/// Shared queue construction and worker answer delivery.
impl SharedQueues {
    /// What:
    ///     `SharedQueues::new` builds an open queue with no pending reads or mutations.
    /// Why:
    ///     the handle and actor thread share one queue value from service start.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): SharedQueues { return { state: { reads: [], writes: [], open: true }, wake: new Condvar() }; }
    /// ```
    pub(crate) fn new() -> Self {
        return Self {
            state: Mutex::new(QueueState {
                reads: VecDeque::new(),
                writes: VecDeque::new(),
                folder_locks: VecDeque::new(),
                open: true,
            }),
            wake: Condvar::new(),
            cache_open: AtomicBool::new(false),
        };
    }

    /// What:
    ///     `push_read` appends one read request from a worker or test and wakes the actor thread.
    /// Why:
    ///     keystore worker answers enter the actor through the same read queue as other reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pushRead(read: Read): void { const guard = this.state.lock(); guard.reads.push(read); this.wake.notifyOne(); }
    /// ```
    pub(crate) fn push_read(
        &self,
        read: Read,
    ) {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.reads.push_back(read);
        self.wake.notify_one();
    }

    /// What:
    ///     `is_cache_open` reports whether the last actor step left the cache unlocked.
    /// Why:
    ///     A folder report then costs nothing,
    ///     and the JNI entry can answer before reading arrays.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isCacheOpen(): boolean { return this.cacheOpen.load(); }
    /// ```
    pub(crate) fn is_cache_open(&self) -> bool {
        return self.cache_open.load(Ordering::Acquire);
    }

    /// What:
    ///     `set_cache_open` records the actor's unlocked state and drops queued folder reports when a lock opens.
    /// Why:
    ///     Reports queued during the listing must not be tried once the cache already opened.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setCacheOpen(open: boolean): void {
    ///   if (open && !this.cacheOpen.swap(true)) { lock(this.state).folderLocks.clear(); }
    ///   else if (!open) this.cacheOpen.store(false);
    /// }
    /// ```
    pub(crate) fn set_cache_open(
        &self,
        open: bool,
    ) {
        if open {
            let was_open: bool = self.cache_open.swap(true, Ordering::AcqRel);
            if !was_open {
                let mut guard = self
                    .state
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                guard.folder_locks.clear();
            }
            return;
        }
        self.cache_open.store(false, Ordering::Release);
    }
}

/// Handle Kotlin holds as a `jlong` (`Arc<SharedQueues>` is `Send + Sync`).
pub struct TruePeakService {
    /// Queues shared with the actor thread.
    shared: Arc<SharedQueues>,
    /// What:
    ///     Lock-free reader onto the actor's in-memory gain table.
    /// Why:
    ///     A track start asks this handle for its saved gain at once without sending a message or waiting.
    gain_table_reader: GainsOfTracksReader,
    /// What:
    ///     Resident cache cap in bytes this service opened with in a test build.
    /// Why:
    ///     The pre-service limit test checks the service's first opening used the pending chosen cap.
    #[cfg(test)]
    opened_with_cap: usize,
}

/// Read one track's saved gain from the table without waiting for the actor thread.
impl TruePeakService {
    /// What:
    ///     `is_cache_open` answers whether the actor last left the cache unlocked,
    ///     without waiting.
    /// Why:
    ///     A folder report can then return at once without reading its arrays or queueing a message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isCacheOpen(): boolean { return this.shared.isCacheOpen(); }
    /// ```
    pub(crate) fn is_cache_open(&self) -> bool {
        return self.shared.is_cache_open();
    }

    /// What:
    ///     `pub(crate) fn gain_of_track(&self, address: &str) -> Option<f32>` reads the saved gain for one
    ///     track address from the table snapshot.
    ///     `&str` (sibling `String`) borrows the caller's address so the key is hashed without copying it.
    /// Why:
    ///     A start needs its gain immediately and must neither create a service nor wait for the actor;
    ///     `None` is the one answer when no measurement is known.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gainOfTrack(address: string): number | undefined { return this.gainTableReader.gain(trackGainKey(address)); }
    /// ```
    pub(crate) fn gain_of_track(
        &self,
        address: &str,
    ) -> Option<f32> {
        // What:     Derive the track's eight-byte key and read its gain from the lock-free reader.
        // Why:      The read touches only the current snapshot pointer, with no queue message or lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.gainTableReader.gain(trackGainKey(address));
        // ```
        return self.gain_table_reader.gain(track_gain_key(address));
    }

    /// Report the gain table's current entry capacity in a test build.
    /// What:
    ///     `pub(crate) fn gain_table_capacity_for_test(&self) -> usize` reads the capacity carried by the current
    ///     table snapshot.
    /// Why:
    ///     The async memory-limit test waits until the actor's queued limit changed the table bound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gainTableCapacityForTest(): number { return this.gainTableReader.entryCapacity(); }
    /// ```
    #[cfg(test)]
    pub(crate) fn gain_table_capacity_for_test(&self) -> usize {
        // What:     Read the entry capacity from the handle's lock-free table reader.
        // Why:      The reader observes the actor's resized snapshot without a queue message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.gainTableReader.entryCapacity();
        // ```
        return self.gain_table_reader.entry_capacity();
    }

    /// Report the resident cache cap this service opened with in a test build.
    /// What:
    ///     `pub(crate) fn opened_cap_for_test(&self) -> usize` returns the byte cap chosen before the service opened.
    /// Why:
    ///     The pre-service limit test proves the first cache opening used the pending limit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// openedCapForTest(): number { return this.openedWithCap; }
    /// ```
    #[cfg(test)]
    pub(crate) fn opened_cap_for_test(&self) -> usize {
        // What:     Copy the stored initial cap out for the test to compare with the chosen limit.
        // Why:      The cap value is the one the actor passed to the cache library's open call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.openedWithCap;
        // ```
        return self.opened_with_cap;
    }
}

/// Stop accepting work when the handle is dropped.
impl Drop for TruePeakService {
    /// Mark the queue closed and wake the actor so it flushes and exits.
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

/// Rebuild a shared reference from the opaque handle,
/// or `None` for the `0` sentinel.
pub(crate) fn service_ref<'a>(handle: jlong) -> Option<&'a TruePeakService> {
    if handle == 0 {
        return None;
    }
    return Some(unsafe { &*(handle as *const TruePeakService) });
}
