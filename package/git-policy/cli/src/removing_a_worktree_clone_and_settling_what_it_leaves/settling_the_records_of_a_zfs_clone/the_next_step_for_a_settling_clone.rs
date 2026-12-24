//! What:
//!  What a person can do about a clone that is still settling:
//!  run the add again where its worktree stands,
//!  and remove the clone and its records where the worktree is gone.
//! Why:
//!  An add run for a gone worktree would make a new worktree nobody asked for.
//!  The settling command refuses while the clone still stands,
//!  and `git worktree remove` answers "not a working tree" once the registration is gone,
//!  so the clone is destroyed first and the command then removes its records.
//!  The notice and `doctor` both ask this one function.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const step = theNextStepForASettlingClone(slot, record);
//! ```

/// The two flags and the digits the settling command reads.
use super::settling_words::{
    CONFIRM_GUID_FLAG,
    CONFIRM_REMOVAL_FLAG,
    the_last_four_digits,
};
/// The command's own words.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::add_state_commands::SETTLING_COMMAND_WORDS;
/// The record that names the clone and its worktree.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
/// The one answer to whether the recorded worktree is gone.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::whether_the_recorded_worktree_is_gone::the_worktree_is_gone;
/// Import the shell quoting of one word.
/// What:
///     `shell_quote` writes bytes as one word a shell reads back unchanged.
/// Why:
///     A person pastes the commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellQuote } from './shell-words';
/// ```
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote;

/// What:
///  The words that say what to do,
///  to stand after "Ways forward:"
///  or "What to do:".
///  `&str` is borrowed text and `String` is owned text.
/// Why:
///  A record with no clone GUID gets no command:
///  the settling command refuses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theNextStepForASettlingClone(slot: string, record: Binding): string
/// ```
pub(crate) fn the_next_step_for_a_settling_clone(
    slot: &str,
    record: &BindingRecord,
) -> String {
    if !the_worktree_is_gone(record) {
        // `format!` builds the text with the slot in its place.
        return format!("run the add again at `{slot}`");
    }
    // `let Some(..) = .. else` takes the recorded GUID out, or leaves through the block.
    let Some(guid) = record.clone_guid else {
        return String::from(
            "read the binding record: it names no clone, so no command of this release settles it",
        );
    };
    // `.as_bytes()` views the text as the raw bytes the quoter takes.
    let dataset: String = shell_quote(record.clone_dataset.as_bytes());
    let quoted_slot: String = shell_quote(slot.as_bytes());
    let digits: String = shell_quote(the_last_four_digits(guid).as_bytes());
    return format!(
        "after confirming the clone and everything in it may be lost, run `zfs destroy -r -- {dataset}` and then `{SETTLING_COMMAND_WORDS} {quoted_slot} {CONFIRM_REMOVAL_FLAG} {quoted_slot} {CONFIRM_GUID_FLAG} {digits}`"
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_next_step_for_a_settling_clone_tests.rs"]
mod tests;
