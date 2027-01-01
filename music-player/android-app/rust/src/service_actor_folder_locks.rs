//! Early time-lock attempts for folders finished during an Android library listing.
//!
//! What:
//! These methods extend `ActorState` with one finished folder's time-lock attempt,
//! using only the file names,
//! sizes and times the listing reported.
//! Why:
//! a folder's locks can open the cache secret while the library is still being listed,
//! so the tracks listed so far have their levels without waiting for the whole scan or the keystore.

/// Import the hash map for finding a file the walk has reported before.
/// What:
///     `HashMap` is the standard library's table from a key to a value.
/// Why:
///     Looking through every earlier file for each new one takes far too long in a large library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: new Map<string, number[]>()
/// ```
use std::collections::HashMap;

/// Import the pass-through folder rule shared with the desktop actor.
use truepeak_core::cache_flow::pass_through_folder;
/// Import the shared cache listing and opened types from `truepeak-core`.
use truepeak_core::{
    PrivacyCacheListed,
    PrivacyCacheOpened,
};

/// Import the actor state these operations extend.
use super::ActorState;

/// Nanoseconds in one whole second,
/// used to tell exact times from whole-second fallbacks.
const WHOLE_SECOND_NS: i128 = 1_000_000_000;

/// What:
///     `PendingWalk` is the unseen folder walk the cache waits for:
///     the unit it lists,
///     and every file it has reported with its exact time.
/// Why:
///     The old cache's locks carry exact times,
///     so no new cache may be started before the walk has brought them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingWalk = { unit: string; rows: Listed[]; places: Map<string, number[]> };
/// ```
pub(crate) struct PendingWalk {
    /// Unit identity the walk lists.
    unit: String,
    /// Files reported so far,
    /// in the order they came.
    rows: Vec<PrivacyCacheListed>,
    /// Where files of one folder,
    /// name and size stand in `rows`,
    /// so a further report of one is found without looking through all.
    places: HashMap<(Vec<String>, String, u64), Vec<usize>>,
}

/// Collecting what the walk reports.
impl PendingWalk {
    /// Start waiting for the walk of one unit.
    fn new(unit: String) -> PendingWalk {
        return PendingWalk {
            unit,
            rows: Vec::new(),
            places: HashMap::new(),
        };
    }

    /// Add one reported file,
    /// preferring a time with a fraction to the same time cut to its second.
    fn add(
        &mut self,
        row: &PrivacyCacheListed,
    ) {
        let place = self
            .places
            .entry((row.folder.clone(), row.name.clone(), row.size))
            .or_default();
        for index in place.iter() {
            let held: &mut PrivacyCacheListed = &mut self.rows[*index];
            if held.mtime_ns == row.mtime_ns {
                return;
            }
            let held_floor: i128 = held.mtime_ns - held.mtime_ns.rem_euclid(WHOLE_SECOND_NS);
            let row_floor: i128 = row.mtime_ns - row.mtime_ns.rem_euclid(WHOLE_SECOND_NS);
            if row.mtime_ns == held_floor {
                return;
            }
            if held.mtime_ns == row_floor {
                *held = row.clone();
                return;
            }
        }
        place.push(self.rows.len());
        self.rows.push(row.clone());
    }
}

/// Early folder time-lock attempts over the actor state.
impl ActorState {
    /// What:
    ///     `note_walk_of_registration` keeps track of the one walk the service runs at a time,
    ///     and returns the files of the walk this registration ends.
    /// Why:
    ///     A registration that a walk follows waits for that walk,
    ///     and keeps what a cancelled one of the same unit already reported.
    ///     Any registration ends the wait for a walk of another unit,
    ///     which was cancelled when the folder was changed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const held = this.pendingWalk?.unit === unit ? this.pendingWalk : null;
    /// this.pendingWalk = walkFollows ? (held ?? new PendingWalk(unit)) : null;
    /// return walkFollows ? null : held?.rows;
    /// ```
    pub(super) fn note_walk_of_registration(
        &mut self,
        unit: &str,
        walk_follows: bool,
    ) -> Option<Vec<PrivacyCacheListed>> {
        let taken: Option<PendingWalk> = self.pending_walk.take();
        let held: Option<PendingWalk> = match taken {
            Some(walk) if walk.unit == unit => Some(walk),
            _ => None,
        };
        if walk_follows {
            let walk: PendingWalk = match held {
                Some(walk) => walk,
                None => PendingWalk::new(unit.to_owned()),
            };
            self.pending_walk = Some(walk);
            return None;
        }
        return match held {
            Some(walk) => Some(walk.rows),
            None => None,
        };
    }

    /// Stop waiting for the walk of `unit` and return the files it reported,
    /// or nothing when no walk of that unit is awaited.
    pub(super) fn take_walk_of(
        &mut self,
        unit: &str,
    ) -> Option<Vec<PrivacyCacheListed>> {
        let matches: bool = match self.pending_walk.as_ref() {
            Some(walk) => walk.unit == unit,
            None => false,
        };
        if !matches {
            return None;
        }
        return match self.pending_walk.take() {
            Some(walk) => Some(walk.rows),
            None => None,
        };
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
        // What:     Add this report's rows to the exact listing of the walk that is awaited.
        // Why:      The whole listing's exact times, root locks included, are tried once more when the walk ends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const file of files) this.pendingWalk?.add(file);
        // ```
        if let Some(walk) = self.pending_walk.as_mut() {
            for listed in files {
                walk.add(listed);
            }
        }
        // What:     Skip a pass-through folder holding no own files and one child folder.
        // Why:      Its subtree's lock records equal that child's records, so trying it repeats work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (passThroughFolder(folder, files)) return;
        // ```
        if pass_through_folder(folder, files) {
            tracing::debug!(
                folder_depth = folder.len(),
                "skipping a pass-through folder's early time locks"
            );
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
        tracing::info!(
            folder_depth = folder.len(),
            "android peak cache opened from an early folder time lock"
        );
        self.opened = Some(PrivacyCacheOpened::TimeLock);
        self.unlocked = true;
        self.keystore_retry = None;
        self.keystore_unreachable_exhausted = false;
        self.queue_reseal_for_lock();
        self.answer_unlock_settled();
    }
}
