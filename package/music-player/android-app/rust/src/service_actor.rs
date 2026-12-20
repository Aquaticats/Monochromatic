//! Mutable state owned by the true-peak service actor thread.
//!
//! The actor keeps the encrypted cache library,
//! the registered Android view metadata,
//! the dirty read-your-writes overlay,
//! and the debounce timestamps for automatic saves.
//! All methods run only on the actor thread,
//! so no lock protects this state.

/// Import the hash map that holds the dirty read-your-writes overlay and registered views.
use std::collections::HashMap;
/// Import timing types for debounced automatic saves.
use std::time::{
    Duration,
    Instant,
};

/// Import shared encrypted peak-cache types from `truepeak-core`.
use truepeak_core::{
    Decision,
    DecisionKind,
    KeystoreAnswer,
    KeystoreRetry,
    KeystoreRetryClock,
    PrivacyCacheLibrary,
    PrivacyCacheListed,
    cache_flow::{
        Opened,
        Track,
    },
};
/// Import the quiet keystore source and worker answer sink the actor retry state holds.
use crate::service_keystore::{
    KeystoreAnswerSink,
    KeystoreSource,
};

/// Import the queued mutation types produced by the service handle.
use crate::service::{
    Forget,
    Mutation,
    Write,
};
/// Import the registered view's actor-side state.
use crate::service_views::UnitView;

/// View registration and lock operations for the actor.
#[path = "service_actor_views.rs"]
mod views;
/// Page lookups for the actor.
#[path = "service_actor_pages.rs"]
mod pages;
/// The read-ahead window around one screen.
#[path = "service_actor_read_ahead_window.rs"]
mod read_ahead_window;
/// Read-ahead window work for the actor.
#[path = "service_actor_read_ahead.rs"]
mod read_ahead;
/// Quiet keystore asks,
/// retries and answer handling for the actor.
#[path = "service_actor_keystore.rs"]
mod keystore;

/// Save debounce delay after the most recent unsaved write (2 seconds).
const SAVE_DEBOUNCE: Duration = Duration::from_secs(2);
/// Maximum wait before unsaved writes are forced to disk (10 seconds).
const SAVE_MAX_WAIT: Duration = Duration::from_secs(10);

/// Stable in-memory key for the dirty overlay (never persisted to disk).
fn dirty_key(listed: &PrivacyCacheListed) -> String {
    let folder = listed.folder.last().map_or("", String::as_str);
    return format!("{folder}\0{}", listed.name);
}

/// Return the cached decision held by one looked-up track record.
fn track_measured(track: Track) -> Option<Decision> {
    return track.measured;
}

/// Report whether the cache's unsaved bytes have reached its flush threshold.
fn cache_over_threshold(lib: &PrivacyCacheLibrary) -> bool {
    return lib.cache().unsaved_bytes() >= lib.cache().unsaved_threshold();
}

/// Mutable state owned exclusively by the actor thread.
pub(crate) struct ActorState {
    /// The opened encrypted cache library,
    /// or `None` when the cache runs degraded.
    pub(crate) library: Option<PrivacyCacheLibrary>,
    /// Whether the working generation has been unlocked with the keystore answer.
    pub(crate) unlocked: bool,
    /// How the working generation last opened,
    /// for tests and diagnostics.
    pub(crate) opened: Option<Opened>,
    /// Registered Android views keyed by their unit identity.
    pub(crate) views: HashMap<String, UnitView>,
    /// The latest normalized keystore answer this launch received.
    pub(crate) keystore: KeystoreAnswer,
    /// Whether the first quiet keystore answer has arrived or a test supplied one up front.
    pub(crate) keystore_known: bool,
    /// Source of each quiet keystore answer,
    /// called only on worker threads.
    pub(crate) keystore_source: KeystoreSource,
    /// Clock the shared retry schedule reads,
    /// monotone in production and moved by tests.
    pub(crate) retry_clock: KeystoreRetryClock,
    /// Active quiet retry schedule after an unreachable answer,
    /// if any.
    pub(crate) keystore_retry: Option<KeystoreRetry>,
    /// Whether the retry window already ended unreachable for the latest answer.
    pub(crate) keystore_unreachable_exhausted: bool,
    /// Identifier of the first quiet ask still in flight,
    /// if any.
    pub(crate) keystore_initial_pending: Option<u64>,
    /// Number the next first quiet ask receives.
    pub(crate) next_keystore_ask: u64,
    /// Sink that carries a worker's quiet answer back to the actor.
    pub(crate) keystore_answer_sink: KeystoreAnswerSink,
    /// The secret unlock asked Kotlin to reseal until Kotlin takes it.
    pub(crate) pending_reseal: Option<[u8; 32]>,
    /// Read-your-writes overlay keyed by track path,
    /// holding the size,
    /// mtime and decision.
    pub(crate) dirty: HashMap<String, (u64, i128, Option<Decision>)>,
    /// Timestamp of the oldest unsaved write,
    /// or `None` when the overlay is clean.
    pub(crate) first_dirty: Option<Instant>,
    /// Timestamp of the most recent unsaved write,
    /// or `None` when the overlay is clean.
    pub(crate) last_dirty: Option<Instant>,
    /// Read-ahead work waiting for the actor thread to be idle.
    pub(crate) pending_read_ahead: Option<read_ahead_window::PendingReadAhead>,
    /// Count of single-track lookups in host tests.
    #[cfg(test)]
    pub(crate) track_lookups: usize,
}

/// Cache operations performed on the actor thread.
impl ActorState {
    /// What:
    ///     `ActorState::new` builds actor state with the library,
    ///     keystore answer,
    ///     retry clock and worker answer sink one service run supplies.
    /// Why:
    ///     production and tests construct the same fields once,
    ///     including an initially unknown answer whose first quiet ask runs on a worker.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(library, keystore, known, source, clock, sink): ActorState { /* fields */ }
    /// ```
    pub(crate) fn new(
        library: Option<PrivacyCacheLibrary>,
        keystore: KeystoreAnswer,
        keystore_known: bool,
        keystore_source: KeystoreSource,
        retry_clock: KeystoreRetryClock,
        keystore_answer_sink: KeystoreAnswerSink,
    ) -> Self {
        return Self {
            library,
            unlocked: false,
            opened: None,
            views: HashMap::new(),
            keystore,
            keystore_known,
            keystore_source,
            retry_clock,
            keystore_retry: None,
            keystore_unreachable_exhausted: false,
            keystore_initial_pending: None,
            next_keystore_ask: 1,
            keystore_answer_sink,
            pending_reseal: None,
            dirty: HashMap::new(),
            first_dirty: None,
            last_dirty: None,
            pending_read_ahead: None,
            #[cfg(test)]
            track_lookups: 0,
        };
    }

    /// Compute the next automatic save deadline from the dirty timestamps.
    pub(crate) fn save_deadline(&self) -> Option<Instant> {
        let first = self.first_dirty?;
        let last = self.last_dirty.unwrap_or(first);
        return Some((last + SAVE_DEBOUNCE).min(first + SAVE_MAX_WAIT));
    }

    /// Save unsaved records when the cache has pending bytes and clear the dirty overlay.
    pub(crate) fn flush(&mut self) {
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

    /// Record a dirty write and flush when unsaved bytes reach the cache threshold.
    fn mark_dirty(&mut self) {
        let now = Instant::now();
        if self.first_dirty.is_none() {
            self.first_dirty = Some(now);
        }
        self.last_dirty = Some(now);
        let over_threshold = self.library.as_ref().is_some_and(cache_over_threshold);
        if over_threshold {
            self.flush();
        }
    }

    /// Read one decision from the dirty overlay or the unlocked cache library.
    pub(crate) fn get(
        &mut self,
        unit: &str,
        listed: &PrivacyCacheListed,
    ) -> Option<Decision> {
        #[cfg(test)]
        {
            self.track_lookups += 1;
        }
        let key = dirty_key(listed);
        if let Some((size, mtime_ns, maybe_decision)) = self.dirty.get(&key)
            && *size == listed.size
            && *mtime_ns == listed.mtime_ns
        {
            return *maybe_decision;
        }
        let view = std::slice::from_ref(listed);
        if !self.ensure_unlocked(Some(unit), view) {
            return None;
        }
        let stored_cluster = match self.views.get(unit) {
            Some(unit_view) => unit_view.cluster_of(listed),
            None => None,
        };
        let found = {
            let lib = self.library.as_mut()?;
            match stored_cluster {
                Some(cluster) => {
                    let found = lib.lookup(view, &[cluster]).ok()?;
                    found[0]
                }
                None => {
                    let (found, _) = lib.lookup_page(view).ok()?;
                    found[0]
                }
            }
        };
        self.observe_lookup(unit, listed, found);
        return found.and_then(track_measured);
    }

    /// Read the dirty overlay's decision for this write when its size and mtime match.
    fn dirty_decision(
        &self,
        key: &str,
        listed: &PrivacyCacheListed,
    ) -> Option<Decision> {
        let (size, mtime_ns, decision) = self.dirty.get(key)?;
        if *size == listed.size && *mtime_ns == listed.mtime_ns {
            return *decision;
        }
        return None;
    }

    /// Apply one queued decision write and signal its waiter when present.
    pub(crate) fn put(
        &mut self,
        request: Write,
    ) {
        let Write {
            unit,
            listed,
            content_id,
            decision,
            applied: applied_reply,
        } = request;
        let view = std::slice::from_ref(&listed);
        let key = dirty_key(&listed);
        let dirty_existing = self.dirty_decision(&key, &listed);
        let mut found_track: Option<Track> = None;
        let mut wrote = false;
        if self.ensure_unlocked(Some(&unit), view) {
            let stored_cluster = match self.views.get(&unit) {
                Some(unit_view) => unit_view.cluster_of(&listed),
                None => None,
            };
            let looked = match stored_cluster {
                Some(cluster) => {
                    let mut result: Option<(Vec<Option<Track>>, Vec<u64>)> = None;
                    if let Some(lib) = self.library.as_mut()
                        && let Ok(found) = lib.lookup(view, &[cluster])
                    {
                        result = Some((found, vec![cluster]));
                    }
                    result
                }
                None => match self.library.as_mut() {
                    Some(lib) => lib.lookup_page(view).ok(),
                    None => None,
                },
            };
            if let Some((found, clusters)) = looked {
                let lib = self.library.as_mut().expect("library checked above");
                found_track = found[0];
                let existing = match found_track.and_then(track_measured) {
                    Some(stored) => Some(stored),
                    None => dirty_existing,
                };
                let skip = match existing {
                    Some(prev) => {
                        prev.kind != DecisionKind::ProbeEstimate
                            && decision.kind == DecisionKind::ProbeEstimate
                    }
                    None => false,
                };
                if !skip {
                    if found[0].is_none() {
                        let _ = lib.resolve(view, &clusters, 0, content_id);
                    }
                    if let Ok(Some(next_ver)) = lib.cache_mut().next_measure_version(content_id) {
                        lib.put_measurement(view, &clusters, 0, content_id, decision, next_ver);
                        wrote = true;
                    }
                }
            }
            self.observe_lookup(&unit, &listed, found_track);
            self.observe_content(&unit, &listed, content_id);
            if wrote {
                self.dirty
                    .insert(key, (listed.size, listed.mtime_ns, Some(decision)));
                self.mark_dirty();
            }
        }
        if let Some(applied) = applied_reply {
            let _ = applied.send(());
        }
    }

    /// Store a forgotten tombstone for one track and report whether it applied.
    pub(crate) fn forget(
        &mut self,
        request: &Forget,
    ) -> bool {
        let view = std::slice::from_ref(&request.listed);
        if !self.ensure_unlocked(Some(&request.unit), view) {
            return false;
        }
        let stored_cluster = match self.views.get(&request.unit) {
            Some(unit_view) => unit_view.cluster_of(&request.listed),
            None => None,
        };
        let Some(lib) = self.library.as_mut() else {
            return false;
        };
        let clusters = match stored_cluster {
            Some(cluster) => vec![cluster],
            None => match lib.lookup_page(view) {
                Ok((_, clusters)) => clusters,
                Err(_) => return false,
            },
        };
        let Ok(Some(next_ver)) = lib.cache_mut().next_measure_version(request.content_id) else {
            return false;
        };
        lib.cache_mut()
            .forget_measurement(view, &clusters, 0, request.content_id, next_ver);
        self.observe_content(&request.unit, &request.listed, request.content_id);
        self.dirty.insert(
            dirty_key(&request.listed),
            (request.listed.size, request.listed.mtime_ns, None),
        );
        self.mark_dirty();
        return true;
    }

    /// Run one queued mutation and send any reply it requested.
    pub(crate) fn apply_mutation(
        &mut self,
        mutation: Mutation,
    ) {
        match mutation {
            Mutation::Write(request) => self.put(request),
            Mutation::Forget(request) => {
                let removed = self.forget(&request);
                let _ = request.reply.send(removed);
            }
            Mutation::FinishView {
                unit,
                reply,
            } => {
                let written = self.finish_view(&unit);
                let _ = reply.send(written);
            }
        }
    }

    /// Seal selected-track bytes after unlocking the cache when needed.
    pub(crate) fn seal_selected(
        &mut self,
        plaintext: &[u8],
    ) -> Option<Vec<u8>> {
        if !self.unlocked && !self.ensure_unlocked(None, &[]) {
            return None;
        }
        return self.library.as_ref()?.seal_session_selected(plaintext);
    }

    /// Open sealed selected-track bytes after unlocking the cache when needed.
    pub(crate) fn open_selected(
        &mut self,
        sealed: &[u8],
    ) -> Option<Vec<u8>> {
        if !self.unlocked && !self.ensure_unlocked(None, &[]) {
            return None;
        }
        return self.library.as_ref()?.open_session_selected(sealed);
    }
}

/// Host tests of the Android service's lock recovery.
#[cfg(test)]
#[path = "service_locks_tests.rs"]
mod tests;
/// Host tests of the Android service's page reads.
#[cfg(test)]
#[path = "service_page_tests.rs"]
mod page_tests;
/// Host tests of the Android service's quiet keystore retries.
#[cfg(test)]
#[path = "service_keystore_tests.rs"]
mod keystore_tests;
