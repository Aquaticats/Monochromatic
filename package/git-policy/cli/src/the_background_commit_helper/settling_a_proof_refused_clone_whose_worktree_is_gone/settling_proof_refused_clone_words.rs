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
pub fn settling_refused_words(
    slot: &str,
    record: &BindingRecord,
    why: &str,
) -> String {
    let guid: String = match record.clone_guid {
        Some(recorded) => recorded.file_name(),
        None => String::from("no recorded clone GUID"),
    };
    let reason: &str = why.trim_end_matches(['.', ' ']);
    return format!(
        "the commit service could not prove that the clone `{}` of `{slot}` holds nothing beyond the main checkout, so it left the clone in settling: {reason}. Ways forward: fix what the proof names so the service settles the clone, or, after confirming the clone may be removed, run `git monochromatic-git-policy-cli settle-worktree-clone-record {slot} --confirm-removal-of {slot} --confirm-clone-guid {guid}`",
        record.clone_dataset
    );
}

/// Whether `record`'s clone GUID is the one the given text names,
/// for a control that asks the words carry the recorded identity.
pub fn the_words_name_the_recorded_guid(
    words: &str,
    record: &BindingRecord,
) -> bool {
    let Some(guid) = record.clone_guid else {
        return false;
    };
    return words.contains(guid.file_name().as_str());
}
