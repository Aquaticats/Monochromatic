//! Actor state and the read-side operations of the encrypted peak cache.
//!
//! The actor owns the unlocked library,
//! the unsaved write overlay,
//! and the debounced save schedule.
//! Reads look in the overlay before the encrypted store.

/// Import the unsaved read-your-writes overlay map.
use std::collections::HashMap;
/// Import borrowed and owned path types for track lookups.
use std::path::{
    Path,
    PathBuf,
};
/// Import shared ownership for the resolver path slice.
use std::sync::Arc;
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
    PrivacyCacheOpened as Opened,
    PrivacyCacheListed,
    PrivacyCacheOpened,
    content_id,
};
/// Import the shared callback the actor uses to report keystore notice events.
use crate::peakcache_events::KeystoreNoticeSink;
/// Import the event-reporting helpers shared with the keystore-only unlock.
use super::keystore_events::{
    report_answer,
    report_opened,
};

/// Import the page catalog owned by this actor state.
use super::page_catalog::PageCatalog;
/// Import the wide-page read-ahead state owned by this actor state.
use super::read_ahead::ReadAheadState;
/// Import the save debounce and maximum wait constants from the service module.
use super::{
    SAVE_DEBOUNCE,
    SAVE_MAX_WAIT,
};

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
    /// Deterministic keystore answer used by tests instead of the OS keystore.
    test_answer: Option<KeystoreAnswer>,
    /// Callback that receives the facts the window's keystore notices read.
    events: KeystoreNoticeSink,
    /// Page listing rows and cached page clusters built from the current folder scan.
    pub(super) pages: PageCatalog,
    /// Wide-page read-ahead rows waiting for the actor's next turn.
    pub(super) read_ahead: ReadAheadState,
    /// Number of single-path `get_path` lookups served,
    /// for read-path tests.
    #[cfg(test)]
    path_lookups: u64,
}

/// Unlock the library with a resolver the callee keeps for the whole call.
fn unlock_with_resolver<F>(
    lib: &mut PrivacyCacheLibrary,
    listed: &[PrivacyCacheListed],
    answer: KeystoreAnswer,
    mut opus_content: F,
) -> std::io::Result<truepeak_core::PrivacyCacheUnlocked>
where
    F: FnMut(usize) -> Option<u128> + 'static,
{
    return lib.unlock(listed, answer, &mut opus_content);
}

/// Return no Opus content ID when the keystore alone unlocks the library.
fn no_opus_content(_index: usize) -> Option<u128> {
    return None;
}

/// Read-side actor operations over the shared cache state.
impl ActorState {
    /// Create actor state with an opened library and optional test keystore answer.
    pub(super) fn new(
        library: Option<PrivacyCacheLibrary>,
        test_answer: Option<KeystoreAnswer>,
        events: KeystoreNoticeSink,
    ) -> Self {
        return Self {
            library,
            unlocked: false,
            dirty: HashMap::new(),
            first_dirty: None,
            last_dirty: None,
            test_answer,
            events,
            pages: PageCatalog::new(),
            read_ahead: ReadAheadState::new(),
            #[cfg(test)]
            path_lookups: 0,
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
        };
    }

    /// Compute the next automatic save deadline,
    /// if unsaved records exist.
    pub(super) fn save_deadline(&self) -> Option<Instant> {
        let first = self.first_dirty?;
        let last = self.last_dirty.unwrap_or(first);
        let debounce_due = last + SAVE_DEBOUNCE;
        let max_due = first + SAVE_MAX_WAIT;
        return Some(debounce_due.min(max_due));
    }

    /// Ensure the library is unlocked for the given listed tracks.
    pub(super) fn ensure_unlocked(
        &mut self,
        paths: &Arc<[PathBuf]>,
        listed: &[PrivacyCacheListed],
    ) -> bool {
        let Some(lib) = self.library.as_mut() else {
            return false;
        };
        if self.unlocked {
            return true;
        }
        let answer = match self.test_answer {
            Some(answer) => answer,
            None => crate::peakcache::keystore::load_quiet(),
        };
        report_answer(&self.events, answer);
        let resolver_paths = Arc::clone(paths);
        let outcome = unlock_with_resolver(lib, listed, answer, move |idx| {
            let reader = FileReadAt::open(&resolver_paths[idx]).ok()?;
            let (cid, _) = content_id(&reader, ContentFormat::Opus).ok()?;
            return Some(cid);
        });
        match outcome {
            Ok(unlocked) => {
                if unlocked.opened == Opened::Waiting {
                    tracing::info!("peak cache waits for the person to unlock the keystore");
                    return false;
                }
                if self.test_answer.is_none()
                    && let Some(secret) = unlocked.reseal
                {
                    let sealed_ok = crate::peakcache::keystore::seal(secret);
                    tracing::debug!(sealed_ok, "peak cache keystore reseal attempt finished");
                }
                tracing::info!(opened = ?unlocked.opened, previous_open = unlocked.previous_open, "peak cache unlocked");
                report_opened(&self.events, unlocked.opened, lib.generations() > 1);
                self.unlocked = true;
                return true;
            }
            Err(error) => {
                tracing::warn!(%error, "peak cache unlock failed; running degraded");
                return false;
            }
        }
    }

    /// Try the keystore again after a prompt,
    /// releasing any earlier unlock mark so the attempt really runs.
    pub(super) fn retry_unlock(&mut self) {
        self.unlocked = false;
        let paths: Arc<[PathBuf]> = Arc::from(Vec::<PathBuf>::new());
        let _ = self.ensure_unlocked(&paths, &[]);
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

    /// Try to unlock from the OS keystore alone without time locks or Opus locks.
    pub(super) fn unlock_keystore(&mut self) -> bool {
        if self.unlocked {
            return true;
        }
        let answer: KeystoreAnswer = match self.test_answer {
            Some(answer) => answer,
            None => crate::peakcache::keystore::load_quiet(),
        };
        report_answer(&self.events, answer);
        let KeystoreAnswer::Opened(keystore_secret) = answer else {
            return false;
        };
        let accepted: bool = match self.library.as_ref() {
            Some(lib) => lib.accepts_secret(&keystore_secret),
            None => return false,
        };
        if !accepted {
            return false;
        }
        let Some(lib) = self.library.as_mut() else {
            return false;
        };
        let outcome = match lib.unlock(&[], answer, &mut no_opus_content) {
            Ok(outcome) => outcome,
            Err(error) => {
                tracing::warn!(%error, "peak cache keystore unlock failed");
                return false;
            }
        };
        if outcome.opened != PrivacyCacheOpened::Keystore {
            return false;
        }
        if self.test_answer.is_none()
            && let Some(reseal_secret) = outcome.reseal
        {
            let sealed_ok: bool = crate::peakcache::keystore::seal(reseal_secret);
            tracing::debug!(sealed_ok, "peak cache keystore reseal attempt finished");
        }
        tracing::info!(
            opened = ?outcome.opened,
            previous_open = outcome.previous_open,
            "peak cache unlocked from the keystore"
        );
        let older_exists: bool = match self.library.as_ref() {
            Some(current_lib) => current_lib.generations() > 1,
            None => false,
        };
        report_opened(&self.events, outcome.opened, older_exists);
        self.unlocked = true;
        return true;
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
