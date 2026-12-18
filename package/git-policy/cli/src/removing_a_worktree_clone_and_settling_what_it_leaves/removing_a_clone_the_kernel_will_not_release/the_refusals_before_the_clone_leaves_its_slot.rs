//! What:
//!  The refusals a two-force removal makes from the account's own reads
//!  before the clone leaves its slot:
//!  a command the service manager started whose control-group line names no unit,
//!  a command whose own control-group line could not be read,
//!  a holder's record the kernel will not answer,
//!  and a holder of a kind the table does not end by ending its blockers.
//! Why:
//!  The project's answer of 2026-11-30 puts these refusals first:
//!  "Before the removal asks for the unmount it makes the refusals it can make from reads,
//!  and stops with the worktree still mounted,
//!  no plan and no process ended"
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "The order of a two-force removal (issue 6793)").
//!  The endings of this account's own path holders are made by the arm after these refusals and before the plan
//!  (`the_holders_a_force_ends.rs`,
//!  over `the_path_holders_the_command_ends.rs`),
//!  and the act's own caller (`the_act_the_removal_asks_for.rs`) reads the holders again after the plan
//!  because a holder can appear between this read and that act.
//!  Nothing here signals,
//!  ends,
//!  unmounts or writes:
//!  the unit read takes a name and a list of process numbers,
//!  the own-group read takes a control-group path,
//!  and the weighing takes each holder's own record.
//!  The own-group read is the set's other two halves:
//!  a removal that cannot read it cannot tell which control groups stand above the command,
//!  and the account's manager is one no force count ends,
//!  so that refusal is made here as well as in the act after the plan
//!  (issue 6816).
//!  The refusals are asked here and only here for a scan that saw no holder:
//!  the act is reached only when a scan named one,
//!  so a removal with no holder asks neither the unit's guard nor the weighing,
//!  and this read keeps the same reach rather than refusing where nothing refused before.
//!  A read the holder scan could not finish is no refusal here:
//!  by the owner's answer of 2026-12-01,
//!  no unfinished read of the scan stops a two-force removal,
//!  which ends the holders it saw and goes on,
//!  and the report prints how many reads were unfinished
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "One answer of 2026-12-01:
//!  no unfinished read of the holder scan stops a two-force removal").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const own = theRefusalsOfOneRead({ slot, holders, recordsRoot }, read, namespaces, line);   // throws AHolderItCannotEnd
//! own.unit; own.ownGroup;   // the two halves of the never-end set these refusals were made over
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
    AHolderItCannotEnd,
    AHolderTheScanNamed,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_chain_walk::AProcessRecordRead;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_refusal_sentences::{
    WhatTheRemovalHasChanged,
    what_the_removal_has_changed,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_requesters_unit::TheRequestersUnit;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::AHolderNamespacesTasks;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_the_act_weighs::{
    AnEmptyNamespace,
    TheHoldersAReadWeighs,
    the_tasks_the_act_weighs,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_unit_a_two_force_removal_reads::{
    TheCommandOwnLine,
    the_commands_own_group_a_two_force_removal_keeps,
    the_manager_started_this_command,
    the_units_a_two_force_removal_keeps,
};
use std::path::Path;

/// What:
///  Everything the read before the unmount asks about:
///  the slot its sentences name,
///  the holders a fresh scan named,
///  and the tree the kernel's process records are read under.
/// Why:
///  The slot is what a refusal shows a person,
///  the holders are what the weighing reads,
///  and the records root is the one read a release names as `/proc` and a control states,
///  so one value carries the whole question and no caller can pair a sentence with another clone's holders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheReadBeforeTheUnmount = { slot; holders; recordsRoot };
/// ```
pub(crate) struct TheReadBeforeTheUnmount<'a> {
    /// The slot the removal is about,
    /// which every refusal's sentence names.
    pub(crate) slot: &'a str,
    /// One entry per holder namespace the scan found.
    pub(crate) holders: &'a [AHolderTheScanNamed],
    /// The tree the kernel's process records are read under.
    pub(crate) records_root: &'a Path,
    /// What the removal had already changed when it asked this position,
    /// which every refusal it makes names.
    pub(crate) changed: WhatTheRemovalHasChanged,
}

/// What:
///  The same refusals over the reader,
///  the namespace read,
///  and the two answers of the command's own control-group file a caller hands.
/// Why:
///  A control plants a reader that answers a blind record,
///  which no real process of this account produces,
///  states the namespace whose tasks it lists,
///  and states what this process's own control-group line answered,
///  while the release passes the kernel's own three reads.
///  The own group is stated for the same reason the unit is:
///  the kernel answers this account's own file one way,
///  so a control that must see it refuse has to hand the answer in.
///
/// # Throws
/// The arm's own sentence about the refusal it made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theRefusalsOfOneRead({ slot, holders, recordsRoot }, readProcessRecord, namespaces, line);
/// ```
pub(crate) fn the_refusals_of_one_read<Read>(
    request: &TheReadBeforeTheUnmount<'_>,
    read: &Read,
    namespaces: &dyn AHolderNamespacesTasks,
    line: &TheCommandOwnLine,
) -> Result<TheCommandOwnRead, AHolderItCannotEnd>
where
    Read: AProcessRecordRead,
{
    // SAFETY: `getpid` takes no argument and reads one number.
    let mine: i32 = unsafe { libc::getpid() };
    // What: the unit this command spares, and the sentence that stops a manager's child whose own line names none.
    // Why:  a removal that cannot name the tasks it must never end would end any holder it met, including its own caller's job.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const keptUnit = theUnitsATwoForceRemovalKeeps(slot, line.unit, theManagerStartedThisCommand(recordsRoot, getpid()), WhatTheRemovalHasChanged.NothingYet);
    // ```
    let kept_unit: Option<TheRequestersUnit> = match the_units_a_two_force_removal_keeps(
        request.slot,
        line.unit.clone(),
        the_manager_started_this_command(request.records_root, mine),
        request.changed,
    ) {
        Ok(unit) => unit,
        Err(refusal) => {
            return Err(the_refusal_before_the_unmount(
                request.slot,
                refusal,
                request.changed,
            ));
        }
    };
    // What: the control group the command's own line prints, which the set's other two halves are measured from.
    // Why:  a removal that cannot read it cannot tell which control groups stand above the command, and the account's
    //  manager and every group above it are processes no force count ends; so the same refusal the act makes after the
    //  plan is made here, before the clone leaves its slot, with the state this arm leaves (issue 6816).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // theCommandsOwnGroupATwoForceRemovalKeeps(request.slot, line.ownGroup, keptUnit === undefined, WhatTheRemovalHasChanged.NothingYet);
    // ```
    let own_group: Option<String> = the_commands_own_group_a_two_force_removal_keeps(
        request.slot,
        line.own_group.clone(),
        kept_unit.is_none(),
        request.changed,
    )?;
    // What: every task of every holder namespace the scan named, read whole, with nothing ended.
    // Why:  a record this account may not read and a kind the table does not end are refusals a removal can make
    //  before it changes anything, and the act makes the same read again because a holder can appear in between; a
    //  locked holder that is this account's own unit is no refusal and is stopped by the act's own stop.
    //  The tasks this read could not weigh are dropped here on purpose: no report stands before the plan,
    //  and the act's own read makes the same list again after it and names each of them there (issue 6821).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // theTasksTheActWeighs({ recordsRoot, holders }, read, namespaces, 'is-no-refusal-yet');
    // ```
    let proved: Result<
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_the_act_weighs::TheTasksTheActWeighed,
        AHolderItCannotEnd,
    > = the_tasks_the_act_weighs(
        &TheHoldersAReadWeighs {
            records_root: request.records_root,
            holders: request.holders,
        },
        read,
        namespaces,
        AnEmptyNamespace::IsNoRefusalYet,
    );
    if let Err(refusal) = proved {
        return Err(the_refusal_before_the_unmount(
            request.slot,
            refusal,
            request.changed,
        ));
    }
    // What: no refusal was found, with the two halves of the never-end set this read made, so a caller can weigh
    //       holders against the same two answers without reading the kernel's file again.
    // Why:  the arm weighs the holders of the command's own namespace after these refusals,
    //  and a second read of the command's own control-group file could disagree with the one the refusals were made
    //  over; the set the act after the plan builds is this same pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { unit: keptUnit, ownGroup };   // nothing refused
    // ```
    return Ok(TheCommandOwnRead {
        unit: kept_unit,
        own_group,
    });
}

/// What:
///  The two halves of the never-end set one read of the command's own control-group file made,
///  as the refusals above left them:
///  the unit that file names,
///  and the control group it prints.
/// Why:
///  A refusal is answered with the state it leaves and nothing more,
///  so a caller that must weigh holders after these refusals needs the two answers kept,
///  or it would read the kernel's own file twice and could weigh a holder against a set the refusals never saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheCommandOwnRead = { unit?: TheRequestersUnit; ownGroup?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct TheCommandOwnRead {
    /// The unit the command's own line names,
    /// or nothing when it named none and no manager started this command.
    pub(crate) unit: Option<TheRequestersUnit>,
    /// The control group that line printed,
    /// or nothing when a unit was named and the group's own read failed.
    pub(crate) own_group: Option<String>,
}

/// What:
///  One refusal a read made before the clone leaves its slot,
///  with the state that read leaves behind.
/// Why:
///  Every such sentence must be true of what the person then finds:
///  the worktree mounted at its slot,
///  the snapshots,
///  bookmarks and registration as they were,
///  and no destruction plan written by this removal.
///  The clause is added here rather than in each sentence,
///  because a sentence that forgot it would claim a state the removal is not in,
///  and the caller states the one fact this read cannot see:
///  whether a destruction plan an earlier run left stands at the clone's plan file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = `${refusal.said}\n${whatTheRemovalHasChanged(slot, changed)}`;
/// ```
pub(crate) fn the_refusal_before_the_unmount(
    slot: &str,
    refusal: AHolderItCannotEnd,
    changed: WhatTheRemovalHasChanged,
) -> AHolderItCannotEnd {
    return AHolderItCannotEnd {
        said: format!(
            "{}\n{}",
            refusal.said,
            what_the_removal_has_changed(slot, changed)
        ),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_refusals_before_the_clone_leaves_its_slot_tests.rs"]
mod tests;
