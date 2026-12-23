//! Early time-lock attempts for folders finished during an Android library listing.
//!
//! What:
//! These methods extend `ActorState` with one finished folder's time-lock attempt,
//! using only the file names,
//! sizes and times the listing reported.
//! Why:
//! a folder's locks can open the cache secret while the library is still being listed,
//! so the tracks listed so far have their levels without waiting for the whole scan or the keystore.

/// Import the shared cache listing and opened types from `truepeak-core`.
use truepeak_core::{
    PrivacyCacheListed,
    PrivacyCacheOpened,
};
/// Import the pass-through folder rule shared with the desktop actor.
use truepeak_core::cache_flow::pass_through_folder;

/// Import the actor state these operations extend.
use super::ActorState;

/// Nanoseconds in one whole second,
/// used to tell exact times from whole-second fallbacks.
const WHOLE_SECOND_NS: i128 = 1_000_000_000;

/// Early folder time-lock attempts over the actor state.
impl ActorState {
    /// Add one report's rows to every pending walk's exact listing,
    /// preferring fractional times over their whole-second fallback and skipping exact duplicates.
    fn remember_exact_walk_rows(
        &mut self,
        files: &[PrivacyCacheListed],
    ) {
        for existing in self.pending_walks.values_mut() {
            'rows: for row in files {
                for held in existing.iter_mut() {
                    if held.folder != row.folder || held.name != row.name || held.size != row.size {
                        continue;
                    }
                    if held.mtime_ns == row.mtime_ns {
                        continue 'rows;
                    }
                    let held_floor: i128 = held.mtime_ns - held.mtime_ns.rem_euclid(WHOLE_SECOND_NS);
                    let row_floor: i128 = row.mtime_ns - row.mtime_ns.rem_euclid(WHOLE_SECOND_NS);
                    if held.mtime_ns != held_floor && row.mtime_ns == held_floor {
                        continue 'rows;
                    }
                    if row.mtime_ns != row_floor && held.mtime_ns == row_floor {
                        *held = row.clone();
                        continue 'rows;
                    }
                }
                existing.push(row.clone());
            }
        }
    }

    /// What:
    ///     `try_folder_locks_report` tries one finished folder's time locks while the cache is still closed,
    ///     using only the names,
    ///     sizes and times the listing reported.
    /// Why:
    ///     The listing reports each folder as it finishes,
    ///     so a folder lock opens the cache before the last folder is listed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tryFolderLocksReport(folder: string[], files: Listed[]): void {
    ///   if (this.unlocked || files.length === 0 || folder.length === 0) return;
    ///   if (passThroughFolder(folder, files)) return;
    ///   if (this.library?.tryFolderLocks(folder, files)) this.noteFolderLockOpened();
    /// }
    /// ```
    pub(crate) fn try_folder_locks_report(
        &mut self,
        folder: &[String],
        files: &[PrivacyCacheListed],
    ) {
        // What:     Return at once once the cache is open, or when there is nothing to try.
        // Why:      An open cache is not asked again, and an empty report carries no lock members.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.unlocked || files.length === 0 || folder.length === 0) return;
        // ```
        if self.unlocked || files.is_empty() || folder.is_empty() {
            return;
        }
        // What:     Add this report's rows to each pending walk's exact listing.
        // Why:      The whole listing's exact times, root locks included, are tried once more when the walk ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.rememberExactWalkRows(files);
        // ```
        self.remember_exact_walk_rows(files);
        // What:     Skip a pass-through folder holding no own files and one child folder.
        // Why:      Its subtree's lock records equal that child's records, so trying it repeats work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (passThroughFolder(folder, files)) return;
        // ```
        if pass_through_folder(folder, files) {
            tracing::debug!(folder_depth = folder.len(), "skipping a pass-through folder's early time locks");
            return;
        }
        // What:     Count one finished-folder attempt for the host test counter.
        // Why:      The tests pin which folders were asked and that an open cache is not asked again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.folderLockAttempts += 1;
        // ```
        #[cfg(test)]
        {
            self.folder_lock_attempts += 1;
        }
        // What:     Call the core folder-lock helper over every still-closed generation.
        // Why:      It reads the stored lock records by member digests and opens no music file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = this.library?.tryFolderLocks(folder, files) ?? { ok: true, opened: false };
        // ```
        let outcome = match self.library.as_mut() {
            Some(library) => library.try_folder_locks(folder, files),
            None => return,
        };
        match outcome {
            Ok(true) => self.note_folder_lock_opened(folder),
            Ok(false) => {}
            Err(error) => {
                tracing::warn!(
                    %error,
                    folder_depth = folder.len(),
                    "android peak cache early folder lock attempt failed"
                );
            }
        }
    }

    /// What:
    ///     `note_folder_lock_opened` records an early folder-time-lock opening and releases waiting callers.
    /// Why:
    ///     A track start,
    ///     a selected-track open and a keystore reseal must see the same unlocked state
    ///     an opening at view registration produces.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// noteFolderLockOpened(folder: string[]): void {
    ///   this.opened = "timeLock"; this.unlocked = true; this.keystoreRetry = null;
    ///   this.keystoreUnreachableExhausted = false; this.queueResealForLock(); this.answerUnlockSettled();
    /// }
    /// ```
    fn note_folder_lock_opened(
        &mut self,
        folder: &[String],
    ) {
        tracing::info!(folder_depth = folder.len(), "android peak cache opened from an early folder time lock");
        self.opened = Some(PrivacyCacheOpened::TimeLock);
        self.unlocked = true;
        self.keystore_retry = None;
        self.keystore_unreachable_exhausted = false;
        self.queue_reseal_for_lock();
        self.answer_unlock_settled();
    }
}
