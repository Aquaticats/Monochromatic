//! What:
//!  The act's own caller:
//!  the never-end set a two-force removal spares,
//!  the blind reads a scan could not make,
//!  the requester it records,
//!  the holders a fresh scan named and which of them the command may not end,
//!  the request that ends the rest,
//!  and the child of its own session the command detaches when one holder is one the command
//!  may not end where it stands:
//!  its own session leader,
//!  an ancestor,
//!  or one the never-end set hands to that child.
//! Why:
//!  Round 4 built the request that ends a holder through a pin,
//!  round 3 built the read that names the requester,
//!  The removal's order asks it once,
//!  after the entry unmounted the clone and wrote the plan,
//!  and before this removal's first destroy,
//!  so a refusal made here leaves the clone out of its slot and a plan standing,
//!  and every sentence it prints says so.
//!  The refusals a read of the holders can make are made before the unmount
//!  (`the_refusals_before_the_clone_leaves_its_slot.rs`),
//!  and the ones that still arrive here are the reads the plan makes possible
//!  and the act's own re-read of a holder that appeared in between.
//!  It ends nothing the table does not end,
//!  it refuses whole rather than ending part of a request,
//!  and a holder the command runs beneath or one the never-end set spares as its own unit or group
//!  is ended only by the detached child,
//!  because a command cannot end either without ending itself.
//!  The decision and the reason the line gives are one read
//!  (`the_reasons_the_weighing_gave`),
//!  so a line can never name a reason the weighing did not find.
//!  A requester the kernel no longer answers for ends nothing:
//!  the request's authority is the requester's own pin.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const where = makeTheAct({ slot, dataset, commonDir, datasetGuid, holders, blind, reread, rest, recordsRoot, namespaces });
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHolderItCannotEnd,
    WhereTheActWasMade,
};
use crate::worktree_clone_forced_removal::caller_chain_walk::{
    CallerChain,
    walk_the_caller_chain,
};
use crate::worktree_clone_forced_removal::caller_property::{
    CallerIdentity,
    the_requester_of_this_process,
};
use crate::worktree_clone_forced_removal::process_session_record::ReadOutcome;
use crate::worktree_clone_forced_removal::process_session_record::read_process_record;
use crate::worktree_clone_forced_removal::the_acts_shapes_and_endings::end_here;
use crate::worktree_clone_forced_removal::the_childs_act::detach_the_act;
use crate::worktree_clone_forced_removal::the_childs_act::the_reasons_the_weighing_gave;
use crate::worktree_clone_forced_removal::the_never_end_set::TheNeverEndSet;
use crate::worktree_clone_forced_removal::the_refusal_sentences::{
    WhatTheRemovalHasChanged,
    what_the_removal_has_changed,
};
use crate::worktree_clone_forced_removal::the_requesters_unit::read_the_command_own_cgroup_path;
use crate::worktree_clone_forced_removal::the_requesters_unit::read_the_requesters_unit;
use crate::worktree_clone_forced_removal::the_unit_a_two_force_removal_reads::{
    the_manager_started_this_command,
    the_units_a_two_force_removal_keeps,
};
use crate::worktree_clone_forced_removal::the_weighing_the_act_makes::the_weighing_the_act_makes;
use crate::worktree_clone_forced_removal::the_weighing_the_act_makes::{
    AHolderTheActWeighed,
    TheActTheArmMakes,
};
use crate::worktree_clone_mount_protocol::request_nonce::RequestNonce;

/// What:
///  Make the act once:
///  refuse a blind read,
///  name the requester,
///  read the set it spares,
///  weigh every task of every holder namespace,
///  and end the ones the table ends,
///  here or in a child of the command's own session.
/// Why:
///  This is the act a person's two-force removal makes:
///  it reads the unit the command's own line names and refuses a manager's child whose line names none,
///  weighs every holder a fresh scan named,
///  and ends the ones the table ends by ending their blockers,
///  here or in a child of the command's own session.
///  It runs after the entry's unmount and plan,
///  so a refusal here has already changed the slot,
///  and every sentence it prints says so,
///  and a holder that holds the clone through its working directory in the command's own namespace is
///  named by no read of this file:
///  an unmount such a holder refuses stops the removal before this act is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const where = makeTheAct({ ... }, readProcessRecord);   // throws AHolderItCannotEnd
/// ```
pub(crate) fn make_the_act(
    request: &TheActTheArmMakes<'_>
) -> Result<WhereTheActWasMade, AHolderItCannotEnd> {
    let read = |pid: i32| return read_process_record(request.records_root, pid);
    return make_the_act_of_one_requester(request, read);
}

/// What:
///  Make the act for the process that is asking now,
///  whose own record is the request's authority.
/// Why:
///  The command records itself before it forks,
///  and the child records itself in its own session,
///  so one value is both the reader of the chain and the requester of record,
///  and a record that cannot be read stops the act before any signal.
///  The child is asked for in two states:
///  a holder the command's own session leader or an ancestor names,
///  which the command cannot end in place,
///  and a holder the never-end set spares by its unit or its own control group,
///  which the child can end where the command cannot.
///  A holder of the set's other half is refused here and in the child,
///  because no force count ends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const where = makeTheActOfOneRequester(request, readProcessRecord);   // throws AHolderItCannotEnd
/// ```
fn make_the_act_of_one_requester<Read>(
    request: &TheActTheArmMakes<'_>,
    read: Read,
) -> Result<WhereTheActWasMade, AHolderItCannotEnd>
where
    Read: Fn(i32) -> ReadOutcome,
{
    // What: one namespace the scan meant to read and could not, in the scan's own words.
    // Why:  a namespace whose mounts are unknown is a state force has nothing to pass: the act does not know what
    //  stands, so it refuses before any signal rather than ending what it happened to see.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (request.blind.length > 0) throw { said: `... ${request.blind[0]} ...` };
    // ```
    if let Some(blind) = request.blind.first() {
        return Err(AHolderItCannotEnd {
            said: format!(
                "two forces were given, and the scan that names the holders of {} could not read every namespace it meant to ({blind}), so the act does not know what stands: nothing was ended and nothing else was changed",
                request.slot
            ),
        });
    }
    // What: the request this act answers, which is the plan's own unmount nonce and not one the act makes.
    // Why:  the next command matches the act's answer against the plan's nonce,
    //  so a fresh one here answered no plan and the line a person is owed never printed
    //  (the alpha.58 read's finding 5).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nonce = RequestNonce.parse(request.trace.nonce);
    // ```
    let nonce: RequestNonce = RequestNonce::parse(request.trace.nonce).map_err(|refusal| {
        return AHolderItCannotEnd {
            said: format!(
                "the plan's own request could not be named for the act, so nothing was ended: {}\n{}",
                refusal.message(),
                what_the_removal_has_changed(
                    request.slot,
                    WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands
                )
            ),
        };
    })?;
    // SAFETY: `getpid` takes no argument and reads one number.
    let mine: i32 = unsafe { libc::getpid() };
    let requester: CallerIdentity = the_requester_of_this_process(nonce, request.records_root, mine)
        .map_err(|refusal| {
            return AHolderItCannotEnd {
                said: format!(
                    "the process that asked for this forced removal could not be recorded, so nothing was ended: {refusal}\n{}",
                    what_the_removal_has_changed(
                        request.slot,
                        WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands
                    )
                ),
            };
        })?;
    let unit = the_units_a_two_force_removal_keeps(
        request.slot,
        read_the_requesters_unit(),
        the_manager_started_this_command(request.records_root, mine),
        WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands,
    )?;
    let chain: CallerChain = walk_the_caller_chain(&read, &requester).map_err(|refusal| {
        return AHolderItCannotEnd {
            said: format!(
                "the holders a forced removal may never end could not be proved, so nothing was ended: {refusal:?}\n{}",
                what_the_removal_has_changed(
                    request.slot,
                    WhatTheRemovalHasChanged::TheCloneLeftItsSlotAndAPlanStands
                )
            ),
        };
    })?;
    // What: the command's own record, which is the set's first half.
    // Why:  the caller is compared by number and start time, and the walk's own record of it is the one the property
    //  proved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const caller = read(mine);
    // ```
    let caller = match read(mine) {
        ReadOutcome::Found(record) if !record.has_exited() => record,
        _other => {
            return Err(AHolderItCannotEnd {
                said: format!(
                    "the record of the process that asked for the removal of {} could not be read, so the processes a removal never ends could not be proved: nothing was ended",
                    request.slot
                ),
            });
        }
    };
    let set: TheNeverEndSet = TheNeverEndSet::of(caller, unit, read_the_command_own_cgroup_path());
    let weighed: Vec<AHolderTheActWeighed> =
        the_weighing_the_act_makes(request, &read, &chain, &set, request.namespaces)?;
    // What: the two states one holder asks the detach for, and the only route either of them is ended by.
    // Why:  a command cannot end the session it prints into, and it cannot end a task of the group it runs in
    //  without ending the job that asked; the child the fifth answer describes is beneath neither, and the sixth
    //  decision hands the child the tasks of the unit that asked while it keeps the manager, the first process and
    //  every group above the unit refused. Without this the child's own half of that rule would answer no command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const asked = theReasonsTheWeighingGave(weighed);
    // if (!request.detached && asked) return detachTheAct(request, weighed, asked, read, chain, requester);
    // ```
    if !request.detached
        && let Some(reasons) = the_reasons_the_weighing_gave(&weighed)
    {
        return detach_the_act(request, &weighed, &reasons, &read, &chain, &requester);
    }
    return end_here(request, &weighed, &requester, request.detached);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_act_the_removal_asks_for_tests.rs"]
mod tests;
