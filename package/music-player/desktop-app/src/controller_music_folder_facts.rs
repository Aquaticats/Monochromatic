//! Known facts map and gain table helpers for the music-folder library.
//!
//! The map holds what is known about each track.
//! It is made once,
//! on the worker's thread,
//! and after that only changed rows are put into it,
//! so no answer makes the controller go through the whole library.

/// Import the parent controller types and helpers.
/// What:
///     `use super::*` brings every name of the parent module into this one.
/// Why:
///     These methods belong to the controller declared there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * from './controller_music_folder';
/// ```
use super::*;
/// Import the two shapes of an answer's library data.
/// What:
///     `FactChanges` holds changed rows and `PreparedLibrary` the whole library.
/// Why:
///     This file takes both over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FactChanges, PreparedLibrary } from './music_folder_library_service';
/// ```
use crate::music_folder_library_service::{
    FactChanges,
    PreparedLibrary,
};
/// Import the facts of every track.
/// What:
///     `KnownFacts` holds a track's length and level by its path.
/// Why:
///     The controller keeps the facts in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KnownFacts } from './sweep_report';
/// ```
use crate::sweep_report::KnownFacts;

/// Known facts map and gain table helpers on the controller.
/// What:
///     `impl Controller` adds methods to the controller from this file.
/// Why:
///     Everything that writes the known facts is in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // More methods of class Controller.
/// ```
impl Controller {
    /// Take over the whole library the worker prepared and hand back its track list.
    /// What:
    ///     `library: PreparedLibrary` is taken by value,
    /// so its parts move here without a copy.
    /// Why:
    ///     The opening costs the controller no work for each track.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// installLibrary(library: PreparedLibrary): PreparedList
    /// ```
    pub(crate) fn install_library(
        &mut self,
        library: PreparedLibrary,
    ) -> crate::prepared_track_list::PreparedList {
        self.replace_known_facts(library.facts);
        // The list moves to the peak cache's thread, which needs no reply to anybody.
        self.peaks.record_gains(library.gains);
        // The tail expression is the return value.
        return library.list;
    }

    /// Put another map in the place of the known facts.
    /// What:
    ///     `&mut self` lends the controller for change.
    ///     `std::mem::replace` swaps two values and returns the old one.
    /// Why:
    ///     Freeing a million rows takes long,
    /// so another thread does it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// replaceKnownFacts(facts: Map<string, KnownFact>): void
    /// ```
    pub(crate) fn replace_known_facts(
        &mut self,
        facts: KnownFacts,
    ) {
        // What:     `lock()` waits for the map's lock and `unwrap_or_else` takes it even after another thread
        //           failed while holding it.  `*` writes through the lock's guard.
        // Why:      The sweep reads this map from its own thread, in short pieces.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const old = knownFacts; knownFacts = facts;
        // ```
        let old: KnownFacts = std::mem::replace(
            &mut *crate::mutex_poison_recovery::lock_recovering_from_poison(
                &self.music_folder_start.known_facts,
            ),
            facts,
        );
        // What:     An empty map holds no memory, so it needs no thread.
        // Why:      A thread for nothing would be waste.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // TS frees memory by itself.
        // ```
        if !old.is_empty() {
            // What:     `move ||` is a closure that owns `old`; `drop` frees it on that new thread.
            // Why:      The controller goes on at once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // queueMicrotask(() => old.clear());
            // ```
            let _detached = std::thread::spawn(move || drop(old));
        }
    }

    /// Put the changed rows of an answer into the known facts and the gain table.
    /// What:
    ///     `changes: FactChanges` is taken by value.
    /// Why:
    ///     The cost follows the number of changed tracks and not the size of the library.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyFactChanges(changes: FactChanges): void
    /// ```
    pub(crate) fn apply_fact_changes(
        &mut self,
        changes: FactChanges,
    ) {
        // `as u64` widens the platform's size type to a 64-bit count.
        self.music_folder_start.entries_visited +=
            (changes.facts.len() + changes.ended.len() + changes.gains.len()) as u64;
        {
            // What:     The braces limit how long the lock is held: it opens when `facts` goes out of scope.
            // Why:      Nothing slow may happen while the sweep could be waiting.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // TS has no locks.
            // ```
            let mut facts = crate::mutex_poison_recovery::lock_recovering_from_poison(
                &self.music_folder_start.known_facts,
            );
            for path in &changes.ended {
                facts.remove(path);
            }
            for (path, fact) in changes.facts {
                facts.insert(&path, fact);
            }
        }
        self.peaks.record_gains(changes.gains);
    }

    /// The level a track starts at,
    /// from the known facts or else from the peak cache's table.
    /// What:
    ///     `&Path` borrows a path,
    /// and `Option<f32>` is a gain or nothing.
    ///     `f32` is a 32-bit number (its sibling `f64` is TS's `number`);
    /// gains are stored this small.
    /// Why:
    ///     A level that just came with an answer is in the facts before the cache's thread has stored it,
    ///     and nothing waits for that thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// knownGain(path: string): number | undefined
    /// ```
    pub(crate) fn known_gain(
        &self,
        path: &Path,
    ) -> Option<f32> {
        // What:     `lock_recovering_from_poison` takes the lock; `if let` runs only for a row with a level.
        // Why:      The braces end the lock before the table is asked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const gain = knownFacts.get(path)?.level?.gain;
        // ```
        {
            let facts = crate::mutex_poison_recovery::lock_recovering_from_poison(
                &self.music_folder_start.known_facts,
            );
            if let Some(fact) = facts.get(path)
                && let Some(level) = fact.level
            {
                return Some(level.gain);
            }
        }
        // The table is asked only when the facts have no level.
        return self.peaks.gain_of_path(path);
    }

    /// The length the folder's facts know for one track,
    /// or nothing when they hold none.
    /// What:
    ///     `&Path` borrows a path,
    /// and `Option<f64>` is a positive length in seconds or nothing.
    /// Why:
    ///     a restored song's decoder can report no length yet while the list already carries one;
    ///     the deck shows that length at once without opening the file for it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// knownDurationSecs(path: string): number | undefined
    /// ```
    pub(crate) fn known_duration_secs(
        &self,
        path: &Path,
    ) -> Option<f64> {
        // What:     `lock_recovering_from_poison` takes the lock; `?` leaves when the row or its length is absent.
        // Why:      the lock is held only for the map read.
        let facts = crate::mutex_poison_recovery::lock_recovering_from_poison(
            &self.music_folder_start.known_facts,
        );
        // `?` returns None when no fact row names this path.
        let fact = facts.get(path)?;
        // `?` returns None when the row holds no length.
        let duration_secs = fact.duration_secs?;
        if duration_secs.is_finite() && duration_secs > 0.0 {
            return Some(duration_secs);
        }
        // A zero or non-finite stored length counts as unknown.
        return None;
    }

    /// Send the refresh plan's audio changes to the library facts.
    /// Why:
    /// one look serves both the queue edit and the facts,
    /// off the disk.
    pub(crate) fn submit_plan_facts(
        &mut self,
        root: &Path,
        plan: &crate::change_plan::Plan,
        observed_metadata: &std::collections::HashMap<PathBuf, (u64, i128)>,
    ) {
        let mut removed_paths: Vec<PathBuf> = Vec::new();
        {
            let tracks = self.queue.tracks();
            for range in &plan.removed {
                for path in &tracks[range.clone()] {
                    removed_paths.push(path.clone());
                }
            }
        }
        let mut changed_paths: Vec<PathBuf> = Vec::new();
        for path in plan.added.iter().chain(plan.touched.iter()) {
            changed_paths.push(path.clone());
        }
        self.submit_watcher_changes(root, &changed_paths, &removed_paths, observed_metadata);
    }
}
