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
/// Import what a person can do about a settling clone.
/// What:
///     `the_next_step_for_a_settling_clone` words it by whether the worktree is gone.
/// Why:
///     The notice and `doctor` have to say the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theNextStepForASettlingClone } from './next-step';
/// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::the_next_step_for_a_settling_clone::the_next_step_for_a_settling_clone;
/// The digits a control looks for.
#[cfg(test)]
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_words::the_last_four_digits;
/// The one answer to whether the recorded worktree is gone.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::whether_the_recorded_worktree_is_gone::the_worktree_is_gone;

/// What:
///  The sentence recorded when one clone's proof cannot be given.
/// Why:
///  The reason names the missing proof and what a person can do,
///  including the settling command with the clone's own GUID.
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

/// Whether `record`'s clone GUID is the one the given text names,
/// for a control that asks the words carry the recorded identity.
#[cfg(test)]
pub(crate) fn the_words_name_the_recorded_guid(
    words: &str,
    record: &BindingRecord,
) -> bool {
    let Some(guid) = record.clone_guid else {
        return false;
    };
    return words.contains(the_last_four_digits(guid).as_str());
}
