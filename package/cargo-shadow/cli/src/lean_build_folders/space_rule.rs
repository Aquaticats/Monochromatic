//! What:
//! The free-space bound of the whole-folder step and the accounting that keeps a
//! file system which returns freed space late from making the step keep removing.
//! Why:
//! The owner bound is 344 GiB of free room,
//! or a quarter of the drive's size when the drive is smaller than four times that bound
//! (`doc/decision/owner-answers-of-2026-12-23-on-the-full-home-drive.md`).
//! ZFS returns freed blocks after its transaction group commits,
//! so a step that only re-read `statvfs` would see the old number after every removal
//! and keep removing folders it did not need to remove.
//! This budget counts the disk blocks the step itself deleted,
//! and also takes a larger observed free-room number when one is available,
//! so space freed elsewhere is seen and the step stops as soon as its own removals cover the deficit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const freeRoomBound = (totalBytes: number): number => totalBytes < 4 * FREE_SPACE_BOUND_BYTES ? Math.floor(totalBytes / 4) : FREE_SPACE_BOUND_BYTES
//! class RoomBudget { effectiveFree(): number | undefined; belowBound(): boolean | undefined; credit(bytes: number): void }
//! ```

/// Imports the owner bound and its small-drive multiple.
use crate::lean_policy::{
    FREE_SPACE_BOUND_BYTES,
    SMALL_DRIVE_BOUND_MULTIPLE,
};

/// What:
/// `pub fn free_room_bound(total_bytes: u64) -> u64` is the free-space bound for a drive of this size.
/// Why:
/// The owner's rule is 344 GiB,
/// except that a drive smaller than four times that uses a quarter of its own size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const freeRoomBound = (totalBytes: number): number => totalBytes < 4 * 344 * GIB ? Math.floor(totalBytes / 4) : 344 * GIB
/// ```
pub fn free_room_bound(total_bytes: u64) -> u64 {
    let threshold: u64 = FREE_SPACE_BOUND_BYTES.saturating_mul(SMALL_DRIVE_BOUND_MULTIPLE);
    if total_bytes < threshold {
        return total_bytes / 4;
    }
    return FREE_SPACE_BOUND_BYTES;
}

/// What:
/// `pub struct RoomBudget` is the free-room answer this step decides from.
/// Why:
/// It keeps the first free-room reading and the disk blocks this step has deleted,
/// and it asks the injected free-room reader again before each decision.
/// The larger of the observed number and the first number plus this step's own deletions is used,
/// so a late ZFS answer cannot cause extra removals while a number freed elsewhere is still seen.
/// The reader is owned so the removal job can run in the background while the other steps of the run go on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RoomBudget = { totalBytes: number; boundBytes: number; baseline: number | undefined; credited: number; reading: () => number | undefined }
/// ```
pub struct RoomBudget {
    /// The size of the drive whose free room is read.
    pub total_bytes: u64,
    /// The bound computed from `total_bytes`.
    pub bound_bytes: u64,
    /// The first free-room reading,
    /// or the first later one when the first was unreadable.
    baseline_free: Option<u64>,
    /// The disk blocks this step has deleted since it started.
    credited_bytes: u64,
    /// The injected or real free-room answer.
    reading: Box<dyn FnMut() -> Option<u64> + Send>,
}

/// What one room budget reads and records.
impl RoomBudget {
    /// What:
    /// `pub fn start(total_bytes: u64, reading: Box<dyn FnMut() -> Option<u64> + Send>) -> RoomBudget`
    /// makes a budget with its first reading.
    /// Why:
    /// The bound comes from the drive size and the first reading is the baseline the step's own deletions add to.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static start(totalBytes, reading) { const baseline = reading(); return new RoomBudget(totalBytes, freeRoomBound(totalBytes), baseline, 0, reading) }
    /// ```
    pub fn start(
        total_bytes: u64,
        mut reading: Box<dyn FnMut() -> Option<u64> + Send>,
    ) -> RoomBudget {
        let baseline_free: Option<u64> = reading();
        return RoomBudget {
            total_bytes,
            bound_bytes: free_room_bound(total_bytes),
            baseline_free,
            credited_bytes: 0,
            reading,
        };
    }

    /// What:
    /// `pub fn effective_free(&mut self) -> Option<u64>` is the free room this step decides from now.
    /// Why:
    /// It takes the larger of the observed answer and the baseline plus the disk blocks this step deleted.
    /// The observed answer lets space freed by another program count;
    /// the counted answer keeps a late ZFS free-space number from making the step remove too much.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// effectiveFree() { const observed = this.reading(); if (observed !== undefined) { this.baseline ??= observed - this.credited; return Math.max(observed, this.baseline + this.credited); } return this.baseline === undefined ? undefined : this.baseline + this.credited }
    /// ```
    pub fn effective_free(&mut self) -> Option<u64> {
        let observed: Option<u64> = (self.reading)();
        if let Some(seen) = observed {
            if self.baseline_free.is_none() {
                self.baseline_free = Some(seen.saturating_sub(self.credited_bytes));
            }
            let counted: u64 = self
                .baseline_free
                .unwrap_or(seen)
                .saturating_add(self.credited_bytes);
            return Some(seen.max(counted));
        }
        return self
            .baseline_free
            .map(|baseline| return baseline.saturating_add(self.credited_bytes));
    }

    /// The bound this budget compares free room with.
    pub fn bound_bytes(&self) -> u64 {
        return self.bound_bytes;
    }

    /// What:
    /// `pub fn below_bound(&mut self) -> Option<bool>` says whether the effective free room is below the bound.
    /// Why:
    /// Nothing is removed for room when the answer is no or cannot be read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// belowBound() { const free = this.effectiveFree(); return free === undefined ? undefined : free < this.boundBytes }
    /// ```
    pub fn below_bound(&mut self) -> Option<bool> {
        return self
            .effective_free()
            .map(|free| return free < self.bound_bytes);
    }

    /// What:
    /// `pub fn credit(&mut self, bytes: u64)` adds the disk blocks the step itself deleted.
    /// Why:
    /// This is the count that answers a file system whose free-space number has not moved yet.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// credit(bytes) { this.credited = this.credited + bytes }
    /// ```
    pub fn credit(
        &mut self,
        bytes: u64,
    ) {
        self.credited_bytes = self.credited_bytes.saturating_add(bytes);
    }

    /// What:
    /// `pub fn credited(&self) -> u64` is the disk blocks this step is counting as freed.
    /// Why:
    /// The report names the count behind the decision a person sees.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// credited() { return this.credited }
    /// ```
    pub fn credited(&self) -> u64 {
        return self.credited_bytes;
    }

    /// What:
    /// `pub fn baseline(&self) -> Option<u64>` is the first free-room reading.
    /// Why:
    /// The report shows the reading the count started from.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// baseline() { return this.baseline ?? undefined }
    /// ```
    pub fn baseline(&self) -> Option<u64> {
        return self.baseline_free;
    }
}
