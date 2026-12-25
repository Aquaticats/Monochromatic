//! The free room of a drive,
//! the bound below which a cleaning program removes more than age asks for,
//! and sizes as a person reads them.

/// What:
/// `use std::path::Path;` imports the borrowed path type.
/// Why:
/// The free room of a drive is asked through a path on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a string
/// ```
use std::path::Path;

/// What:
/// `use rustix::fs::statvfs;` imports the question what a file system holds.
/// Why:
/// Total and free room come from its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statfsSync } from 'node:fs';
/// ```
use rustix::fs::statvfs;

/// One gibibyte.
pub const GIB: u64 = 1 << 30;

/// The free space below which the build-folder step removes the least-recently-built folder next:
/// 344 GiB.
/// The owner's decision of 2026-12-23 names the measurement behind it:
/// the drive lost 343.5 GiB within one pass on 2026-12-22,
/// between 07:17 and 10:22,
/// measured in `journalctl --user --unit=cargo-shadow-lean.service`,
/// and rounded up to 344 GiB
/// (`doc/decision/owner-answers-of-2026-12-23-on-the-full-home-drive.md`,
/// "The cleanup of build folders has to be stronger").
/// On a drive smaller than four times this bound (1,376 GiB) the bound is a quarter of the drive's size instead.
pub const FREE_SPACE_BOUND_BYTES: u64 = 344 * GIB;

/// The multiple of `FREE_SPACE_BOUND_BYTES` below which the bound becomes a quarter of the drive's size:
/// four,
/// as the owner decided on 2026-12-23.
pub const SMALL_DRIVE_BOUND_MULTIPLE: u64 = 4;

/// What:
/// `pub fn free_bytes(path: &Path) -> Option<u64>` is the space an unprivileged user can still write on the file system of a path.
/// Why:
/// The report compares it before and after the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const freeBytes = (path: string): number => statfsSync(path).bavail * statfsSync(path).bsize;
/// ```
pub fn free_bytes(path: &Path) -> Option<u64> {
    let stats = statvfs(path).ok()?;
    return Some(stats.f_bavail.saturating_mul(stats.f_frsize));
}

/// What:
/// `pub fn total_bytes(path: &Path) -> Option<u64>` is the size of the file system a path sits on,
/// by blocks times fragment size.
/// Why:
/// The build-folder step uses a quarter of the drive's size when the drive is smaller than four times its 344 GiB bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const totalBytes = (path: string): number => statfsSync(path).blocks * statfsSync(path).bsize;
/// ```
pub fn total_bytes(path: &Path) -> Option<u64> {
    let stats = statvfs(path).ok()?;
    return Some(stats.f_blocks.saturating_mul(stats.f_frsize));
}

/// What:
/// `pub fn gib(bytes: u64) -> String` writes bytes as gibibytes with two decimals.
/// Why:
/// Reports compare figures in one unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gib = (bytes: number): string => (bytes / 2 ** 30).toFixed(2);
/// ```
pub fn gib(bytes: u64) -> String {
    return format!("{:.2} GiB", bytes as f64 / (1_u64 << 30) as f64);
}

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
