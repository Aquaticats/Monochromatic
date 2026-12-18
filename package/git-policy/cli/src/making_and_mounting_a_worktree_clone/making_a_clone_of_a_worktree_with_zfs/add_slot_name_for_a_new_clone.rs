//! What:
//!  The slot name one add takes for a new clone,
//!  and the two refusals a destination earns before that add writes anything.
//! Why:
//!  The record family is keyed by the slot,
//!  which is the destination's last path component,
//!  so a name no plain folder name can hold has no record to key.
//!  The clone is the dataset `<container>/<slot>`,
//!  and the pool judges that name when the clone is asked for,
//!  which is after the add has written its claim and its record.
//!  Several sentences of the unfinished-add states print a bare slot,
//!  inside a command a person pastes,
//!  so a slot a record can hold must hold no shell syntax either.
//!  That state is L4 of the second-pass read of this release,
//!  `doc/second-pass-read-of-0.6.1-alpha.67-of-2026-12-07-the-removal-and-what-ends-processes.md`.
//!  The rule stays here rather than beside the slot rule the store shares,
//!  because every reader of a record that already exists goes on as it did,
//!  and this is the one place a slot is named for a clone that does not exist.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const slot = slotOfANewClone(destination, worktreesParent); // throws the sentence
//! ```

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_of;
use std::path::Path;

/// What:
///  The slot a destination names for a new clone below the route's folder,
///  or the sentence the add prints instead of taking that name.
/// Why:
///  One call answers both refusals a name can earn,
///  so the add cannot take the first and forget the second,
///  and the sentence that refuses names the folder to try again below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function slotOfANewClone(destination: Path, worktreesParent: Path): string; // throws
/// ```
///
/// # Errors
/// The destination names no folder,
/// its last component is not UTF-8,
/// it holds a path separator or names a folder above,
/// it starts with a dot,
/// it holds a space or a control character,
/// or it holds a character a ZFS dataset name cannot hold.
pub(super) fn slot_of_a_new_clone(
    destination: &Path,
    worktrees_parent: &Path,
) -> Result<String, String> {
    // What: `slot_of` answers the destination's last component,
    //       or the sentence the key rule refuses it with.
    // Why:  the map hands that refusal to the add with the way forward this route can offer,
    //       which the rule that keys a record cannot know.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const slot = slotOf(destination); // throws
    // ```
    let slot: String = match slot_of(destination) {
        Ok(slot) => slot,
        Err(reason) => {
            return Err(format!(
                "the ZFS clone route cannot key a record for this add: {reason}. Ways forward: name the worktree with a plain folder name below {}, or remove the record that blocks the name.",
                worktrees_parent.display()
            ));
        }
    };
    // What: the first character of the name that no dataset name may hold.
    // Why:  the clone is named from this slot,
    //       so the pool would refuse it after the add had written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (character !== undefined) throw theSentence(slot, character);
    // ```
    if let Some(character) = a_character_a_dataset_cannot_hold(slot.as_str()) {
        return Err(sentence_for_a_character_a_dataset_cannot_hold(
            slot.as_str(),
            character,
        ));
    }
    // What: the slot, as the one name every record of this add is keyed by.
    // Why:  the caller has no second place to read it from,
    //       and a name judged twice could be judged differently.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return slot;
    // ```
    return Ok(slot);
}

/// What:
///  The first character of `name` that OpenZFS refuses in a dataset name,
///  or nothing when every character of the name is one a name may hold.
/// Why:
///  The pool judges this name when the clone is asked for,
///  so asking the pool's rule here refuses the add before it writes,
///  rather than after the pool has refused the clone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aCharacterADatasetCannotHold(name: string): string | undefined
/// ```
fn a_character_a_dataset_cannot_hold(name: &str) -> Option<char> {
    for character in name.chars() {
        if !a_dataset_name_may_hold(character) {
            // What: `Some(character)` is the present arm of `Option<char>`,
            //       which is "one character, or nothing".
            // Why:  the sentence names this one,
            //       so a name holding several is told by its first.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return character;
            // ```
            return Some(character);
        }
    }
    // What: `None` is the absent arm of `Option`,
    //       and the answer for a name every dataset may be called.
    // Why:  the caller reads `None` as "no character refuses this name".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///  Whether OpenZFS accepts one character anywhere in a name:
///  a letter of either case,
///  a digit,
///  a hyphen,
///  an underscore,
///  a dot,
///  a colon,
///  or a space.
/// Why:
///  It is the pool's own `valid_char`,
///  which OpenZFS `zfs-2.4.4` writes at `module/zcommon/zfs_namecheck.c`:59 to `:65`,
///  and which this package's container check already cites.
///  The set is therefore neither this crate's guess nor narrower than the pool's.
///  A `%` is left out on purpose:
///  the name checker reads it for the temporary clones OpenZFS makes itself,
///  and a name a person gives is read by `valid_char` alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DATASET_NAME = /^[A-Za-z0-9_.: -]$/;   // `valid_char`: the pool's own set
/// ```
fn a_dataset_name_may_hold(character: char) -> bool {
    return character.is_ascii_alphanumeric()
        || character == '-'
        || character == '_'
        || character == '.'
        || character == ':'
        || character == ' ';
}

/// What:
///  The sentence an add prints instead of taking a slot the pool cannot hold:
///  the slot,
///  the character,
///  its code point,
///  the pool's rule,
///  that the add wrote nothing,
///  and the way forward.
/// Why:
///  A person reads one line and needs the name,
///  the byte that is wrong where the byte is invisible,
///  and the rule the byte broke,
///  or the next attempt is a guess.
///  The code point is what tells the blanks apart,
///  a space,
///  a hardened space,
///  and an ideographic space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sentenceForACharacterADatasetCannotHold(slot: string, character: string): string
/// ```
fn sentence_for_a_character_a_dataset_cannot_hold(
    slot: &str,
    character: char,
) -> String {
    // What: the sentence, with the slot, the character and its code point filled in.
    // Why:  `format!` builds one owned `String`, which the caller hands to the person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `the ZFS clone route cannot ...`;
    // ```
    return format!(
        "the ZFS clone route cannot make the clone this add names: the slot `{slot}` holds `{character}` (U+{:04X}), and a ZFS dataset name cannot hold that character, because the pool's own rule accepts only letters, digits, `-`, `_`, `.`, `:` and a space there (`valid_char`, `module/zcommon/zfs_namecheck.c`). The add wrote nothing: no claim, no record, no plan and no clone. Ways forward: name the worktree with those characters and run the add again.",
        u32::from(character)
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_slot_name_for_a_new_clone_tests.rs"]
mod tests;
