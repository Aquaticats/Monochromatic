//! What:
//!  The one line the two management words print about a forced act of their slot:
//!  the receipt the act's child filed,
//!  read under the slot's own record and the plan that still stands.
//! Why:
//!  `cancel-worktree-removal` and `settle-worktree-clone-record` are the two
//!  words a person runs when a removal did not finish,
//!  and a forced act's child returns to nobody,
//!  so its failure reaches a person only where a command reads that slot
//!  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
//!  "Whether a failure in the detached child is printed by the next command",
//!  way B).
//!  The line is read before the word runs and printed first,
//!  so a word that goes on to refuse still says what the act came to,
//!  and it is read again on every run until the plan is ended,
//!  which needs no state to know.
//!  This file holds the read and no words of its own:
//!  the sentence is `removal_stop_sentences.rs`'s,
//!  where every sentence a person acts on for a removal lives.
//!  Nothing here writes,
//!  which is the pick's own promise:
//!  the receipt is the authority,
//!  and no marker records that a line was printed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const line = theFailedActsLineAWordSays({ commonDir, slot });   // string | undefined
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_failed_acts_receipt_line::{
    TheSlotsReceiptLine,
    the_failed_acts_line_of_a_slot,
};
use std::path::Path;

/// What:
///  The line a management word prints about the slot it names,
///  or nothing when the slot says nothing about a forced act.
/// Why:
///  Both words hold a slot and their repository and nothing else,
///  so one call is the whole of what each of them owes the pick,
///  and the answer's folder is the account's own record home,
///  which the reader names where it reads the plan,
///  because the two words' folder of uses may only lose uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = theFailedActsLineAWordSays({ commonDir, slot });
/// ```
pub(crate) fn the_failed_acts_line_a_word_says(ask: &TheSlotAWordReads<'_>) -> Option<String> {
    // What: the line about a handed-on removal of this slot that finished with something left,
    // and then the line about a forced act that stopped short.
    // Why: a removal handed on to a new program removes the binding the receipt's reader starts from,
    // so the two are the two states one slot can be in after a hand-over,
    // and a slot is in one of them:
    // the record and the receipt answer one read of the same folder,
    // and a word that found both would print both rather than drop the one a person
    // has not read (`the_record_of_a_handed_on_removal.rs`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handedOn = theLineOfAHandedOnRemoval({ commonDir, slot });
    // const act = theFailedActsLineOfASlot({ commonDir, slot });
    // return handedOn === undefined ? act : act === undefined ? handedOn : `${handedOn}\n${act}`;
    // ```
    let handed_on: Option<String> =
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_record_of_a_handed_on_removal::the_line_of_a_handed_on_removal(
            ask.common_dir,
            ask.slot,
        );
    let act: Option<String> = the_failed_acts_line_of_a_slot(&TheSlotsReceiptLine {
        common_dir: ask.common_dir,
        slot: ask.slot,
    });
    return match (handed_on, act) {
        (Some(left), Some(right)) => Some(format!("{left}\n{right}")),
        (Some(left), None) => Some(left),
        (None, right) => right,
    };
}

/// What:
///  The repository and the slot one management word reads.
/// Why:
///  The two are one question,
///  so no caller may pair a slot with another repository's plan folder,
///  and the answer's folder is the account's own record home,
///  which no caller names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheSlotAWordReads = { commonDir: string; slot: string };
/// ```
pub(crate) struct TheSlotAWordReads<'a> {
    /// The repository's common Git directory.
    pub(crate) common_dir: &'a Path,
    /// The slot the word's own arguments name.
    pub(crate) slot: &'a str,
}

/// What:
///  The words one word prints,
///  with the line about a forced act that did not finish in front of them.
/// Why:
///  The line is first,
///  so a person reads what the act came to before the report or refusal,
///  and a command whose slot says nothing prints its words unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = act === undefined ? words : `${act}\n${words}`;
/// ```
pub(crate) fn with_the_acts_line(
    act: Option<&str>,
    words: &str,
) -> String {
    // What: the act's line, or nothing, with the newline that puts the words below it.
    // Why:  a word whose report already ends in a newline must not gain a blank line, and one with no act's line is its own text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = act === undefined ? '' : `${act}\n`;
    // ```
    let first: String = match act {
        Some(line) => format!("{line}\n"),
        None => String::new(),
    };
    return format!("{first}{words}");
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_receipt_of_a_failed_act_a_word_says_tests.rs"]
mod tests;
