//! What:
//!  The one sentence a person reads when the proof for a proof-refused clone
//!  whose worktree is gone cannot be given.
//! Why:
//!  The sentence names what is missing and the two ways forward:
//!  fix what the proof names so the service settles the clone,
//!  or confirm the clone may be removed and run the settling command.
//!  A person needs the clone's dataset,
//!  its slot and its recorded GUID to act.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sentence = settlingRefusedWords(slot, clone, guid, why);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
/// What a person can do about a settling clone,
/// and whether its worktree is gone.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::whether_the_recorded_worktree_is_gone::{
    the_next_step_for_a_settling_clone,
    the_worktree_is_gone,
};

/// What:
///  The sentence recorded when one clone's proof cannot be given.
/// Why:
///  The reason names the missing proof and what a person can do,
///  by whether the worktree is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentence = settlingRefusedWords(slot, record, why);
/// ```
pub(crate) fn settling_refused_words(
    slot: &str,
    record: &BindingRecord,
    why: &str,
) -> String {
    let reason: &str = why.trim_end_matches(['.', ' ']);
    // The service settles only a clone whose worktree is gone, so only there does mending the proof help it.
    let before: &str = if the_worktree_is_gone(record) {
        "fix what the proof names so the service settles the clone, or "
    } else {
        ""
    };
    let step: String = the_next_step_for_a_settling_clone(slot, record);
    return format!(
        "the commit service could not prove that the clone `{}` of `{slot}` holds nothing beyond the main checkout, so it left the clone in settling: {reason}. Ways forward: {before}{step}",
        record.clone_dataset
    );
}
