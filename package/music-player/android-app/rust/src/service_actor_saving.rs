//! Debounced automatic saves for the Android cache actor.
//!
//! What:
//! These methods extend `ActorState` with the save deadline,
//! the flush that persists unsaved records,
//! and the dirty-write marker that flushes early at the cache threshold.
//! Why:
//! writes persist about two seconds after the last change and at most ten seconds after the first,
//! and moving these methods out of `service_actor.rs` keeps that file under its line budget.

/// Import shared encrypted peak-cache types from `truepeak-core`.
use truepeak_core::PrivacyCacheLibrary;
/// Import the duration and instant types the save debounce uses.
use std::time::{
    Duration,
    Instant,
};

/// Import the actor state these operations extend.
use super::ActorState;

/// Save debounce delay after the most recent unsaved write (2 seconds).
const SAVE_DEBOUNCE: Duration = Duration::from_secs(2);
/// Maximum wait before unsaved writes are forced to disk (10 seconds).
const SAVE_MAX_WAIT: Duration = Duration::from_secs(10);

/// Report whether the cache's unsaved bytes have reached its flush threshold.
fn cache_over_threshold(lib: &PrivacyCacheLibrary) -> bool {
    return lib.cache().unsaved_bytes() >= lib.cache().unsaved_threshold();
}

/// Save scheduling and flushing over the actor state.
impl ActorState {
    /// What:
    ///     `save_deadline` computes the next automatic save deadline from the dirty timestamps.
    /// Why:
    ///     the actor loop waits no longer than this deadline so unsaved measurements reach disk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// saveDeadline(): number | null {
    ///   const first = this.firstDirty; if (first == null) return null;
    ///   const last = this.lastDirty ?? first;
    ///   return Math.min(last + SAVE_DEBOUNCE, first + SAVE_MAX_WAIT);
    /// }
    /// ```
    pub(crate) fn save_deadline(&self) -> Option<Instant> {
        let first = self.first_dirty?;
        let last = self.last_dirty.unwrap_or(first);
        return Some((last + SAVE_DEBOUNCE).min(first + SAVE_MAX_WAIT));
    }

    /// What:
    ///     `flush` saves unsaved records when the cache has pending bytes and clears the dirty overlay.
    /// Why:
    ///     the save tick,
    ///     threshold,
    ///     explicit flush and shutdown all persist through this one operation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// flush(): void {
    ///   if (!this.unlocked || !this.library) return;
    ///   if (this.library.cache().unsavedBytes() === 0) { this.dirty.clear(); return; }
    ///   this.library.save(); this.dirty.clear(); this.firstDirty = null; this.lastDirty = null;
    /// }
    /// ```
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
        } else {
            // What:     Mark the cache-records preload due again in the next idle step.
            // Why:      The design calls the library's preload again at idle after a save.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.noteSavedForGainTable();
            // ```
            self.note_saved_for_gain_table();
        }
        self.dirty.clear();
        self.first_dirty = None;
        self.last_dirty = None;
    }

    /// What:
    ///     `mark_dirty` records a dirty write and flushes when unsaved bytes reach the cache threshold.
    /// Why:
    ///     a large write burst must persist before the debounce deadline when the cache's byte threshold is crossed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// markDirty(): void {
    ///   const now = performance.now();
    ///   this.firstDirty ??= now; this.lastDirty = now;
    ///   if (this.library && cacheOverThreshold(this.library)) this.flush();
    /// }
    /// ```
    pub(super) fn mark_dirty(&mut self) {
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
}
