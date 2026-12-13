//! What:
//!  Translate a slot's Git pointer error into the cancellation command's refusal.
//! Why:
//!  A pointer for another registration calls for a different command.
//!  A damaged pointer stops this command in the requested slot.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const refusal = ofPointer(slot, pointerError);
//! ```

use super::cancel_refusal::CancelRefusal;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::clone_slot_git_pointer::GitPointerRefusal;

/// What:
///  The pointer refusal as this command's,
///  with the slot it named.
/// Why:
///  The reader's own arms carry the details a person needs,
///  and this command's exit code follows the design's split:
///  another registration is the caller's mistake,
///  and a damaged pointer is the operation failing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = ofPointer(slot, pointerRefusal);
/// ```
pub(super) fn of_pointer(
    slot: &str,
    refusal: &GitPointerRefusal,
) -> CancelRefusal {
    return match refusal {
        GitPointerRefusal::AnotherRegistration {
            points_at,
            wanted,
            ..
        } => CancelRefusal::ASlotOfAnotherRepository {
            slot: String::from(slot),
            points_at: points_at.display().to_string(),
            this_repository: wanted.display().to_string(),
        },
        other => CancelRefusal::ThePointerIsNotOneGitdirLine {
            slot: String::from(slot),
            said: other.message(),
        },
    };
}
