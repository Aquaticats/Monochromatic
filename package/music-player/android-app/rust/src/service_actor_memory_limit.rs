//! Applying a new memory limit to the open cache library and the in-memory gain table.
//!
//! What:
//! `ActorState::set_memory_limit` resolves the automatic or chosen whole-MB limit,
//! calls `PrivacyCacheLibrary::set_cap` and the gain table's `set_budget`,
//! schedules another preload and library walk for a higher limit,
//! and logs a failed save while keeping the new limit.
//! Why:
//! The settings screen can change the memory limit while the service runs;
//! a lower limit evicts at once and a higher limit fills again at idle.

/// Import the shared memory budget splitter for the gain table's share.
/// What:
///     `cache_budget::split(cap).gain_table` is the byte budget the table receives inside the cache cap.
/// Why:
///     The library and table limits must come from one cap split so their sum stays within the chosen limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as cacheBudget from "./cache_budget.ts";
/// ```
use truepeak_core::cache_budget;

/// Import the whole-MB to byte budget conversion shared with service creation.
/// What:
///     `memory_limit_budget` returns `(cap, transient)` for an automatic or chosen limit.
/// Why:
///     A running limit change uses the same device rule as the service's first opening.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { memoryLimitBudget } from "./service_memory_limit.ts";
/// ```
use crate::service_memory_limit::memory_limit_budget;

/// Import the actor state this module extends.
/// What:
///     `ActorState` owns the cache library,
/// gain table,
/// fill progress and memory cap on the actor thread.
/// Why:
///     The limit message is applied only on the actor thread,
/// so no lock protects these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class ActorState { ... }
/// ```
use super::ActorState;

/// Memory-limit operations performed on the actor thread.
impl ActorState {
    /// Apply one automatic or chosen memory limit to the library,
    /// gain table,
    /// and idle fill.
    /// What:
    ///     `pub(crate) fn set_memory_limit(&mut self, megabytes: Option<usize>)` resolves the cap,
    ///     calls `PrivacyCacheLibrary::set_cap` and logs any save error while keeping the limit,
    ///     sets the table's `set_budget` to `cache_budget::split(cap).gain_table`,
    ///     and on a higher cap schedules another preload and restarts the library walk when the table was full.
    /// Why:
    ///     The settings change must evict a lower limit at once,
    ///     fill a higher limit at idle,
    ///     and keep the chosen limit even when saving unsaved records fails.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setMemoryLimit(megabytes: number | undefined): void {
    ///   const [cap, transient] = memoryLimitBudget(megabytes);
    ///   const oldCap = this.memoryCap;
    ///   const wasFull = this.gainTable.entryCount() >= this.gainTable.entryCapacity();
    ///   if (this.library) { try { this.library.setCap(cap, transient); } catch (e) { log.warn(e); } }
    ///   this.memoryCap = cap;
    ///   this.gainTable.setBudget(cacheBudget.split(cap).gainTable);
    ///   if (cap > oldCap) {
    ///     if (this.unlocked && this.fill.firstScreenSeen) this.fill.preloadDue = true;
    ///     if (wasFull) { this.fill.viewCursors.clear(); this.fill.libraryWalkDone = false; }
    ///   }
    /// }
    /// ```
    pub(crate) fn set_memory_limit(
        &mut self,
        megabytes: Option<usize>,
    ) {
        // What:     Resolve the requested limit into the new resident cap and transient sort budget.
        // Why:      The library's setter and the gain table's split both come from this one cap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [cap, transient] = memoryLimitBudget(megabytes);
        // ```
        let (cap, transient): (usize, usize) = memory_limit_budget(megabytes);
        // What:     Remember the previous resident cap before updating it.
        // Why:      Comparing the old and new cap decides whether the limit rose or fell.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const oldCap = this.memoryCap;
        // ```
        let old_cap: usize = self.memory_cap;
        // What:     Check whether the table was at its entry bound before resizing it.
        // Why:      A higher limit must walk the library again precisely when the old table was full.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const wasFull = this.gainTable.entryCount() >= this.gainTable.entryCapacity();
        // ```
        let table_was_full: bool =
            self.gain_table.entry_count() >= self.gain_table.entry_capacity();
        // What:     Apply the new cap and transient budget to the open library when one exists.
        // Why:      set_cap resizes every generation at once, evicts on a lower cap, and keeps the limit even on error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.library) { try { this.library.setCap(cap, transient); } catch (e) { log.warn(e); } }
        // ```
        if let Some(library) = self.library.as_mut() {
            // What:     Keep the save result so a failed save is logged without abandoning the limit.
            // Why:      set_cap already stored the cap and resized the stores before attempting the save.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const saved = library.setCap(cap, transient);
            // ```
            let applied: std::io::Result<()> = library.set_cap(cap, transient);
            if let Err(error) = applied {
                #[cfg(test)]
                {
                    self.memory_limit_save_failures += 1;
                }
                // What:     Log the failed save while the cap change stays in force.
                // Why:      The person's chosen limit must hold even when the disk refuses the save.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // log.warn({ err, cap }, "android cache memory limit save failed; keeping the new limit");
                // ```
                tracing::warn!(
                    %error,
                    cap,
                    "android cache memory limit save failed; keeping the new limit"
                );
            }
        }
        // What:     Store the new resident cap on the actor state.
        // Why:      A later limit change compares against the cap currently in force.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.memoryCap = cap;
        // ```
        self.memory_cap = cap;
        // What:     Store the transient sort budget that came with the new resident cap.
        // Why:      A test and diagnostics read the exact pair the library received.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.memoryTransient = transient;
        // ```
        self.memory_transient = transient;
        // What:     Give the gain table its share of the new cap with one snapshot change.
        // Why:      A lower cap evicts non-startable entries at once and a higher one opens room for more.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainTable.setBudget(cacheBudget.split(cap).gainTable);
        // ```
        self.gain_table
            .set_budget(cache_budget::split(cap).gain_table);
        // What:     Handle a raised limit by scheduling preload again and restarting a full table's library walk.
        // Why:      The design fills a higher cap at idle and revisits library rows the old bound skipped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (cap > oldCap) { ... }
        // ```
        if cap > old_cap {
            // What:     Schedule preload again when the first screen is already active and cache is unlocked.
            // Why:      Preload waits for the first screen, and a higher cap refills the chunk cache at idle.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.unlocked && this.fill.firstScreenSeen) this.fill.preloadDue = true;
            // ```
            if self.unlocked && self.gain_table_fill.first_screen_seen {
                self.gain_table_fill.preload_due = true;
            }
            // What:     Restart the library walk when the table had been full before the raise.
            // Why:      Rows skipped at the old bound can now enter, and a finished walk must run again from the start.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (wasFull) { this.fill.viewCursors.clear(); this.fill.libraryWalkDone = false; }
            // ```
            if table_was_full {
                self.gain_table_fill.view_cursors.clear();
                self.gain_table_fill.library_walk_done = false;
                // What:     Forget which startable tracks were tried, and begin their pages and visible rows again.
                // Why:      The lower limit may have evicted some of them; the fill skips a tried track, so it would come
                //           back only with the walk through the whole library. A track still held is skipped anyway.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // fill.visitedPriority.clear(); fill.playing?.restart(); fill.open?.restart();
                // fill.visiblePageCursor = 0; fill.visibleSearchCursor = 0;
                // ```
                self.gain_table_fill.visited_priority.clear();
                if let Some(cursor) = self.gain_table_fill.playing.as_mut() {
                    cursor.restart();
                }
                if let Some(cursor) = self.gain_table_fill.open.as_mut() {
                    cursor.restart();
                }
                self.gain_table_fill.visible_page_cursor = 0;
                self.gain_table_fill.visible_search_cursor = 0;
            }
        }
    }
}
