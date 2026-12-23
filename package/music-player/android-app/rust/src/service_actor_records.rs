//! Cache record reads,
//! writes,
//! and the dirty read-your-writes overlay on the Android actor thread.
//!
//! What:
//! These methods extend `ActorState` with track lookups,
//! queued decision writes,
//! forgotten tombstones,
//! mutation dispatch and sealing selected-track bytes.
//! Why:
//! The cache record path shares the dirty overlay and the unlock step,
//! and moving these methods out of `service_actor.rs` keeps that file under its line budget.

/// Import shared encrypted peak-cache types from `truepeak-core`.
/// What:
///     `Decision` is one stored gain decision;
///     `DecisionKind` distinguishes a probe estimate from a final measurement;
///     `PrivacyCacheListed` is one listed audio file's metadata;
///     `Track` is a looked-up cache record.
/// Why:
///     Lookups read their measured decision and writes compare the existing and new decision kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Decision, DecisionKind, PrivacyCacheListed, Track } from 'truepeak-core';
/// ```
use truepeak_core::{
    Decision,
    DecisionKind,
    PrivacyCacheListed,
    cache_flow::Track,
};
/// Import the queued mutation types produced by the service handle.
/// What:
///     `Write` is a queued measurement write;
///     `Forget` is a queued tombstone;
///     `Mutation` is either queued change or a view finish.
/// Why:
///     The actor applies writes and tombstones in queue order and dispatches each mutation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Write, Forget, Mutation } from './service.ts';
/// ```
use crate::service::{
    Forget,
    Mutation,
    Write,
};
/// Import the actor state and dirty-overlay helpers these operations extend.
/// What:
///     `ActorState` holds the dirty overlay and cache library;
///     `dirty_key` builds one overlay key;
///     `track_measured` extracts a record's measured decision.
/// Why:
///     These operations extend the actor in place and reuse the shared key and record helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class ActorState { ... } and helper functions in service_actor.ts
/// ```
use super::{
    ActorState,
    dirty_key,
    track_measured,
};

/// Cache record and dirty-overlay operations performed on the actor thread.
impl ActorState {
    /// Read one decision from the dirty overlay or the unlocked cache library.
    pub(crate) fn get(
        &mut self,
        unit: &str,
        listed: &PrivacyCacheListed,
    ) -> Option<Decision> {
        // What:     Mark the first screen seen on the first lookup so preload runs after it.
        // Why:      A headless start with no window still runs the cache-records preload before the library walk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.noteFirstScreen();
        // ```
        self.note_first_screen();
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
                // What:     Replace the track's gain-table entry with the new measurement's gain.
                // Why:      A later start reads the new gain from the table without waiting for a fill slice.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.noteNewMeasurement(unit, listed, decision.gain);
                // ```
                self.note_new_measurement(&unit, &listed, decision.gain, decision.kind);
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
        // What:     Drop the forgotten track's gain-table entry.
        // Why:      A forgotten measurement must stop answering its old gain at the next start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.dropGainForTrack(request.unit, request.listed);
        // ```
        self.drop_gain_for_track(&request.unit, &request.listed);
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
}
