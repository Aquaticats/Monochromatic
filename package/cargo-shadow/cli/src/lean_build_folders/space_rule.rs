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

/// What:
/// `pub use monochromatic_old_leftover_removal::free_room::{RoomBudget, free_room_bound};` names the accounting of free room,
/// which lives in the package both cleaning programs use.
/// Why:
/// The image step of the Podman program weighs the same bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { RoomBudget, freeRoomBound } from 'old-leftover-removal';
/// ```
pub use monochromatic_old_leftover_removal::free_room::{
    RoomBudget,
    free_room_bound,
};
