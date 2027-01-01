//! What:
//!  The words of two stops the removal prints after its unmount:
//!  a plan write the filesystem refused,
//!  whose sentence names the state the clone is in and the way back,
//!  and the clause every other stop after the unmount carries.
//! Why:
//!  Both sentences are long,
//!  and both are built from values rather than from the stop,
//!  so they sit here where the words of each state stand together
//!  and the file that walks every stop keeps to its own subject.
//!  Neither asks a stop anything:
//!  the caller hands the sentence it has already built,
//!  which keeps this file below the one the stops are matched in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = thePlanWriteThatFailedSentence(slot, path, said, whatBecameOfTheClone);
//! const afterTheUnmount = theUnmountClause(slot, theStopSentence);
//! ```

/// Import what became of the clone when a plan write refused,
///  which decides the state clause and the way back.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::WhatBecameOfTheClone;
/// Import the borrowed path a sentence names its plan by.
use std::path::Path;

/// What:
///  The sentence of a plan write that refused:
///  what could not be written,
///  that this removal had already unmounted the clone,
///  the state the clone is in,
///  and the way back that state has with the slot quoted.
/// Why:
///  The write stands before the destroy is asked,
///  between a batch's answers,
///  or after the head's proof,
///  so one fixed sentence said "the clone stands" where the pool had proved it gone,
///  and none of them said the clone had left its slot
///  (finding L1 of the second-pass read of `0.6.1-alpha.67`,
///  of 2026-12-07).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// thePlanWriteThatFailedSentence(slot, path, said, whatBecameOfTheClone): string
/// ```
pub(super) fn the_plan_write_that_failed_sentence(
    slot: Option<&str>,
    path: &Path,
    said: &str,
    what_became_of_the_clone: WhatBecameOfTheClone,
) -> String {
    // What: the slot as the two parts of the sentence name it:
    //       the clause that says the clone is out of it, and the cancellation command that puts the clone back.
    // Why:  every reachable write names a slot, and the two line builders that stand before a destroy is asked name
    //  none, so the sentence says what it can rather than quoting a name it has not got.
    //  A quoted slot keeps a space, a quote or a `;` one word, and the mark ends the command's options so a slot
    //  that begins with a dash is read as a slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [theSlot, cancelled] = slot === undefined ? ['', 'cancel-worktree-removal -- <slot>'] : [` \`${slot}\``, `cancel-worktree-removal -- ${shellQuote(slot)}`];
    // ```
    let (the_slot, cancelled): (String, String) = match slot {
        Some(named) => {
            let quoted_slot: String =
                crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote(Path::new(named));
            (
                format!(" `{named}`"),
                format!(
                    "`git monochromatic-git-policy-cli cancel-worktree-removal -- {quoted_slot}`"
                ),
            )
        }
        None => (
            String::new(),
            String::from("`git monochromatic-git-policy-cli cancel-worktree-removal -- <slot>`"),
        ),
    };
    // What: the sentence about the clone and the way back that its state allows, which the site of the refused write
    //       decided.
    // Why:  a state that is unproved has no way back a person can take without reading the pool again, and a clone
    //  the pool proved gone has no cancellation at all, so each state names its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [state, wayBack] = aboutTheCloneOf(whatBecameOfTheClone, cancelled);
    // ```
    let (the_state, the_way_back): (&str, String) = match what_became_of_the_clone {
        WhatBecameOfTheClone::Destroyed => (
            "The pool has proved the clone destroyed, so nothing of it stands.",
            format!(
                "run the removal again, which adopts the plan and finishes this removal's records without destroying anything twice; {cancelled} refuses a clone that is gone, because nothing puts one back."
            ),
        ),
        WhatBecameOfTheClone::Unproved => (
            "This removal asked the pool to destroy the clone and the pool has not proved whether it took it, so whether the clone stands is unproved.",
            format!(
                "run the removal again, which proves the clone's absence before it sends anything, or {cancelled}, which puts the clone back at its slot where the pool still answers it and refuses where the clone is gone."
            ),
        ),
        WhatBecameOfTheClone::Standing => (
            "The clone still stands on the pool.",
            format!(
                "{cancelled} puts the clone back at its slot while the plan records nothing destroyed, or run the removal again, which adopts the plan and finishes it."
            ),
        ),
    };
    return format!(
        "the destruction plan at {} could not hold what this removal had to record ({said}). This removal had already unmounted the clone from its slot{the_slot} before it wrote, so the slot's own folder holds no clone any more. {the_state} No further request was sent, and the intent and the plan are kept. Ways forward: repair what refused the write, then {the_way_back} Read the plan's file in the wrapper's plan folder and the clone's own snapshots too; a name the plan calls `planned` may already be gone, and a later attempt settles such a name by a fresh read before anything is sent for it.",
        path.display()
    );
}

/// What:
///  The clause a stop raised after the unmount carries:
///  the stop's own sentence,
///  then where the clone is,
///  then the way back with the slot quoted.
/// Why:
///  The five stops this clause is added to are raised before the unmount as well,
///  so their own sentences cannot carry it,
///  and a person who reads only those looks for work in an underlay the next mount covers
///  (finding L3 of the second-pass read of `0.6.1-alpha.67`,
///  of 2026-12-07).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theUnmountClause(slot, theStopSentence): string
/// ```
pub(super) fn the_unmount_clause(
    slot: &str,
    the_stop_sentence: &str,
) -> String {
    // What: the slot as one shell word, spelled by the crate's one quoter through the delegation beside it.
    // Why:  the cancellation command names it, and a slot that begins with a dash reaches the program as an option.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedSlot = shellQuote(slot);
    // ```
    let quoted_slot: String = crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote(Path::new(slot));
    return format!(
        "{the_stop_sentence}\nThis removal had already unmounted the clone from its slot `{slot}` before this stop, so the folder the slot names holds no clone any more. Ways forward: `git monochromatic-git-policy-cli cancel-worktree-removal -- {quoted_slot}` puts the clone back at its slot where the plan records no destroy, and refuses where one stands recorded, or run the removal again once what this stop names is repaired."
    );
}

/// What:
///  The sentence of the stop an arm was returning,
///  then the sentence of the plan write that failed after it.
/// Why:
///  The arm's own fault is what a person acts on first,
///  and the refused write is the record that now says less than the pool does,
///  so both are read and the order is the arm's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theArmAndThePlanWrite(theStopSentence, thePlanWriteSentence): string
/// ```
pub(super) fn the_arm_and_the_plan_write(
    the_stop_sentence: &str,
    the_plan_write_sentence: &str,
) -> String {
    return format!("{the_stop_sentence}\n{the_plan_write_sentence}");
}
