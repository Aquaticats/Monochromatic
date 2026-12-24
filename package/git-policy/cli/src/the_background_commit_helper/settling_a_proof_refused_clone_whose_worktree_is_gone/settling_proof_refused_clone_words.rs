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
pub(crate) fn settling_refused_words(
    slot: &str,
    record: &BindingRecord,
    why: &str,
) -> String {
    let guid: String = match record.clone_guid {
        Some(recorded) => recorded.file_name(),
        None => String::from("no recorded clone GUID"),
    };
    let reason: &str = why.trim_end_matches(['.', ' ']);
    // What:     `shell_quote` writes a value as one word a shell reads back unchanged.
    //           `.as_bytes()` views the text as raw bytes, which the quoter takes.
    // Why:      The sentence prints a command a person pastes, so a slot name with a space or a quote
    //           must stay one word. The command refuses a `--` separator, so none is written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedSlot = shellQuote(slot);
    // ```
    let quoted_slot: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(slot.as_bytes());
    // The recorded digits, quoted the same way; the words for "none recorded" stay one word too.
    let quoted_guid: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(guid.as_bytes());
    return format!(
        "the commit service could not prove that the clone `{}` of `{slot}` holds nothing beyond the main checkout, so it left the clone in settling: {reason}. Ways forward: fix what the proof names so the service settles the clone, or, after confirming the clone may be removed, run `git monochromatic-git-policy-cli settle-worktree-clone-record {quoted_slot} --confirm-removal-of {quoted_slot} --confirm-clone-guid {quoted_guid}`",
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
    return words.contains(guid.file_name().as_str());
}
