//! What:
//!  The half of the act's weighing that runs where the plan is:
//!  which half of the never-end set spares each task a read proved may end,
//!  and which of them the command may not end in place.
//! Why:
//!  The set's halves are the kernel's own answers about this command:
//!  its own record,
//!  and the unit and the control group its own line prints.
//!  The read before the unmount reads the last two,
//!  and it makes the same refusals from all three
//!  (`the_refusals_before_the_clone_leaves_its_slot.rs`).
//!  This half runs where the plan is,
//!  because the act it decides for ends the holders the plan's request names,
//!  and the plan's nonce is that act's authority to signal a process.
//!  Everything else the act decides is a read of the holders alone and lives in `the_tasks_the_act_weighs.rs`,
//!  which the removal also asks before it unmounts anything,
//!  where a refusal leaves the clone at its slot with no plan written.
//!  A namespace whose copy no task of it is shown to hold refuses here and only here:
//!  before the unmount the removal can still take the clone out of its slot as a whole,
//!  and a refusal there would refuse a removal that is going to work.
//!  Every sentence this half returns from that read says the state this half leaves:
//!  a clone already out of its slot with its destruction plan standing,
//!  because this half runs only after the entry unmounted the clone and wrote that plan
//!  (the second-pass read of `0.6.1-alpha.59`,
//!  finding M2).
//!  Nothing here signals,
//!  stops or ends anything:
//!  the answer is a list of the tasks the act may end,
//!  with the half of the set that spared each,
//!  and the tasks a refused read of its own files kept the act from weighing,
//!  which the report names (issue 6821).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const weighed = theWeighingTheActMakes(request, readRecord, chain, set, namespaces);
//! // one entry per task something shows to hold the clone, with the set's answer
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
    AHeldMount,
    AHolderItCannotEnd,
    AHolderTheScanNamed,
    TheClaimTheChildTakesOver,
    TheForcedActsTrace,
    ThePlanToReread,
    TheRestOfTheRemoval,
};

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_chain_walk::{
    AProcessRecordRead,
    CallerChain,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_preflight::AHolderProvedEndable;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_acts_the_child_makes::{
    RereadsThePlan,
    ThePlanToReread as TheChildsPlan,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::process_session_record::ProcessRecord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_never_end_set::SparedBy;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_never_end_set::{
    TheNeverEndSet,
    the_holder_the_set_spares,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_refusal_sentences::{
    WhatTheRemovalHasChanged,
    what_the_removal_has_changed,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    HowItHolds,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_the_act_weighs::{
    ATaskTheActCouldNotWeigh,
    AnEmptyNamespace,
    TheHoldersAReadWeighs,
    TheTasksTheActWeighed,
    the_tasks_the_act_weighs,
};
use std::path::Path;

/// What:
///  One holder the act weighed,
///  with every read that decides what happens to it.
/// Why:
///  The pair the request names a task by,
///  the read that showed it holds the clone,
///  the half of the never-end set that spared it,
///  and whether it is one of the processes the command may not end in place are all facts of one read of one task,
///  so the two decisions cannot describe two processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AHolderTheActWeighed = { at; namespace; mounts; proved; command; session; how; protected; spared; sparedByGroup };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct AHolderTheActWeighed {
    /// The scan's own line about the namespace.
    pub(super) at: String,
    /// The mount namespace's kernel identity.
    pub(super) namespace: String,
    /// The mounts of the clone the namespace holds,
    /// which the act's line names.
    pub(super) mounts: Vec<AHeldMount>,
    /// The pair and kind the request names the task by.
    pub(super) proved: AHolderProvedEndable,
    /// The kernel's name for the process,
    /// which the line a person reads names beside its number.
    pub(super) command: String,
    /// The session the process belongs to,
    /// which the `blocker-ended` line carries.
    pub(super) session: i32,
    /// The read that showed this process holds the clone.
    pub(super) how: HowItHolds,
    /// Whether the command's own session or an ancestor of it names this process,
    /// which is the state the detach exists for.
    pub(super) protected: bool,
    /// The half of the never-end set that spared it,
    /// which is a refusal in the command's read and a route in the child's.
    pub(super) spared: Option<SparedBy>,
    /// The unit or control group a refusal names for the half that spared it,
    /// which is the set's own answer and not a caller's guess.
    pub(super) spared_by_group: String,
}

/// What:
///  What the act's own weighing answered:
///  the tasks the act weighed,
///  with the half of the never-end set that spares each,
///  and the tasks a refused read kept it from weighing.
/// Why:
///  A caller that took the first alone would end what it saw and say nothing of what it could not read,
///  which is the state issue 6821 names;
///  the two travel together out of one read so no caller can drop the second by accident.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheWeighingTheActMade = { weighed; couldNotWeigh };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct TheWeighingTheActMade {
    /// One entry per task the act may end,
    /// with the half that spares it.
    pub(super) weighed: Vec<AHolderTheActWeighed>,
    /// One entry per task a refused read kept the act from weighing.
    pub(super) could_not_weigh: Vec<ATaskTheActCouldNotWeigh>,
}

/// What:
///  Everything the arm needs to make the act once for one removal.
/// Why:
///  The order hands the plan and the clone,
///  the scan hands the holders,
///  and the arm's own read decides whether it acts here or in a child,
///  so one value carries the whole question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheActTheArmMakes = { slot; dataset; commonDir; datasetGuid; holders; reread; rest; recordsRoot; detached; namespaces; claim; trace };
/// ```
pub(crate) struct TheActTheArmMakes<'a> {
    /// The slot the removal is about.
    pub(crate) slot: &'a str,
    /// The clone's dataset name.
    pub(crate) dataset: &'a str,
    /// The checkout whose plans folder holds the plan the child rereads.
    pub(crate) common_dir: &'a Path,
    /// The clone's GUID.
    pub(crate) dataset_guid: u64,
    /// One entry per holder namespace the scan found.
    pub(crate) holders: &'a [AHolderTheScanNamed],
    /// The removal's own reader of the plan the child rereads.
    pub(crate) reread: &'a dyn Fn(&ThePlanToReread<'_>) -> Result<(), String>,
    /// The rest of this removal,
    /// which the detached child makes.
    pub(crate) rest: &'a dyn TheRestOfTheRemoval,
    /// The tree the kernel's process records are read under.
    pub(crate) records_root: &'a Path,
    /// Whether this call is the detached child's own,
    /// which sits in neither the command's session nor its ancestry.
    pub(crate) detached: bool,
    /// The reads of a holder namespace's tasks,
    /// which a release answers from `/proc` and a control states.
    pub(crate) namespaces: &'a dyn AHolderNamespacesTasks,
    /// The claim the command holds on the slot,
    /// which the detached child takes over before it acts.
    pub(crate) claim: TheClaimTheChildTakesOver,
    /// The two files the child files its answer and its own lines in,
    /// and the request its answer names.
    pub(crate) trace: TheForcedActsTrace<'a>,
}

/// What:
///  Every task of every holder namespace the act may end,
///  with the half of the never-end set that spares it,
///  the tasks a refused read kept it from weighing,
///  or the sentence that stops the act.
/// Why:
///  The act compares each holder against the unit the command spares and the caller it never ends,
///  which the kernel answers before the plan as well as after it,
///  so the read half runs twice,
///  and this half runs once,
///  where the plan is,
///  because the act it decides for ends the holders that plan's request names.
///  A namespace whose copy no task of it is shown to hold refuses here,
///  because the clone has left its slot by the time this runs.
///  The tasks a refused read kept from being weighed travel through unchanged:
///  this half decides the set's answer for a task it weighed,
///  and a task it did not weigh has no set to ask
///  (issue 6821).
///
/// # Errors
/// Everything `the_tasks_the_act_weighs` refuses,
/// including a namespace no task of which is shown to hold the clone,
/// each with the state this half leaves added to its sentence
/// (`the_refusal_after_the_plan`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const weighed = theWeighingTheActMakes(request, readRecord, chain, set, namespaces);
/// ```
pub(crate) fn the_weighing_the_act_makes<Read>(
    request: &TheActTheArmMakes<'_>,
    read: &Read,
    chain: &CallerChain,
    set: &TheNeverEndSet,
    namespaces: &dyn AHolderNamespacesTasks,
) -> Result<TheWeighingTheActMade, AHolderItCannotEnd>
where
    Read: AProcessRecordRead,
{
    let proved: TheTasksTheActWeighed = match the_tasks_the_act_weighs(
        &TheHoldersAReadWeighs {
            records_root: request.records_root,
            holders: request.holders,
        },
        read,
        namespaces,
        AnEmptyNamespace::RefusesTheRemoval,
    ) {
        Ok(proved) => proved,
        Err(refusal) => return Err(the_refusal_after_the_plan(request.slot, refusal)),
    };
    let mut weighed: Vec<AHolderTheActWeighed> = Vec::with_capacity(proved.weighed.len());
    for task in proved.weighed {
        weighed.push(AHolderTheActWeighed {
            at: task.holder.at,
            namespace: task.holder.namespace,
            mounts: task.holder.mounts,
            proved: task.holder.proved,
            command: task.holder.command,
            session: task.holder.session,
            how: task.holder.how,
            protected: the_command_may_not_end(chain, &task.record),
            spared: match the_holder_the_set_spares(set, &task.record, task.where_it_runs.as_str())
            {
                Some((_pid, half)) => Some(half),
                None => None,
            },
            spared_by_group: String::from(set.the_group_a_sentence_names()),
        });
    }
    return Ok(TheWeighingTheActMade {
        weighed,
        could_not_weigh: proved.could_not_weigh,
    });
}

/// What:
///  One refusal this half returns from the read of the holders,
///  with the state the removal is in when this half asks that read.
/// Why:
///  The read of the holders answers twice in one removal and says nothing about the slot,
///  because the two answers leave different states:
///  before the unmount the worktree stands at its slot with no plan written,
///  and here the entry has already unmounted the clone and written its destruction plan.
///  So this caller adds the one clause that is true of its own moment,
///  and a person reads what refused,
///  that nothing was ended,
///  that the clone has left its slot with the plan standing,
///  and the command that puts the clone back
///  (the second-pass read of `0.6.1-alpha.59`,
///  finding M2).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = { said: `${read.said}\n${whatTheRemovalHasChanged(slot, TheCloneLeftItsSlotAndAPlanStands)}` };
/// ```
fn the_refusal_after_the_plan(
    slot: &str,
    refusal: AHolderItCannotEnd,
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
///  Whether the command's own protected set names one holder,
///  so no process beneath the command may end it.
/// Why:
///  The set is the fifth answer's:
///  the command itself,
///  the command's session leader,
///  and every ancestor of the command,
///  and a holder it names is ended only by the child the command detaches,
///  because a command cannot end the session it prints into.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const spared = record.pid === chain.caller.pid || record.pid === chain.caller.session || chain.ancestors.some(a => a.pid === record.pid);
/// ```
pub(super) fn the_command_may_not_end(
    chain: &CallerChain,
    record: &ProcessRecord,
) -> bool {
    if record.pid == chain.caller.pid && record.started == chain.caller.started {
        return true;
    }
    if record.pid == chain.caller.session {
        return true;
    }
    for ancestor in chain.ancestors.iter() {
        if ancestor.pid == record.pid && ancestor.started == record.started {
            return true;
        }
    }
    return false;
}

/// What:
///  The plan reread the child makes for one act request.
/// Why:
///  The request carries the reader the child uses,
///  and this value hands it to the detach without a closure.
pub(super) struct TheRereadForTheChild<'a, 'b> {
    /// The act's request.
    pub(super) request: &'a TheActTheArmMakes<'b>,
}

impl RereadsThePlan<()> for TheRereadForTheChild<'_, '_> {
    fn reread(
        self,
        place: &TheChildsPlan<'_>,
    ) -> Result<(), String> {
        return (self.request.reread)(&ThePlanToReread {
            common_dir: place.common_dir,
            dataset_guid: place.dataset.value(),
        });
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_weighing_the_act_makes_tests.rs"]
mod tests;
