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
/// Import the command a person types and the digits it asks for.
/// What:
///     `SETTLING_COMMAND_WORDS` is the command's own first words,
///     `the_last_four_digits` is what it compares a typed GUID with.
/// Why:
///     The notice and the command have to agree,
/// so both read these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SETTLING_COMMAND_WORDS, theLastFourDigits } from './settling';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::add_state_commands::SETTLING_COMMAND_WORDS;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_words::the_last_four_digits;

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
    let opening: String = format!(
        "the commit service could not prove that the clone `{}` of `{slot}` holds nothing beyond the main checkout, so it left the clone in settling: {reason}. Ways forward: fix what the proof names so the service settles the clone",
        record.clone_dataset
    );
    // `let Some(x) = y else { ... }` takes the recorded GUID out, or leaves through the block.
    // The settling command refuses a record that names no clone, so none is printed for one.
    let Some(recorded) = record.clone_guid else {
        return opening;
    };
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
    // The digits come from the function the command checks them with, so the two cannot differ.
    let quoted_digits: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(the_last_four_digits(recorded).as_bytes());
    return format!(
        "{opening}, or, after confirming the clone may be removed, run `{SETTLING_COMMAND_WORDS} {quoted_slot} --confirm-removal-of {quoted_slot} --confirm-clone-guid {quoted_digits}`"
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
