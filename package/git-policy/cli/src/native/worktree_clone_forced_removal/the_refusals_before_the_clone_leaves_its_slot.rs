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
//!  The endings stay after the plan,
//!  in the act's own caller (`the_act_the_removal_asks_for.rs`),
//!  which reads the holders again because a holder can appear between this read and that act.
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
//! theRefusalsBeforeTheCloneLeavesItsSlot({ slot, holders, recordsRoot });   // throws AHolderItCannotEnd
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHolderItCannotEnd,
    AHolderTheScanNamed,
};
use crate::worktree_clone_forced_removal::process_session_record::{
    ReadOutcome,
    read_process_record,
};
use crate::worktree_clone_forced_removal::the_live_process_table::TheLiveProcessTable;
use crate::worktree_clone_forced_removal::the_refusal_sentences::{
    WhatTheRemovalHasChanged,
    what_the_removal_has_changed,
};
use crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::AHolderNamespacesTasks;
use crate::worktree_clone_forced_removal::the_tasks_the_act_weighs::{
    AnEmptyNamespace,
    TheHoldersAReadWeighs,
    the_tasks_the_act_weighs,
};
use crate::worktree_clone_forced_removal::the_unit_a_two_force_removal_reads::{
    TheCommandOwnLine,
    the_command_own_line,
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
}

/// What:
///  Make every refusal the account's own reads can make before the clone leaves its slot.
/// Why:
///  A refusal here leaves the worktree where a person left it:
///  mounted at its slot,
///  with no destruction plan written and no process ended.
///  The unit a command spares is read before the holders,
///  because a command with no unit to take its spared tasks from can end nothing safely whatever it
///  meets;
///  the control group the same line prints is read beside it,
///  because a removal that cannot read it cannot tell what stands above the command.
///  Both come from one `TheCommandOwnLine`,
///  so the arm asks the kernel's own file once.
///
/// # Throws
/// The arm's own sentence,
/// which names what it refused and the state the removal is still in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theRefusalsBeforeTheCloneLeavesItsSlot({ slot, holders, recordsRoot });
/// ```
pub(crate) fn the_refusals_before_the_clone_leaves_its_slot(
    request: &TheReadBeforeTheUnmount<'_>
) -> Result<(), AHolderItCannotEnd> {
    // What: one reader of the machine's process records, which every weighing below asks by number.
    // Why:  the same reader serves the unit's guard and the holders' records, so a control plants one and the release reads `/proc`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = (pid: number) => readProcessRecord(recordsRoot, pid);
    // ```
    let read = |pid: i32| return read_process_record(request.records_root, pid);
    return the_refusals_of_one_read(
        request,
        &read,
        &TheLiveProcessTable {
            records_root: request.records_root,
        },
        the_command_own_line(),
    );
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
fn the_refusals_of_one_read<Read>(
    request: &TheReadBeforeTheUnmount<'_>,
    read: &Read,
    namespaces: &dyn AHolderNamespacesTasks,
    line: TheCommandOwnLine,
) -> Result<(), AHolderItCannotEnd>
where
    Read: Fn(i32) -> ReadOutcome,
{
    // SAFETY: `getpid` takes no argument and reads one number.
    let mine: i32 = unsafe { libc::getpid() };
    // What: the unit this command spares, and the sentence that stops a manager's child whose own line names none.
    // Why:  a removal that cannot name the tasks it must never end would end any holder it met, including its own caller's job.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // theUnitsATwoForceRemovalKeeps(slot, readTheRequestersUnit(), theManagerStartedThisCommand(recordsRoot, getpid()));
    // ```
    let unit: Result<
        Option<crate::worktree_clone_forced_removal::the_requesters_unit::TheRequestersUnit>,
        AHolderItCannotEnd,
    > = the_units_a_two_force_removal_keeps(
        request.slot,
        line.unit,
        the_manager_started_this_command(request.records_root, mine),
        WhatTheRemovalHasChanged::NothingYet,
    );
    let unit = match unit {
        Err(refusal) => return Err(the_refusal_before_the_unmount(request.slot, refusal)),
        Ok(unit) => unit,
    };
    // What: the control group the command's own line prints, which the set's other two halves are measured from.
    // Why:  a removal that cannot read it cannot tell which control groups stand above the command, and the account's
    //  manager and every group above it are processes no force count ends; so the same refusal the act makes after the
    //  plan is made here, before the clone leaves its slot, with the state this arm leaves (issue 6816).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // theCommandsOwnGroupATwoForceRemovalKeeps(request.slot, line.ownGroup, unit === undefined, WhatTheRemovalHasChanged.NothingYet);
    // ```
    the_commands_own_group_a_two_force_removal_keeps(
        request.slot,
        line.own_group,
        unit.is_none(),
        WhatTheRemovalHasChanged::NothingYet,
    )?;
    // What: every task of every holder namespace the scan named, read whole, with nothing ended.
    // Why:  a record this account may not read, a locked holder that is its own manager's unit, and a kind the table
    //  does not end are refusals a removal can make before it changes anything, and the act makes the same read again
    //  because a holder can appear in between.
    //  The tasks this read could not weigh are dropped here on purpose: no report stands before the plan,
    //  and the act's own read makes the same list again after it and names each of them there (issue 6821).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // theTasksTheActWeighs({ recordsRoot, holders }, read, namespaces, 'is-no-refusal-yet');
    // ```
    let proved: Result<
        crate::worktree_clone_forced_removal::the_tasks_the_act_weighs::TheTasksTheActWeighed,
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
        return Err(the_refusal_before_the_unmount(request.slot, refusal));
    }
    // What: no refusal was found, so the removal may ask for the unmount.
    // Why:  the endings are the act's and come after the plan, and this read decides only whether the removal can finish at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;   // nothing refused
    // ```
    return Ok(());
}

/// What:
///  One refusal a read made before the clone leaves its slot,
///  with the state that read leaves behind.
/// Why:
///  Every such sentence must be true of what the person then finds:
///  the worktree mounted at its slot,
///  the snapshots,
///  bookmarks and registration as they were,
///  and no destruction plan written.
///  The clause is added here rather than in each sentence,
///  because a sentence that forgot it would claim a state the removal is not in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = `${refusal.said}\n${whatTheRemovalHasChanged(slot, 'nothing-yet')}`;
/// ```
pub(crate) fn the_refusal_before_the_unmount(
    slot: &str,
    refusal: AHolderItCannotEnd,
) -> AHolderItCannotEnd {
    return AHolderItCannotEnd {
        said: format!(
            "{}\n{}",
            refusal.said,
            what_the_removal_has_changed(slot, WhatTheRemovalHasChanged::NothingYet)
        ),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_refusals_before_the_clone_leaves_its_slot_tests.rs"]
mod tests;
