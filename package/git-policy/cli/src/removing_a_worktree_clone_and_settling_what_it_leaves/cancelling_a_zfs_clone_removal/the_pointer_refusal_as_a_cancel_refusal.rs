//! What:
//!  The pointer refusal as the cancel command's,
//!  with the slot it named.
//! Why:
//!  The reader's arms carry the details a person needs,
//!  and the command's exit code follows the design's split.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const refusal = ofPointer(slot, pointerRefusal);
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
pub(crate) fn of_pointer(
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
