//! What:
//!  The two sentences that name the settling command of a slot whose clone is gone:
//!  one for a plan whose head word says this run cannot have destroyed it,
//!  and one for a plan the pool could not prove the clone absent for.
//! Why:
//!  Both print the same command with the slot quoted twice,
//!  and both build it from values rather than from the stop,
//!  so they sit here and the file that walks every stop keeps to its own subject.
//!  A person reaches them at a slot that is already an empty folder,
//!  and the command each names is the one a removal never runs for them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = theSettlingCommandOfACloneAlreadyGone(slot, path, head);
//! ```

/// Import the borrowed path a sentence names its plan by.
use std::path::Path;

/// What:
///  The sentence of a slot whose clone is proved gone while the plan's head word says no destroy of
///  this run's may have sent it.
/// Why:
///  A removal never settles a head it did not request,
///  so the way forward is the settling command and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theSettlingCommandOfACloneAlreadyGone(slot, path, head): string
/// ```
pub(super) fn the_settling_command_of_a_clone_already_gone(
    slot: &str,
    path: &Path,
    head: &str,
) -> String {
    // What: the slot as one shell word, spelled by the crate's one quoter through the delegation this folder takes it
    //       through.
    // Why:  the settling command below prints it twice, and a slot may hold a space, a quote or a `;`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedSlot = shellQuote(slot);
    // ```
    let quoted_slot: String = crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote(Path::new(slot));
    return format!(
        "the clone of the slot `{slot}` is proved gone, and the plan at {} says `head={head}`, so this run cannot have destroyed it. Nothing was changed. Ways forward: `git monochromatic-git-policy-cli settle-worktree-clone-record {quoted_slot} --confirm-removal-of {quoted_slot} --confirm-clone-guid <guid>` is the command for a clone destroyed outside its removal; a removal never settles a head it did not request.",
        path.display()
    );
}

/// What:
///  The sentence of a standing plan whose clone the pool could not prove gone,
///  which is the state neither resume path is taken from.
/// Why:
///  The two ways forward differ by the head word:
///  a plan whose head is `gone` is the finish pass's,
///  and one that is not is either the settling command or a removal run again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theSettlingCommandWhereTheAbsenceIsUnproved(slot, path, head, reason): string
/// ```
pub(super) fn the_settling_command_where_the_absence_is_unproved(
    slot: &str,
    path: &Path,
    head: &str,
    reason: &str,
) -> String {
    // What: the slot as one shell word, spelled by the crate's one quoter through the delegation beside it.
    // Why:  the settling command the second way forward prints names it twice, and a slot may hold a `;`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedSlot = shellQuote(slot);
    // ```
    let quoted_slot: String = crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote(Path::new(slot));
    return format!(
        "the destruction plan for the slot `{slot}` stands at {}, and the pool could not prove whether the clone it names is gone ({reason}), so this removal takes neither resume path and changes nothing. Nothing was unmounted, nothing was destroyed, no intent was filed and no plan was written. Ways forward: {} Read the plan's own file for the names it records as destroyed, and run the removal again once the pool answers; a removal never decides a path from a read that stopped.",
        path.display(),
        if head == "gone" {
            format!(
                "a plan whose head is `gone` is settled by the finish pass once the pool answers, and the settling command refuses it"
            )
        } else {
            format!(
                "run `git monochromatic-git-policy-cli settle-worktree-clone-record {quoted_slot} --confirm-removal-of {quoted_slot} --confirm-clone-guid <guid>` for a clone destroyed outside its removal, or run the removal again and it resumes the plan"
            )
        }
    );
}
