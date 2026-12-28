//! What:
//!  The sentence a removal prints when the handler stops an unmount at `slot-identity`,
//!  naming both running the removal again and `cancel-worktree-removal`.
//! Why:
//!  An old root handler answers `slot-identity` when the slot record is gone after a reboot,
//!  and the sentence has to name the two ways that work rather than an unidentified holder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sentence = theSlotIdentityStopSentence(step, said);
//! ```

/// What:
///  The stop sentence for an unmount step named `slot-identity`.
/// Why:
///  The step word and what the handler said are the object a person acts on,
///  and both ways forward are named in the words that follow them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return `the unmount step ... Ways forward: run the removal again, or run cancel-worktree-removal ...`;
/// ```
pub(super) fn the_slot_identity_stop_sentence(
    step: &str,
    said: &str,
) -> String {
    return format!(
        "the unmount step `{step}` did not prove the clone absent ({said}), so the removal stops before it records a destruction plan and before the forced act is asked. Nothing was destroyed, every snapshot and bookmark stands, and the clone either stays where the step left it or stands at its slot again. Ways forward: run the removal again, or run `git monochromatic-git-policy-cli cancel-worktree-removal <slot>` to request the mount back."
    );
}
