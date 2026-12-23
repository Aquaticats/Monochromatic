//! Actor state and the read-side operations of the encrypted peak cache.
//!
//! The actor owns the unlocked library,
//! the unsaved write overlay,
//! and the debounced save schedule.
//! Reads look in the overlay before the encrypted store.

/// Import the unsaved read-your-writes overlay map and the changed-path set of lock renewal.
/// What:
///     `HashMap` holds the overlay entries by path and `HashSet` holds paths changed since the last relock.
/// Why:
///     the overlay needs keyed lookup and the change set needs fast membership tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Map and Set are built in.
/// ```
use std::collections::{
    HashMap,
    HashSet,
    VecDeque,
};
/// Import borrowed and owned path types for track lookups.
use std::path::{
    Path,
    PathBuf,
};
/// Import shared ownership for the resolver path slice.
use std::sync::Arc;
/// Import the bounded reply sender that holds resume unlock waiters.
use std::sync::mpsc::SyncSender;
/// Import the monotonic clock used for save deadlines.
use std::time::Instant;

/// Import the content,
/// decoder,
/// and cache types shared with `truepeak-core`.
use truepeak_core::{
    ContentFormat,
    Decision,
    FileReadAt,
    KeystoreAnswer,
    PrivacyCacheLibrary,
    PrivacyCacheListed,
    GainsOfTracksHeldInMemory,
    content_id,
};
/// Import the shared callback the actor uses to report keystore notice events.
use crate::peakcache_events::KeystoreNoticeSink;

/// Import the shared quiet keystore source,
/// retry schedule and clock types.
use super::keystore_retry::{
    KeystoreRetry,
    KeystoreSource,
    RetryClock,
};
/// Import the wake sender worker answers return through.
use super::WakeSender;
/// Import the queued write record held while a quiet keystore ask is out.
use super::Upsert;
/// Import the page catalog owned by this actor state.
use super::page_catalog::PageCatalog;
/// Import the wide-page read-ahead state owned by this actor state.
use super::read_ahead::ReadAheadState;
/// Import the gain-table fill state owned by this actor state.
use super::actor_gains::GainFillState;
/// Import the gain-table decision ranking owned by this actor state.
use super::actor_gain_ranking::GainRanking;
/// Import the relock snapshot,
/// job and slice type owned by this actor state.
use super::actor_relock::{
    RelockJob,
    RelockedRow,
};

/// What:
///     `PendingInitialAsk` holds one running first quiet keystore call and the listing replies waiting on it.
/// Why:
///     a listing with no stored keystore answer waits for its first quiet answer before finishing its fallback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingInitialAsk = { id: number; finishReplies: Array<() => void> };
/// ```
pub(super) struct PendingInitialAsk {
    /// Identifier this first quiet answer must match.
    pub(super) id: u64,
    /// Listing finish replies sent once the first answer is handled.
    pub(super) finish_replies: Vec<SyncSender<()>>,
    /// Keystore-asking replies waiting for whether the quiet answer opened the store.
    pub(super) keystore_replies: Vec<SyncSender<bool>>,
}

/// What:
///     `PendingListingFallback` holds the listing rows whose end-of-listing fallback waits for keystore retries.
/// Why:
///     retries run asynchronously after `finish_listing` returns,
///     so the Opus-lock and new-generation fallback needs the listing view it captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingListingFallback = { paths: string[]; view: PrivacyCacheListed[] };
/// ```
pub(super) struct PendingListingFallback {
    /// Paths paired with the listed view for Opus content lookups.
    pub(super) paths: Vec<PathBuf>,
    /// Listed rows of the finished listing.
    pub(super) view: Vec<PrivacyCacheListed>,
}

/// Mutable actor state owning the encrypted cache library,
/// dirty read-your-writes overlay,
/// and save schedule.
pub(super) struct ActorState {
    /// Opened encrypted cache library,
    /// or `None` while running degraded.
    pub(super) library: Option<PrivacyCacheLibrary>,
    /// Whether the working generation has been unlocked in this process.
    pub(super) unlocked: bool,
    /// Decisions queued in `unsaved_*` awaiting the next `save()` (cleared on flush).
    pub(super) dirty: HashMap<PathBuf, (u64, i128, Decision)>,
    /// When the first unsaved write entered the overlay.
    pub(super) first_dirty: Option<Instant>,
    /// When the most recent unsaved write entered the overlay.
    pub(super) last_dirty: Option<Instant>,
    /// Quiet keystore source shared with the handle,
    /// or a test source.
    pub(super) keystore_source: KeystoreSource,
    /// Whether `keystore_source` is a test source,
    /// so production never seals into an OS keystore.
    pub(super) keystore_is_test: bool,
    /// Clock the keystore retry schedule reads.
    pub(super) retry_clock: RetryClock,
    /// Active quiet retry schedule after an unreachable answer,
    /// if any.
    pub(super) keystore_retry: Option<KeystoreRetry>,
    /// Whether the retry window already ended unreachable for the stored answer.
    pub(super) keystore_unreachable_exhausted: bool,
    /// Keystore-asking replies held until the retries resolve.
    pub(super) pending_unlock_replies: Vec<SyncSender<bool>>,
    /// First quiet keystore call a listing is waiting for,
    /// if any.
    pub(super) pending_initial_ask: Option<PendingInitialAsk>,
    /// Listing rows whose end-of-listing fallback waits for keystore retries.
    pub(super) pending_listing_fallback: Option<PendingListingFallback>,
    /// Callers waiting for retries and the listing fallback to settle.
    pub(super) settled_waiters: Vec<SyncSender<()>>,
    /// Sender workers use to return their quiet keystore answers to the actor queue.
    pub(super) wake: WakeSender,
    /// Next identifier for a worker's first quiet keystore question.
    pub(super) next_ask_id: u64,
    /// Callback that receives the facts the window's keystore notices read.
    pub(super) events: KeystoreNoticeSink,
    /// Page listing rows and cached page clusters built from the current folder scan.
    pub(super) pages: PageCatalog,
    /// Wide-page read-ahead rows waiting for the actor's next turn.
    pub(super) read_ahead: ReadAheadState,
    /// In-memory table of measured track gains whose single writer is this actor.
    pub(super) gains: GainsOfTracksHeldInMemory,
    /// Decision ranks and music-folder levels kept beside the table.
    pub(super) gain_ranking: GainRanking,
    /// What:
    ///     `relocked_rows` holds the listing and content each path had when its locks were last written.
    /// Why:
    ///     the actor compares a row against it to renew only what changed and skip an unchanged unit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// relockedRows: Map<string, RelockedRow>;
    /// ```
    pub(super) relocked_rows: HashMap<PathBuf, RelockedRow>,
    /// What:
    ///     `refreshed_listings` holds watcher-fresh listings for paths that may not be in the page catalog yet.
    /// Why:
    ///     a new path's changed listing is already stated by the watcher,
    ///     so relock and lookup need no second stat.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// refreshedListings: Map<string, PrivacyCacheListed>;
    /// ```
    pub(super) refreshed_listings: HashMap<PathBuf, PrivacyCacheListed>,
    /// What:
    ///     `relock_changed` names paths changed or newly measured since the last relock job began.
    /// Why:
    ///     core relock rebuilds only folders marked fresh when a unit is not rebuilt whole.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// relockChanged: Set<string>;
    /// ```
    pub(super) relock_changed: HashSet<PathBuf>,
    /// What:
    ///     `pending_relock` is the sliced relock job the actor loop advances between reads.
    /// Why:
    ///     one large unit must never hold the actor thread for a long stretch.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pendingRelock: RelockJob | null;
    /// ```
    pub(super) pending_relock: Option<RelockJob>,
    /// What:
    ///     `queued_relocks` holds relock requests that arrived while one job was already pending.
    /// Why:
    ///     no request may overwrite another's paths or vanish,
    ///     and requests must start in arrival order so an older path list never runs after a newer one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// queuedRelocks: VecDeque<string[]>;
    /// ```
    pub(super) queued_relocks: VecDeque<Vec<PathBuf>>,
    /// Ordering and idle flags of the gain-table fill.
    pub(super) gain_fill: GainFillState,
    /// What:
    ///     `memory_cap` is the resident cap in bytes the open cache and its gain table last took.
    /// Why:
    ///     A cap change compares the new limit with this one to know whether to preload again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// memoryCap: number;
    /// ```
    pub(super) memory_cap: usize,
    /// Number of single-path `get_path` lookups served,
    /// for read-path tests.
    #[cfg(test)]
    path_lookups: u64,
    /// Number of visible-page lookups served,
    /// for the request-coalescing test.
    #[cfg(test)]
    pub(super) page_lookups: u64,
    /// Whether a folder listing is still reporting completed folders for time-lock attempts.
    pub(super) listing_active: bool,
    /// The keystore answer asked quietly at launch,
    /// kept for the end-of-listing fallback.
    pub(super) keystore_answer: Option<KeystoreAnswer>,
    /// Whether a keystore or lock secret opened a retained generation,
    /// so a sealed selection might decrypt.
    pub(super) opened_by_secret: bool,
    /// Whether a time or Opus lock,
    /// rather than the keystore,
    /// opened a retained generation.
    pub(super) opened_by_lock: bool,
    /// Resume workers waiting for a listed folder's lock to open the store.
    pub(super) unlock_waiters: Vec<SyncSender<bool>>,
    /// Writes that arrived while the store was closed and a quiet keystore ask or retry was in flight,
    /// replayed once the store opens and dropped when it stays waiting.
    pub(super) pending_writes: Vec<Upsert>,
    /// Test flush replies held until an in-flight unlock question settles and any held writes replay.
    pub(super) pending_flush_replies: Vec<SyncSender<()>>,
    /// How many finished folders had their time locks tried in this listing,
    /// for the skip test.
    #[cfg(test)]
    pub(super) folder_lock_attempts: u64,
    /// Number of path entries compact startable messages carried,
    /// for the message-size test.
    #[cfg(test)]
    pub(super) startable_path_entries_received: u64,
    /// Number of paths the gain fill looked up,
    /// for the scroll and page lookup-count test.
    #[cfg(test)]
    pub(super) gain_fill_paths_looked_up: u64,
    /// Number of catalog rows the rest-of-library fill visited,
    /// for the bounded slice test.
    #[cfg(test)]
    pub(super) gain_fill_rows_visited: u64,
    /// Number of startable preferences built from scratch,
    /// for the unchanged-scroll test.
    #[cfg(test)]
    pub(super) startable_keys_built: u64,
    /// Whether the next test preload reports a read error instead of reading.
    #[cfg(test)]
    pub(super) preload_fails_for_test: bool,
}

/// Read-side actor operations over the shared cache state.
impl ActorState {
    /// Create actor state with an opened library,
    /// quiet keystore source and retry clock.
    pub(super) fn new(
        library: Option<PrivacyCacheLibrary>,
        keystore_source: KeystoreSource,
        keystore_is_test: bool,
        retry_clock: RetryClock,
        events: KeystoreNoticeSink,
        wake: WakeSender,
        gains: GainsOfTracksHeldInMemory,
        memory_cap: usize,
    ) -> Self {
        return Self {
            library,
            unlocked: false,
            dirty: HashMap::new(),
            first_dirty: None,
            last_dirty: None,
            keystore_source,
            keystore_is_test,
            retry_clock,
            keystore_retry: None,
            keystore_unreachable_exhausted: false,
            pending_unlock_replies: Vec::new(),
            pending_initial_ask: None,
            pending_listing_fallback: None,
            settled_waiters: Vec::new(),
            wake,
            next_ask_id: 1,
            events,
            pages: PageCatalog::new(),
            read_ahead: ReadAheadState::new(),
            gains,
            gain_ranking: GainRanking::new(),
            gain_fill: GainFillState::new(),
            relocked_rows: HashMap::new(),
            refreshed_listings: HashMap::new(),
            relock_changed: HashSet::new(),
            pending_relock: None,
            queued_relocks: VecDeque::new(),
            memory_cap,
            #[cfg(test)]
            path_lookups: 0,
            #[cfg(test)]
            page_lookups: 0,
            listing_active: false,
            keystore_answer: None,
            opened_by_secret: false,
            opened_by_lock: false,
            unlock_waiters: Vec::new(),
            pending_writes: Vec::new(),
            pending_flush_replies: Vec::new(),
            #[cfg(test)]
            folder_lock_attempts: 0,
            #[cfg(test)]
            startable_path_entries_received: 0,
            #[cfg(test)]
            gain_fill_paths_looked_up: 0,
            #[cfg(test)]
            gain_fill_rows_visited: 0,
            #[cfg(test)]
            startable_keys_built: 0,
            #[cfg(test)]
            preload_fails_for_test: false,
        };
    }

    /// What:
    ///     `pub(super) fn read_stats(&self) -> CacheReadStats` snapshots the record-store reads and single-path
    ///     lookup count.
    /// Why:
    ///     Tests count what a page lookup costs without touching the library's private stores;
    ///     a degraded actor reports zero reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readStats(): CacheReadStats {
    ///   return { storeReads: this.library ? this.library.storeReads() : [0, 0, 0], pathLookups: this.pathLookups };
    /// }
    /// ```
    #[cfg(test)]
    pub(super) fn read_stats(&self) -> super::CacheReadStats {
        // What:     `self.library.as_ref().map_or((0, 0, 0), |lib| lib.store_reads())` asks the open library for its
        //           counters, or uses three zeros when the actor runs degraded.
        // Why:      The degraded actor has no stores, so a test's delta stays zero rather than panicking.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reads = this.library ? this.library.storeReads() : [0, 0, 0];
        // ```
        let reads: (u64, u64, u64) = match self.library.as_ref() {
            Some(lib) => lib.store_reads(),
            None => (0, 0, 0),
        };
        // What:     Build the snapshot from the library's store tuple and this actor's lookup counter.
        // Why:      One value carries both readings back across the reply channel.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { storeReads: reads, pathLookups: this.pathLookups };
        // ```
        return super::CacheReadStats {
            store_reads: reads,
            path_lookups: self.path_lookups,
            read_ahead_pending: self.read_ahead_pending_len(),
            folder_lock_attempts: self.folder_lock_attempts,
            page_lookups: self.page_lookups,
            startable_path_entries_received: self.startable_path_entries_received,
            gain_fill_paths_looked_up: self.gain_fill_paths_looked_up,
            gain_fill_rows_visited: self.gain_fill_rows_visited,
            startable_keys_built: self.startable_keys_built,
        };
    }

    /// What:
    ///     `pub(super) fn ensure_unlocked(&mut self, paths, listed) -> bool` reports whether the store is open for a
    ///     lookup or write,
    ///     starting one quiet keystore ask on a worker when the store is closed and no ask or retry is out.
    /// Why:
    ///     a keystore call must never run on the cache actor thread,
    ///     so the caller gets false at once and the worker's answer later opens,
    ///     retries or rolls the store through the shared answer path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ensureUnlocked(paths: string[], listed: Listed[]): boolean {
    ///   if (!this.library) return false;
    ///   if (this.unlocked) return true;
    ///   if (this.listingActive || this.retry || this.pendingInitialAsk || this.pendingListingFallback) return false;
    ///   this.capturePendingListingFallback(paths, listed);
    ///   this.startLookupKeystoreAsk();
    ///   return false;
    /// }
    /// ```
    pub(super) fn ensure_unlocked(
        &mut self,
        paths: &Arc<[PathBuf]>,
        listed: &[PrivacyCacheListed],
    ) -> bool {
        // What:     A degraded actor with no opened library can never unlock.
        // Why:      There is no store to open or hold decisions.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.library) return false;
        // ```
        if self.library.is_none() {
            return false;
        }
        // What:     An already unlocked store serves lookups and writes directly.
        // Why:      No keystore question is needed once the working generation is open.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.unlocked) return true;
        // ```
        if self.unlocked {
            return true;
        }
        // What:     An active listing or any pending ask, retry or fallback already owns the unlock decision.
        // Why:      A second ask would duplicate the platform call, and the caller must answer without measures meanwhile.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.listingActive || this.retry || this.pendingInitialAsk || this.pendingListingFallback) return false;
        // ```
        if self.listing_active {
            return false;
        }
        if self.keystore_retry.is_some()
            || self.pending_initial_ask.is_some()
            || self.pending_listing_fallback.is_some()
        {
            return false;
        }
        // What:     Keep this lookup's or write's rows for the fallback the arriving answer may run.
        // Why:      the answer reaches the shared handler asynchronously, and it needs the rows to try Opus locks or roll a generation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.capturePendingListingFallback(paths, listed);
        // ```
        self.capture_pending_listing_fallback(paths, listed);
        // What:     Start the quiet keystore question on the worker the listing uses.
        // Why:      the actor thread stays free to answer lookups while the platform call is out.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.startLookupKeystoreAsk();
        // ```
        self.start_lookup_keystore_ask();
        // What:     Answer the caller false until the worker's answer opens the store.
        // Why:      a lookup meanwhile returns without measures and without waiting, as during retries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }

    /// What:
    ///     `pub(super) fn capture_pending_listing_fallback(&mut self, paths, listed)` stores copied rows for the
    ///     fallback an asynchronously arriving keystore answer may run.
    /// Why:
    ///     the lookup and retry paths share one fallback slot so the actor stays its single owner.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// capturePendingListingFallback(paths: string[], listed: Listed[]): void {
    ///   this.pendingListingFallback = { paths: [...paths], view: [...listed] };
    /// }
    /// ```
    pub(super) fn capture_pending_listing_fallback(
        &mut self,
        paths: &Arc<[PathBuf]>,
        listed: &[PrivacyCacheListed],
    ) {
        // What:     Copy each path into the fallback's owned path list.
        // Why:      the caller's slice may be dropped before a retry answer arrives.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pendingPaths: string[] = [];
        // ```
        let mut pending_paths: Vec<PathBuf> = Vec::with_capacity(paths.len());
        // What:     Clone every path into the owned list.
        // Why:      the Opus content resolver reads these paths later on the actor thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const path of paths) pendingPaths.push(path);
        // ```
        for path in paths.iter() {
            pending_paths.push(path.clone());
        }
        // What:     Copy each listing row into the fallback's owned view.
        // Why:      cluster keys and lock attempts later need the rows' sizes and times.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const view: Listed[] = [];
        // ```
        let mut view: Vec<PrivacyCacheListed> = Vec::with_capacity(listed.len());
        // What:     Clone every listing row into the owned view.
        // Why:      the fallback must see the exact rows the lookup or write used.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const row of listed) view.push(row);
        // ```
        for row in listed {
            view.push(row.clone());
        }
        // What:     Store both owned lists as the pending fallback.
        // Why:      the shared answer handler runs this fallback after retries or a non-opening answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pendingListingFallback = { paths: pendingPaths, view };
        // ```
        self.pending_listing_fallback = Some(PendingListingFallback {
            paths: pending_paths,
            view,
        });
    }

    /// Flush unsaved records to disk and clear dirty timestamps and overlay.
    pub(super) fn flush(&mut self) {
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
        // What:     Ask for another idle preload because a save made the store the table's source again.
        // Why:      The design calls Library::preload again at idle after a save so new records join the table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.requestGainPreloadAfterSave();
        // ```
        self.request_gain_preload_after_save();
        self.dirty.clear();
        self.first_dirty = None;
        self.last_dirty = None;
    }


    /// What:
    ///     `pub(super) fn get_path(&mut self, path: &Path) -> Option<Decision>` looks up one track's cached decision.
    /// Why:
    ///     The playing and staged tracks keep one lookup each;
    ///     the lookup uses the track's page clusters so it finds
    ///     the record written for that page and prefetches that page.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// getPath(path: string): Decision | null { return this.lookupPage([path]).decisions[0]; }
    /// ```
    /// What:
    ///     `pub(super) fn is_unlocked(&self) -> bool` reports whether a secret opened the cache.
    /// Why:
    ///     the facts carry-over runs only when the private cache is open.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isUnlocked(): boolean { return this.unlocked; }
    /// ```
    pub(super) fn is_unlocked(&self) -> bool {
        return self.unlocked;
    }

    pub(super) fn get_path(
        &mut self,
        path: &Path,
    ) -> Option<Decision> {
        // What:     Count one single-path lookup for the page-read test.
        // Why:      The page peek path must never call this entry point.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pathLookups += 1;
        // ```
        #[cfg(test)]
        {
            self.path_lookups += 1;
        }
        // What:     Look up the one path and return its decision. Tail expression.
        // Why:      One call keeps the single-track lookup shape while reusing the page-cluster path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.lookupPage([path]).decisions[0];
        // ```
        let mut result = self.lookup_page(std::slice::from_ref(&path.to_path_buf()), false);
        return result.decisions.first_mut().and_then(Option::take);
    }


    /// Seal a selected track path using the working generation's secret.
    pub(super) fn seal_selected(
        &self,
        plaintext: &[u8],
    ) -> Option<Vec<u8>> {
        if !self.unlocked {
            return None;
        }
        return self.library.as_ref()?.seal_session_selected(plaintext);
    }

    /// Ask a worker for the quiet keystore answer and try to open a retained generation.
    /// The reply may wait through the quiet retry window,
    /// and never runs a keystore call on this thread.
    pub(super) fn unlock_keystore(
        &mut self,
        reply: SyncSender<bool>,
    ) {
        self.request_keystore_unlock(reply);
    }

    /// Open a sealed selected track path using any open generation's secret.
    pub(super) fn open_selected(
        &self,
        sealed: &[u8],
    ) -> Option<Vec<u8>> {
        if !self.unlocked {
            return None;
        }
        return self.library.as_ref()?.open_session_selected(sealed);
    }

    /// Compute a keyed opaque reference for a file's content.
    pub(super) fn opaque_ref(
        &mut self,
        path: &Path,
    ) -> Option<[u8; 16]> {
        let listed = crate::peakcache::listed_from_path(path)?;
        let path_slice: Arc<[PathBuf]> = Arc::from(vec![path.to_path_buf()]);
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

/// What:
///     `mod lookup_ask_tests` includes the tests that hold a quiet keystore call open during a lookup.
/// Why:
///     the lookup ask path belongs to this actor module's state and must be proven off the actor thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./actor_lookup_ask_tests";
/// ```
#[cfg(test)]
#[path = "actor_lookup_ask_tests.rs"]
mod lookup_ask_tests;
