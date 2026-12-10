//! What:
//!  Every sentence a forced removal files when an ending is not made whole:
//!  the refusal of a request the signal stage could not serve,
//!  the one a person reads when a half of the never-end set spared a holder,
//!  the one for a holder that is the command's own session leader or an ancestor of it,
//!  the one for an act that ended some of the holders a scan named and not others,
//!  and the points at which one holder namespace keeps the clone,
//!  which the three sentences about a holder quote.
//! Why:
//!  The act after the plan and the act before the plan refuse the same holder with the same sentence,
//!  so the words are one subject of their own rather than a part of either act,
//!  and `the_acts_shapes_and_endings.rs` reached the linter's code-line limit with them in it
//!  (`doc/decision/rust-files-keep-the-300-line-budget-after-the-vertical-reformat.md`).
//!  The points of a holder's mounts are here because each sentence about a holder quotes them:
//!  the two refusals of a spared holder,
//!  and the sentence of an act that ended some holders and not others.
//!  The file that makes the endings keeps the reading and the line of one ending.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = theActThatCouldNotEndEveryHolder(request, ended, left, requesterWent);
//! ```

use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::shown_so_it_cannot_rewrite_the_line::{
    TheWrappingAroundTheName,
    shown_so_it_cannot_rewrite_the_line,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::AHolderItCannotEnd;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::blocker_end::TheRequestThisCannotServe;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_never_end_set::SparedBy;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_refusal_sentences::{
    WhatTheRemovalHasChanged,
    the_job_to_end_and_the_line_again,
    what_the_removal_has_changed,
    why_no_count_ends_it,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_weighing_the_act_makes::{
    AHolderTheActWeighed,
    TheActTheArmMakes,
};

/// What:
///  `Path` is a borrowed view of a path's own bytes
///  (its siblings are `PathBuf`,
///  which owns such a path and can grow,
///  and `&str`,
///  which must be UTF-8 text).
/// Why:
///  The sentence hands the slot to the delegation that quotes it,
///  and that delegation reads a path,
///  so the slot's own bytes reach the quoter through this borrowed view and are never decoded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string the runtime keeps as bytes; there is no owning/borrowing split.
/// ```
use std::path::Path;

/// What:
///  Where one holder namespace keeps the clone,
///  as that namespace spells it.
/// Why:
///  A sentence that named only the namespace's number would not say which
///  folder the clone stood in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const points = holder.mounts.map((m) => m.mountPoint).join(', ');
/// ```
pub(super) fn the_points(holder: &AHolderTheActWeighed) -> String {
    let mut points: Vec<String> = Vec::with_capacity(holder.mounts.len());
    for mount in &holder.mounts {
        points.push(mount.mount_point.display().to_string());
    }
    return points.join(", ");
}

/// What:
///  One refusal the signal stage answered,
///  in the sentence the act files.
/// Why:
///  The stage refuses a request whole,
///  so nothing was sent and the sentence says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = { said: stageRefusal.said };
/// ```
pub(super) fn the_request_it_could_not_serve(
    slot: &str,
    refusal: TheRequestThisCannotServe,
) -> AHolderItCannotEnd {
    return AHolderItCannotEnd {
        said: format!(
            "{}\n{}",
            refusal.said,
            what_the_removal_has_changed(
                slot,
                WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands
            )
        ),
    };
}

/// What:
///  The sentence a person reads when one holder is spared by a half of the never-end set,
///  with the state the removal is in at the moment the sentence is printed.
/// Why:
///  Two acts of one removal refuse this holder:
///  the act after the plan,
///  where the clone has left its slot,
///  and the act that ends the path holders of the command's own namespace before the plan,
///  where this removal has unmounted nothing and read no mount.
///  The words are one sentence and the state is the caller's,
///  so a person never reads a state the removal is not in.
///  The command word is another program's text,
///  and it enters the line through the escape for the parenthesis the sentence puts around it
///  (`AGENTS.md` rule `SYB`).
///  One half of the set owes a person the line to run again:
///  a locked holder of the unit the command itself runs in is freed by ending it,
///  and the owner's answer of 2026-12-02 has the refusal name the job and the line
///  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
///  the section "A two-force removal stops and names its own shell").
///  The line is the one the refusal for the command's own shell prints,
///  and `the_job_to_end_and_the_line_again` builds it from the same slot,
///  so the two refusals say it one way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(refusalOfAHolderAHalfSpares(slot, holder, half, changed));
/// ```
pub(super) fn the_refusal_of_a_holder_a_half_spares(
    slot: &str,
    holder: &AHolderTheActWeighed,
    half: SparedBy,
    changed: WhatTheRemovalHasChanged,
) -> String {
    return format!(
        "two forces were given, and process {} ({}) in mount namespace {} holds the clone at {} through {}, and {}: nothing was ended.\n{}{}",
        holder.proved.pid,
        shown_so_it_cannot_rewrite_the_line(
            holder.command.as_str(),
            TheWrappingAroundTheName::Parentheses,
        ),
        holder.namespace,
        the_points(holder),
        holder.how.said(),
        why_no_count_ends_it(half, holder.spared_by_group.as_str()),
        what_the_removal_has_changed(slot, changed),
        the_job_to_end_and_the_line_again(slot, half)
    );
}

/// What:
///  The sentence a person reads when one holder is the command's own session leader
///  or one of its ancestors,
///  with the state the removal is in at the moment the sentence is printed.
/// Why:
///  Ending either would end the job that asked,
///  so the command may not,
///  and the child it detaches is the one that can;
///  the two acts that may meet such a holder print one sentence,
///  and the state clause is the caller's for the reason the half's sentence gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(refusalOfAHolderTheCommandMayNotEnd(slot, holder, changed));
/// ```
pub(super) fn the_refusal_of_a_holder_the_command_may_not_end(
    slot: &str,
    holder: &AHolderTheActWeighed,
    changed: WhatTheRemovalHasChanged,
) -> String {
    return format!(
        "two forces were given, and process {} ({}) in mount namespace {} holds the clone at {} through {}, and that process is this command's own session leader or one of its ancestors, so this command may not end it: nothing was ended.\n{}",
        holder.proved.pid,
        shown_so_it_cannot_rewrite_the_line(
            holder.command.as_str(),
            TheWrappingAroundTheName::Parentheses,
        ),
        holder.namespace,
        the_points(holder),
        holder.how.said(),
        what_the_removal_has_changed(slot, changed)
    );
}

/// What:
///  The sentence a person reads when the act ended some of the holders a scan named and not others.
/// Why:
///  A stranger has to tell three things apart from one line:
///  what this act ended,
///  what it did not end,
///  and the state the removal is in,
///  which is a clone already unmounted from its slot with its destruction plan written and nothing destroyed.
///  A sentence that said only "nothing else was changed" was false of the slot and named no holder it ended
///  (the alpha.58 read's Findings 6 and 10).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(theActThatCouldNotEndEveryHolder(request, ended, left, requesterWent));
/// ```
pub(super) fn the_act_that_could_not_end_every_holder(
    request: &TheActTheArmMakes<'_>,
    ended: &[String],
    left: &[String],
    the_requester_went: bool,
) -> String {
    // What: what this act ended, as the lines that would have gone into the report.
    // Why:  a person who reads that the act stopped has to know what it already did, because no later command
    //       restores a process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const itEnded = ended.length === 0 ? 'It ended no holder.' : `It ended:\n${ended.join('\n')}`;
    // ```
    let it_ended: String = if ended.is_empty() {
        String::from("It ended no holder.")
    } else {
        format!("It ended:\n{}", ended.join("\n"))
    };
    // What: why no further signal was sent, in this act's own cause.
    // Why:  a requester that went and a holder that would not end are two states a person meets with two
    //       different next acts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const why = theRequesterWent ? '...' : '...';
    // ```
    let why: &'static str = if the_requester_went {
        "The process that asked for this removal went before the act had ended every holder, so no further signal was sent; a holder the act had already asked may have ended, and this line cannot say which."
    } else {
        "The act stops at a holder it could not end, and no further signal is sent."
    };
    // What: the slot as one shell word, quoted where the text becomes a command and nowhere earlier.
    // Why:  a slot is a folder name a person typed and may hold a space, a quote, a `$`, a backtick or a line break,
    //       so two commands that print it bare tell the person to run something other than what the sentence says.
    // Gotcha: this folder asks the delegation the crate keeps beside the quoter, for the reason the line that names
    //       a child of this act gives: `rust/folder-uses-links` closes this folder against the quoter's own folder,
    //       and the delegation decides no spelling of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quotedSlot = shellQuote(Path.from(request.slot));
    // ```
    let quoted_slot: String =
        crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote(Path::new(request.slot));
    return format!(
        "two forces were given, and this removal of the slot `{slot}` ({dataset}) could not end every holder the holder scan named.\n\
         {why}\n\
         {it_ended}\n\
         It did not end:\n{left}\n\
         Nothing was destroyed: this command had already unmounted the clone from `{slot}` and written its destruction plan, and that plan stands. Every holder named as not ended still holds what it held.\n\
         Ways forward: read the holders named above, release each one, and run `git worktree remove -- {quoted_slot}` again, which adopts that plan and proves every name in it again before it destroys anything; `git monochromatic-git-policy-cli cancel-worktree-removal -- {quoted_slot}` puts the clone back at its slot while the plan records nothing destroyed, and it restores none of the processes this act ended.\n",
        left = left.join("\n"),
        slot = request.slot,
        dataset = request.dataset
    );
}
