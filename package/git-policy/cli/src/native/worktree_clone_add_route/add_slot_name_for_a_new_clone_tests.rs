//! Controls for the slot one add takes for a new clone,
//! and for the characters a dataset name can hold.

use super::slot_of_a_new_clone;
use std::path::{
    Path,
    PathBuf,
};

/// The route's worktrees folder,
/// which is the folder a refusal names and the destination is below.
fn the_worktrees_folder() -> PathBuf {
    return PathBuf::from("/repo/.claude/worktrees");
}

/// The destination one slot names below that folder.
fn a_destination(slot: &str) -> PathBuf {
    return the_worktrees_folder().join(slot);
}

/// What:
///  A destination whose last name holds a character a ZFS dataset name cannot
///  hold is refused with a sentence that names the character,
///  and a destination whose name holds only the pool's own characters is taken.
/// Why:
///  This is the one rule that stops shell syntax from reaching a record,
///  and the sentence is what a person reads instead.
///  The set is read off OpenZFS's `valid_char`,
///  so the control states each character the pool accepts,
///  and each it refuses where this crate has a reason to care:
///  the shell's command separators,
///  its quotes and its backtick,
///  the pool's own separators `@` and `#`,
///  the `%` the name checker reads only for the clones it makes itself,
///  and a letter outside ASCII.
#[test]
fn a_slot_a_dataset_name_cannot_hold_is_refused_with_the_character_named() {
    // What: `held` is every character `valid_char` accepts that the slot rule also accepts.
    // Why:  a rule that lost one of them would refuse a worktree a person may name;
    //       a space is the pool's own character that the slot rule refuses first,
    //       and a dot alone is no name a destination holds at all,
    //       because a path type reads `.` as the folder above it.
    let held: &[char] = &['a', 'z', 'A', 'Z', '0', '9', '-', '_', ':'];
    for character in held {
        // What: the name of one character alone, which is the shortest name that states the rule for it.
        let name: String = character.to_string();
        let taken: String = match slot_of_a_new_clone(
            a_destination(name.as_str()).as_path(),
            the_worktrees_folder().as_path(),
        ) {
            Ok(slot) => slot,
            Err(refusal) => panic!("{character} is a character a dataset name holds: {refusal}"),
        };
        assert_eq!(taken, name, "{character} is the slot this name gives");
    }
    // What: a dot inside a name is the pool's own character too,
    //       and a slot named `a.b` is taken.
    let dotted: String = match slot_of_a_new_clone(
        a_destination("a.b").as_path(),
        the_worktrees_folder().as_path(),
    ) {
        Ok(slot) => slot,
        Err(refusal) => panic!("a dot inside a name is a character a dataset holds: {refusal}"),
    };
    assert_eq!(dotted, "a.b", "a dot inside the name is the slot it gives");
    // What: `refused` is the characters this crate has a reason to care about.
    // Why:  each of them is a character no dataset name may hold,
    //       and a name holding one would reach the pool and stop there.
    let refused: &[char] = &[
        ';', '&', '|', '$', '`', '\'', '"', '@', '#', '%', '~', '^', '*', '[', ']', '(', ')',
        '\\', 'é',
    ];
    for character in refused {
        let name: String = format!("a{character}b");
        let refusal: String = slot_of_a_new_clone(
            a_destination(name.as_str()).as_path(),
            the_worktrees_folder().as_path(),
        )
        .expect_err("a character no dataset name holds is refused");
        assert!(refusal.contains(&format!("`{name}`")), "{refusal}");
        assert!(refusal.contains(&format!("`{character}`")), "{refusal}");
        assert!(
            refusal.contains(&format!("U+{:04X}", u32::from(*character))),
            "{refusal}"
        );
        assert!(
            refusal.contains("a ZFS dataset name cannot hold"),
            "{refusal}"
        );
        assert!(refusal.contains("The add wrote nothing"), "{refusal}");
        assert!(refusal.contains("Ways forward:"), "{refusal}");
    }
    // What: a name holding two refused characters earns the sentence for the first of them.
    let first: String = slot_of_a_new_clone(
        a_destination("a;b|c").as_path(),
        the_worktrees_folder().as_path(),
    )
    .expect_err("a `;` is no character a dataset name holds");
    assert!(first.contains("`;`"), "{first}");
    assert!(!first.contains("`|`"), "{first}");
    // What: a destination that names no folder is refused by the key rule.
    // Why:  the add prints that sentence rather than reading an empty slot.
    let no_folder: String = slot_of_a_new_clone(
        Path::new("/"),
        the_worktrees_folder().as_path(),
    )
    .expect_err("the root names no folder the route serves");
    assert!(no_folder.contains("cannot key a record"), "{no_folder}");
    // What: a name the slot rule refuses keeps that rule's own sentence and its way forward.
    // Why:  a space is one character the pool accepts,
    //       and this is the arm of the two that refuses it.
    let spaced: String = slot_of_a_new_clone(
        a_destination("two words").as_path(),
        the_worktrees_folder().as_path(),
    )
    .expect_err("a space is no plain slot name");
    assert!(spaced.contains("plain folder name below"), "{spaced}");
    assert!(spaced.contains("/repo/.claude/worktrees"), "{spaced}");
    assert!(!spaced.contains("a ZFS dataset name"), "{spaced}");
}
