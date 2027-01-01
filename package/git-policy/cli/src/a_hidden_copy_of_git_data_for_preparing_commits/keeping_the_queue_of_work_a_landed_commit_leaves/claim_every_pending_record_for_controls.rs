//! What:
//!  Claiming every pending item of the given kinds for a control.
//! Why:
//!  The same listing and waiting rules as the drain's batch,
//!  without its bound,
//!  so controls can look at a whole queue in one call.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { claimed, waitingForPrograms } = claimAllOf(workDir, kinds);
//! ```

use super::a_filling_waits_for_a_relink_of_its_worktree::filling_waits_for_relink;
use super::landed_sweep_one_per_repository::{
    LandedSweepWaiting,
    waiting_landed_sweep,
};
use super::push_record_waiting_for_its_programs::Reading;
use super::work_item_record::Claimed;
use super::claim_owners_one_look_reads_once::ClaimOwnersOfOneLook;
use super::claiming_a_batch_of_pending_records::unfinished_add_waits_for_slot_claim;
use super::work_item_claim_taking::{
    ClaimsOfALook,
    take_entry,
    waiting_push_record,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    PENDING,
    entries_oldest_first,
};
use super::work_item_claim_taking::stamp_modification_time;
use std::path::Path;

/// What:
///  Claims every pending item of the given kinds,
/// from one listing of `pending`,
/// oldest first,
/// and leaves every push record that waits for the programs of a command that still lives where it is.
/// Why:
///   A drain that claims its work with `claim_next_of` lists and sorts `pending` for each claim,
/// so a queue of N items costs N listings and N sorts (`RG2`).
/// The round takes the listing once and tries every entry of it,
/// so a drain of N items costs one listing.
/// Each claim still carries the reading of the moment it is taken.
///   A push record that a merge,
/// a cherry-pick,
/// a revert,
/// an applied patch or a pull left names the command whose programs its push must run with
///  (`push_record_waiting_for_its_programs.rs`),
/// so this look leaves it and answers the records that wait for the caller to look again for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { claimed, waitingForPrograms } = claimAllOf(workDir, kinds)
/// ```
#[cfg(test)]
pub(crate) fn claim_all_of(
    work_dir: &Path,
    kinds: &[WorkKind],
) -> Result<ClaimsOfALook, String> {
    let mut claimed: Vec<Claimed> = Vec::new();
    let mut waiting_for_programs: Vec<Reading> = Vec::new();
    let mut waiting_for_sweep: Vec<LandedSweepWaiting> = Vec::new();
    let mut waiting_for_relink: Vec<String> = Vec::new();
    let mut waiting_for_slot: Vec<String> = Vec::new();
    let mut owners: ClaimOwnersOfOneLook = ClaimOwnersOfOneLook::before_any_question();
    let claims_pushes: bool = kinds.contains(&WorkKind::Push);
    let claims_sweeps: bool = kinds.contains(&WorkKind::LandedSweep);
    // What: whether this look already claimed a landed sweep of this directory.
    // Why:  one sweep at a time per repository, and the running registry covers sweeps another look started.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let claimedSweep = false;
    // ```
    let mut claimed_sweep: bool = false;
    for (id, queued) in entries_oldest_first(work_dir, PENDING) {
        // What: A push record that waits for the programs of a command that still lives is left where it is, unless this
        //  service already holds those programs.
        // Why:  Those programs reach this service's memory with the wake that follows the record, and a round that took the
        //  record in between ran the push with the service's own list; a record whose values are here is claimed like any
        //  other, and one whose command is gone waits no longer and is taken by this same look.
        if claims_pushes
            && id.starts_with(format!("{}-", WorkKind::Push.name()).as_str())
            && let Some(reading) = waiting_push_record(work_dir, id.as_str())
        {
            waiting_for_programs.push(reading);
            continue;
        }
        // What: A landed sweep is left pending while another sweep of this repository runs or was claimed by this look.
        // Why:  It keeps the lane free, spends no try, and the drain asks to be looked at again after its own pause.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const running = directoryOf(workDir) !== undefined && aLandedSweepIsRunning(directoryOf(workDir));
        // if (claimsSweeps && id.startsWith('landed-sweep-') && (running || claimedSweep)) {
        //   waitingForSweep.push({ id, reason: 'another landed sweep of this repository is running' });
        //   continue;
        // }
        // ```
        if let Some(waiting) =
            waiting_landed_sweep(id.as_str(), work_dir, claims_sweeps, claimed_sweep)
        {
            waiting_for_sweep.push(waiting);
            continue;
        }
        if filling_waits_for_relink(id.as_str(), work_dir) {
            waiting_for_relink.push(String::from(id));
            continue;
        }
        if unfinished_add_waits_for_slot_claim(work_dir, id.as_str(), queued, &mut owners) {
            waiting_for_slot.push(String::from(id));
            continue;
        }
        // Each claim carries the reading of the moment it is taken, not of the start of the round, which a long round makes
        //  most of a lease old.
        if let Some(taken) = take_entry(
            work_dir,
            id.as_str(),
            queued,
            kinds,
            &ClaimTime::read(),
            &stamp_modification_time,
        )? {
            claimed_sweep = claimed_sweep || taken.item.kind == WorkKind::LandedSweep;
            claimed.push(taken);
        }
    }
    return Ok(ClaimsOfALook {
        claimed,
        waiting_for_programs,
        waiting_for_sweep,
        waiting_for_relink,
        waiting_for_slot,
    });
}
