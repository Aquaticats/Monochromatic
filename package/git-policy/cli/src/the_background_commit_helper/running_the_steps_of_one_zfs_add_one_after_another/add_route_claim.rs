//! What:
//!  Taking one slot's single-owner claim for the add route,
//!  and refusing with the live owner's process id.
//! Why:
//!  The claim file keeps one command for one slot
//!  (`doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  A0 and W5),
//!  and the removal's controls call this same function
//!  so an add and a removal cannot take different claims for one slot.
//!  It is a file of its own because the runner was over the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const claim = takeTheClaim(home, slot);
//! ```

use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::StepRefusal;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::claim_prefix;

/// Take the slot's claim,
/// or refuse with the live owner's process id.
///
/// Public to the crate so the removal's controls can show an add meeting the claim a
/// removal holds through this route's own call rather than a copy of its arguments.
pub(crate) fn take_the_claim(
    home: &std::path::Path,
    slot: &str,
) -> Result<crate::converting_the_main_checkout::single_owner_claim::OwnerClaim, StepRefusal> {
    return match crate::converting_the_main_checkout::single_owner_claim::take_claim(
        home,
        claim_prefix(slot).as_os_str(),
    ) {
        Ok(crate::converting_the_main_checkout::single_owner_claim::ClaimOutcome::Held(claim)) => {
            Ok(claim)
        }
        Ok(crate::converting_the_main_checkout::single_owner_claim::ClaimOutcome::Busy(owner)) => {
            Err(StepRefusal::refused(format!(
                "another command holds the claim on {slot} (process {}), so this add changed nothing. Ways forward: wait for that command to end, or stop it if it is not running",
                owner.pid
            )))
        }
        Err(error) => Err(StepRefusal::refused(format!(
            "the claim on {slot} cannot be taken ({error:?}), so nothing was changed"
        ))),
    };
}
