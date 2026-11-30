//! What:
//!  The act's own caller:
//!  the unit a two-force removal spares,
//!  the requester it records,
//!  the holders a fresh scan named and which of them the command may not end,
//!  the request that ends the rest,
//!  and the child of its own session the command detaches when one holder is its own
//!  session leader or an ancestor.
//! Why:
//!  Round 4 built the request that ends a holder through a pin,
//!  round 3 built the read that names the requester,
//!  and round 7 built the child that takes the act out of the command's session;
//!  none of them had a caller outside its own tests
//!  (`doc/planning/cli-git-zfs-two-forces-holders-own-ancestors-service-manager-and-waits-design.md`,
//!  the rounds of 2,
//!  3,
//!  4 and 7).
//!  This file is that caller:
//!  the removal's order asks it once,
//!  with the plan the order wrote and the holders one fresh scan saw,
//!  after the entry unmounted the clone and wrote the plan,
//!  and before this removal's first destroy.
//!  The refusals it makes from reads alone are made again before the unmount
//!  (`the_refusals_before_the_clone_leaves_its_slot.rs`),
//!  because a holder can appear in between and a refusal made here leaves the clone out of its slot.
//!  It ends nothing the table does not end,
//!  it refuses whole rather than ending part of a request,
//!  and a holder the command's own protected set names is ended only by the detached child,
//!  because a command cannot end the session it prints into.
//!  A requester the kernel no longer answers for ends nothing:
//!  the request's authority is the requester's own pin.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const where = makeTheAct({ slot, dataset, commonDir, datasetGuid, planPath, holders, reread });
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
use crate::worktree_clone_forced_removal::the_acts_shapes_and_endings::{
    AHolderTheActWeighed,
    TheActTheArmMakes,
    end_here,
    weigh_the_holders,
};
use crate::worktree_clone_forced_removal::the_refusal_sentences::{
    WhatTheRemovalHasChanged,
    what_the_removal_has_changed,
};
use crate::worktree_clone_forced_removal::the_requesters_unit::read_the_requesters_unit;
use crate::worktree_clone_forced_removal::the_unit_a_two_force_removal_reads::{
    the_manager_started_this_command,
    the_units_a_two_force_removal_keeps,
};
use crate::worktree_clone_mount_protocol::request_nonce::RequestNonce;

/// What:
///  Make the act once:
///  name the requester,
///  read the unit it spares,
///  weigh every holder the scan named,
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
    let weighed: Vec<AHolderTheActWeighed<'_>> = weigh_the_holders(request, &read, &chain)?;
    if !request.detached && weighed.iter().any(|holder| return holder.protected) {
        return crate::worktree_clone_forced_removal::the_childs_act::detach_the_act(
            request, &weighed, &read, &chain, &requester,
        );
    }
    return end_here(request, &weighed, &requester, unit.is_some());
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_act_the_removal_asks_for_tests.rs"]
mod tests;
