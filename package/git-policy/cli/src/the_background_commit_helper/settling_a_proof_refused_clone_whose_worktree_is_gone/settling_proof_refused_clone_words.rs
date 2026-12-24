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
/// by what its recorded name answers.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::whether_the_recorded_worktree_is_gone::{
    TheNameAnswers,
    the_ways_forward,
};

/// What:
///  The sentence recorded when one clone's proof cannot be given.
/// Why:
///  The reason names the missing proof and what a person can do,
///  by whether the worktree is gone and what the clone's name answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentence = settlingRefusedWords(slot, record, why, live);
/// ```
pub(crate) fn settling_refused_words(
    slot: &str,
    record: &BindingRecord,
    why: &str,
    live: &TheNameAnswers,
) -> String {
    let reason: &str = why.trim_end_matches(['.', ' ']);
    let ways: String = the_ways_forward(slot, record, live);
    return format!(
        "the commit service could not prove that the clone `{}` of `{slot}` holds nothing beyond the main checkout, so it left the clone in settling: {reason}. Ways forward: {ways}",
        record.clone_dataset
    );
}
