//! What:
//!  Why the act went on in a child of the command's own session,
//!  as one value with three shapes:
//!  a holder the command may not end where it stands,
//!  a holder of the unit or control group the command itself runs in,
//!  or both together.
//!  Such a value answers two questions a person's line needs:
//!  the clause that says why a child was asked for,
//!  and the one thing they can do about the holder.
//! Why:
//!  Three sentences read one reason:
//!  the line the command prints when the rest of its removal went on in a child,
//!  the refusal it files when that child could not be started,
//!  and the line it prints when the child did not say which session it started.
//!  So the reason is one subject of its own rather than a part of any of the three,
//!  and `the_childs_act.rs` reached the linter's code-line limit with it in
//!  (`doc/decision/rust-files-keep-the-300-line-budget-after-the-vertical-reformat.md`).
//!  The reason is read from the weighing that made the decision
//!  (`the_reasons_the_weighing_gave`) and never written into a line,
//!  because a line naming the first reason for the second holder sent a person to look
//!  for an ancestor that was not there
//!  (the gate read of 2026-12-01,
//!  item 1).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const reasons = theReasonsTheWeighingGave(weighed);   // one value, or nothing
//! ```

use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::shown_so_it_cannot_rewrite_the_line::{
    TheWrappingAroundTheName,
    shown_so_it_cannot_rewrite_the_line,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_never_end_set::SparedBy;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_weighing_the_act_makes::AHolderTheActWeighed;

/// What:
///  Why the act went on in a child of the command's own session,
///  as the weighing found it:
///  a holder the command may not end where it stands,
///  a holder of the unit or control group the command itself runs in,
///  or both together.
/// Why:
///  The two are different next acts for a person,
///  so a line that named one for the other sends them to a process they cannot find.
///  The other reasons a holder is spared are no reason to hand the act on:
///  the machine's first process and anything above the command's own unit refuse the removal in both reads,
///  so no answer of this shape names them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheReasonTheChildIsAsked = 'a-process-this-command-may-not-end' | { kind: 'in-this-commands-group'; group } | { kind: 'both'; group };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum TheReasonTheChildIsAsked {
    /// A holder is a process this command may not end where it stands:
    /// the command itself,
    /// the leader of its own session,
    /// or a program it was started from.
    AProcessThisCommandMayNotEnd,
    /// A holder stands in the unit or control group the command itself runs in,
    /// which is the group's own name as the never-end set reads it.
    AProcessOfItsOwnGroup {
        /// The unit's name,
        /// or the group's path where the line names no unit.
        group: String,
    },
    /// Both of the above,
    /// each by its own reading.
    Both {
        /// The unit's name,
        /// or the group's path where the line names no unit.
        group: String,
    },
}

impl TheReasonTheChildIsAsked {
    /// What:
    ///  Why a child is asked for,
    ///  in one clause a person who has not read this code understands:
    ///  where such a process stands,
    ///  how that place is the command's own,
    ///  and why a process there cannot be ended from where the command stands.
    /// Why:
    ///  The clause is the same words in the line and in the two refusals beside it,
    ///  so a person reads one reason rather than three spellings of it,
    ///  and neither reason is stated in a word this package invented.
    ///  The group's clause is `why_it_runs_in_group`'s,
    ///  escaped there before it enters a line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reasons.why();
    /// ```
    pub(crate) fn why(&self) -> String {
        let beneath: &str = "a process that holds the clone is one this command may not end from where it stands: this command itself, the leader of its own session, or a program it was started from, and a process that ends one of those does not go on to finish the removal";
        return match self {
            TheReasonTheChildIsAsked::AProcessThisCommandMayNotEnd => String::from(beneath),
            TheReasonTheChildIsAsked::AProcessOfItsOwnGroup {
                group,
            } => format!(
                "a process that holds the clone {}",
                why_it_runs_in_group(group.as_str())
            ),
            TheReasonTheChildIsAsked::Both {
                group,
            } => format!(
                "{beneath}, and another process that holds the clone {}",
                why_it_runs_in_group(group.as_str())
            ),
        };
    }

    /// What:
    ///  The one thing a person can do about the holder,
    ///  in a sentence of its own.
    /// Why:
    ///  The child ends that holder either way,
    ///  so the person's act is to keep the next one from being ended:
    ///  a holder the command runs beneath cannot be kept at all,
    ///  and a holder of the command's own group is kept by ending that job first or by giving the removal
    ///  a unit or scope of its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reasons.whatAPersonCanDo();
    /// ```
    pub(super) fn what_a_person_can_do(&self) -> String {
        let beneath: &str = "Nothing keeps such a process: a program the child ends cannot be restored, and every command this removal was started from stops with it.";
        let about_the_group: &str = "The child ends every process of that group that holds the clone, so a command you had running in it stops with them: end that job yourself before the removal runs again, or run the removal from a unit or scope of its own (`systemd-run --user --scope`).";
        return match self {
            TheReasonTheChildIsAsked::AProcessThisCommandMayNotEnd => String::from(beneath),
            TheReasonTheChildIsAsked::AProcessOfItsOwnGroup {
                ..
            } => String::from(about_the_group),
            TheReasonTheChildIsAsked::Both {
                ..
            } => format!("{beneath} {about_the_group}"),
        };
    }
}

/// What:
///  Why a holder of the command's own unit or control group is one no removal ends from there,
///  said of whatever holds the clone there,
///  with the group named.
/// Why:
///  The two variants that name a group say the same thing about it,
///  so the words are written once here,
///  and the group's name is the set's own answer,
///  escaped for the backticks the clause wraps it in,
///  because a person who has not read `/proc/self/cgroup` does not know the word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `runs in this command's own unit or control group (\`${shown}\`), the group a shell or a service gives every command it starts, and a command that ends a process of its own group ends the job that asked for this removal`;
/// ```
fn why_it_runs_in_group(group: &str) -> String {
    return format!(
        "runs in this command's own unit or control group (`{}`), the group a shell or a service gives every command it starts, and a command that ends a process of its own group ends the job that asked for this removal",
        shown_so_it_cannot_rewrite_the_line(group, TheWrappingAroundTheName::Backticks)
    );
}

/// What:
///  The reason the act went on in a child of this command's own session,
///  read from the weighing that decided it,
///  or nothing when no holder makes the act hand on.
/// Why:
///  The act's own decision is that a holder is one the command may not end where it stands or one the
///  never-end set spares as the requester's own unit or group
///  (`the_act_the_removal_asks_for.rs`),
///  so one reading answers both whether a child is asked for and which reason the line gives,
///  and the two can never describe two different weighings.
///  The group named is the set's own answer rather than a second reading of the holder's line,
///  and the first holder that gives it is enough because every holder of one weighing was spared by one set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reasons = theReasonsTheWeighingGave(weighed);   // one value, or nothing
/// ```
pub(super) fn the_reasons_the_weighing_gave(
    weighed: &[AHolderTheActWeighed]
) -> Option<TheReasonTheChildIsAsked> {
    // What: whether each of the two reasons holds, and the group the second one's holder stands in.
    // Why:  one pass over the weighing answers both,
    //  and a group read only where a holder was spared by it keeps the two facts of one read together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let beneath = false; let group: string | undefined;
    // for (const holder of weighed) {
    //   beneath ||= holder.protected;
    //   if (group === undefined && holder.spared === 'requester-unit') group = holder.sparedByGroup;
    // }
    // ```
    let mut beneath: bool = false;
    let mut group: Option<&str> = None;
    for holder in weighed {
        beneath = beneath || holder.protected;
        if group.is_none() && holder.spared == Some(SparedBy::RequesterUnit) {
            group = Some(holder.spared_by_group.as_str());
        }
    }
    // What: the reason the weighing gives, which is one of three shapes and nothing where it gives none.
    // Why:  a state with no reason is a state the act never asks a child in,
    //  so it answers nothing rather than a sentence with a hole in it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (group === undefined) return beneath ? 'a-process-this-command-may-not-end' : undefined;
    // return beneath ? { kind: 'both', group } : { kind: 'in-this-commands-group', group };
    // ```
    let Some(named) = group else {
        return beneath.then_some(TheReasonTheChildIsAsked::AProcessThisCommandMayNotEnd);
    };
    let the_group: String = String::from(named);
    return Some(if beneath {
        TheReasonTheChildIsAsked::Both {
            group: the_group,
        }
    } else {
        TheReasonTheChildIsAsked::AProcessOfItsOwnGroup {
            group: the_group,
        }
    });
}
