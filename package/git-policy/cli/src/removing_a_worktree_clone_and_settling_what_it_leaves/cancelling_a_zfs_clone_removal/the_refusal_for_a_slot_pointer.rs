//! What:
//!  Explain why a slot's Git pointer stopped cancellation.
//! Why:
//!  A pointer for another registration calls for a different command.
//!  A damaged pointer calls for a repair of the same slot.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const text = otherRegistration(slot, pointsAt, thisRepository);
//! ```

/// Name both registrations so the caller can choose the right checkout.
pub(super) fn other_registration(
    slot: &str,
    points_at: &str,
    this_repository: &str,
) -> String {
    return format!(
        "the slot `{slot}` belongs to another checkout: its `.git` pointer names `{points_at}`, and this repository's slot is registered at `{this_repository}`. Nothing was changed. Ways forward: run the command inside the repository that owns the slot, or name a slot of this repository."
    );
}

/// Keep the pointer reader's explanation with the slot that needs attention.
pub(super) fn damaged(
    slot: &str,
    said: &str,
) -> String {
    return format!(
        "the removal of the slot `{slot}` cannot be reversed: its `.git` pointer could not be read ({said}). Nothing was mounted and nothing was changed. Ways forward: an administrator restores the slot's pointer, or repairs the registration the slot names; a damaged pointer is never treated as a removal's."
    );
}
