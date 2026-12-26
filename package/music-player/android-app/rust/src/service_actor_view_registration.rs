//! Registering views,
//! relocking them,
//! and recording lookup observations on the Android actor thread.
//!
//! What:
//! These methods extend `ActorState` with view registration and its unlock attempts,
//! fresh-lock updates after lookups,
//! and lookup and content-ID observations.
//! Why:
//! The view lifecycle shares the actor's view map and unlock path,
//! and moving it out of `service_actor_views.rs` keeps that file under its line budget.

/// Import the view types used by registration and observation.
/// What:
///     `UnitView` is one registered unit's actor-side rows;
///     `ViewPayload` is the registration message that builds it.
/// Why:
///     Registration replaces the view map entry and observations update the matching view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { UnitView, ViewPayload } from './service_views.ts';
/// ```
use crate::service_views::{
    UnitView,
    ViewPayload,
};
/// Import the shared keystore answer type checked during registration.
/// What:
///     `KeystoreAnswer` is the four-way answer about the platform keystore.
/// Why:
///     A registration checks whether an unreachable answer is still exhausted before unlocking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KeystoreAnswer } from 'truepeak-core';
/// ```
use truepeak_core::KeystoreAnswer;
/// Import the shared listing row type used by view relocking.
/// What:
///     `PrivacyCacheListed` is one listed audio file's folder,
/// name,
/// size and times.
/// Why:
///     Relocking looks up the unknown rows of the registered view's listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PrivacyCacheListed } from 'truepeak-core';
/// ```
use truepeak_core::PrivacyCacheListed;

/// Import the actor state this module extends.
/// What:
///     `ActorState` owns the view map,
/// cache library and keystore state on the actor thread.
/// Why:
///     Registration and observation run only on that thread and change those fields in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class ActorState { ... }
/// ```
use super::ActorState;

/// View registration,
/// relocking and observation over the actor state.
impl ActorState {
    /// Register one Android view and try to unlock the library from its locks.
    pub(crate) fn register_view(
        &mut self,
        payload: ViewPayload,
    ) -> bool {
        let unit = payload.unit.clone();
        let walk_follows: bool = payload.walk_follows;
        // What:     Build the new view and take the previous view back out of the map.
        // Why:      Comparing the two views directly avoids copying every old row's address,
        //           metadata and page at each rescan.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const nextView = new UnitView(payload);
        // const oldView = this.views.remove(unit);
        // ```
        let next_view: UnitView = UnitView::new(payload);
        let count: usize = next_view.listed.len();
        let old_view: Option<UnitView> = self.views.remove(&unit);
        self.views.insert(unit.clone(), next_view);
        // What:     Remember or clear the pending unseen walk for this unit before unlock work runs.
        // Why:      An index registration waits for the walk's exact times, while a later registration ends the hold.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const endedWalkRows = this.noteWalkOfRegistration(unit, walkFollows);
        // ```
        let ended_walk_rows: Option<Vec<PrivacyCacheListed>> =
            self.note_walk_of_registration(&unit, walk_follows);
        // What:     Drop stale gain-table entries and restart this unit's table fill for the new view.
        // Why:      A replaced or removed file must stop answering its old gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.noteGainTableViewChanged(unit, oldView);
        // ```
        self.note_gain_table_view_changed(&unit, old_view.as_ref());
        tracing::info!(unit = %unit, files = count, "android cache view registered");
        if self.unlocked {
            return true;
        }
        if let Some(exact_rows) = ended_walk_rows
            && !exact_rows.is_empty()
            && self.try_whole_listing_locks(&exact_rows)
        {
            return true;
        }
        if walk_follows {
            return self.try_locks_only(&unit);
        }
        if !self.keystore_known
            || self.keystore_retry.is_some()
            || (matches!(self.keystore, KeystoreAnswer::Unreachable)
                && !self.keystore_unreachable_exhausted)
        {
            return self.try_locks_only(&unit);
        }
        return self.ensure_unlocked(Some(&unit), &[]);
    }

    /// Append fresh locks for one view after its lookups and return how many records were written.
    pub(crate) fn finish_view(
        &mut self,
        unit: &str,
    ) -> u64 {
        if !self.unlocked && !self.ensure_unlocked(Some(unit), &[]) {
            return 0;
        }
        let ActorState {
            library,
            views,
            ..
        } = self;
        let Some(view) = views.get_mut(unit) else {
            return 0;
        };
        let Some(lib) = library.as_mut() else {
            return 0;
        };
        // What:     Pick the rows whose content ID is not known yet.
        // Why:      Known content IDs need no cache read, and a relock takes the rest from cache records.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const missing = view.listed.map((_, i) => i).filter(i => view.contents[i] === null);
        // ```
        let mut missing: Vec<usize> = Vec::new();
        for (index, _listed) in view.listed.iter().enumerate() {
            if view.contents[index].is_none() {
                missing.push(index);
            }
        }
        // What:     Look up only the unknown rows in the unlocked cache's own records.
        // Why:      A record matches a file by name, size and time and carries its content ID,
        //           so no music file is opened during a listing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (missing.length > 0) {
        //   const listed = missing.map(i => view.listed[i]);
        //   const found = lib.lookup(listed, lib.clusters(listed));
        //   view.recordCachedContents(missing, found);
        // }
        // ```
        if !missing.is_empty() {
            // What:     Copy the missing rows into the slice shape the cache lookup takes.
            // Why:      `lookup` returns one answer per input row, aligned with `missing`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const listed = missing.map(i => view.listed[i]);
            // ```
            let mut listed_rows: Vec<PrivacyCacheListed> = Vec::with_capacity(missing.len());
            for index in missing.iter() {
                listed_rows.push(view.listed[*index].clone());
            }
            // What:     Compute each missing row's cache cluster.
            // Why:      `lookup` keys each row's record by its cluster and size-and-time identity.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const clusters = lib.clusters(listedRows);
            // ```
            let clusters: Vec<u64> = lib.clusters(&listed_rows);
            // What:     Read the cache records for the missing rows and record what they say.
            // Why:      The relock gets known content IDs from the cache and never from a music file walk.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const found = lib.lookup(listedRows, clusters); view.recordCachedContents(missing, found);
            // ```
            let lookup_started = std::time::Instant::now();
            match lib.lookup(&listed_rows, &clusters) {
                Ok(found) => view.record_cached_contents(&missing, &found),
                Err(error) => {
                    tracing::warn!(
                        %error,
                        rows = missing.len(),
                        "android view content lookup from cache records failed"
                    );
                }
            }
            let elapsed_ms: u64 =
                u64::try_from(lookup_started.elapsed().as_millis()).unwrap_or(u64::MAX);
            tracing::info!(
                rows = missing.len(),
                elapsed_ms,
                "android view cached content lookup finished"
            );
        }
        match lib.relock(&view.listed, &view.fresh, &view.contents) {
            Ok(written) => {
                view.fresh.fill(false);
                tracing::debug!(
                    unit,
                    tracks = view.listed.len(),
                    written,
                    "android view locks updated"
                );
                return written;
            }
            Err(error) => {
                tracing::warn!(unit, %error, "android view lock update failed");
                return 0;
            }
        }
    }

    /// Record a lookup result in the matching view when one is registered.
    pub(crate) fn observe_lookup(
        &mut self,
        unit: &str,
        listed: &PrivacyCacheListed,
        found: Option<truepeak_core::cache_flow::Track>,
    ) {
        if let Some(view) = self.views.get_mut(unit) {
            view.note_lookup(listed, found);
        }
    }

    /// Record a content ID from a write in the matching view when one is registered.
    pub(crate) fn observe_content(
        &mut self,
        unit: &str,
        listed: &PrivacyCacheListed,
        content: u128,
    ) {
        if let Some(view) = self.views.get_mut(unit) {
            view.note_content(listed, content);
        }
    }
}
