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
//! const line = theFailedActsLineAWordSays({ commonDir, slot, receipts });   // string | undefined
//! ```

use crate::worktree_clone_mount_protocol::clone_mount_receipts_folder::ReceiptsFolder;
use crate::worktree_clone_removal_proof_and_plan::the_failed_acts_receipt_line::{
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
///  and the folder arrives as a value,
///  because the release reads one folder and a control may not write under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = theFailedActsLineAWordSays({ commonDir, slot, receipts });
/// ```
pub(crate) fn the_failed_acts_line_a_word_says(ask: &TheSlotAWordReads<'_>) -> Option<String> {
    return the_failed_acts_line_of_a_slot(&TheSlotsReceiptLine {
        common_dir: ask.common_dir,
        slot: ask.slot,
        receipts: ask.receipts,
    });
}

/// What:
///  The repository,
///  the slot and the receipts folder one management word reads.
/// Why:
///  The three are one question,
///  so no caller may pair a slot with another repository's plan folder,
///  and the release names the live folder once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheSlotAWordReads = { commonDir: string; slot: string; receipts: ReceiptsFolder };
/// ```
pub(crate) struct TheSlotAWordReads<'a> {
    /// The repository's common Git directory.
    pub(crate) common_dir: &'a Path,
    /// The slot the word's own arguments name.
    pub(crate) slot: &'a str,
    /// The folder the act's child files its receipt in.
    pub(crate) receipts: &'a ReceiptsFolder,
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
