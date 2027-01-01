//! What:
//!  Taking one slot's single-owner claim for the add route,
//!  and refusing with the live owner's process id.
//! Why:
//!  The claim file keeps one command for one slot
//!  (`doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  A0 and W5),
//!  and the removal's controls call this same function
//!  so an add and a removal cannot take different claims for one slot.
//!  A running try of the commit service to settle a cut-off add is asked to let go,
//!  as it is for a removal,
//!  and the add takes the claim when it has.
//!  It is a file of its own because the runner was over the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const claim = takeTheClaim(home, slot);
//! ```

/// Import what taking the claim answers.
/// What:
///  `ClaimOutcome` is either the claim this process holds or the live owner that stopped it.
/// Why:
///  The add turns a held claim into its own claim and a busy one into its refusal sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ClaimOutcome } from './single_owner_claim';
/// ```
use crate::converting_the_main_checkout::single_owner_claim::ClaimOutcome;
/// Import the refusal the add route prints.
/// What:
///  `StepRefusal` carries a sentence for a person and whether a proof refusal may retry.
/// Why:
///  A claim another command holds refuses the add with the words a person already reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StepRefusal } from './add_route_steps_facts_and_refusal';
/// ```
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::StepRefusal;
/// Import the one taker the add and the removal share.
/// What:
///  `take_the_slot_claim_over_a_try_to_settle` takes the slot's claim,
///  asking a running try of the commit service to let go while it looks again.
/// Why:
///  An add and a removal use the removal's own mechanism rather than two copies of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { takeTheSlotClaimOverATryToSettle } from './taking_the_slot_claim_over_a_try_to_settle';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::taking_the_slot_claim_over_a_try_to_settle::take_the_slot_claim_over_a_try_to_settle;

/// What:
///  Take the slot's claim,
///  or refuse with the live owner's process id.
/// Why:
///  Public to the crate so the removal's controls can show an add meeting the claim a
///  removal holds through this route's own call rather than a copy of its arguments.
///  A live owner that is another add or a removal is refused as before,
///  and so is a holder whose record cannot say it is a try.
///  A live owner that is the commit service's try to settle this slot is asked to let go,
///  and the add takes the claim when the try has given it back.
///  The add may take over at every point the try can stop at:
///  the try's stops are the check after it reads the binding,
///  the walks of a folder tree or of the folder watch,
///  every group of objects the pool is asked about,
///  before its rollback unmounts the clone,
///  and before its rollback destroys the clone.
///  At those points the try has written at most the live clone's identity and,
///  once its clone has left the slot,
///  the record's `cloned` phase;
///  the clone and its origin snapshot still stand,
///  and the add reads the binding under the claim it took and resumes from the phase the record names
///  (`add_route_run.rs`).
///  The try never stops after it destroys the clone or its snapshot:
///  it finishes the rollback while it still holds the claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claim = takeTheClaim(home, slot); // throws the owner's sentence when another command holds it
/// ```
pub(crate) fn take_the_claim(
    home: &std::path::Path,
    slot: &str,
) -> Result<crate::converting_the_main_checkout::single_owner_claim::OwnerClaim, StepRefusal> {
    let entered = crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin_step("zfsClaim");
    let answer = take_the_slot_claim_over_a_try_to_settle(home, slot);
    crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::end_step(entered);
    return match answer {
        Ok(ClaimOutcome::Held(claim)) => Ok(claim),
        Ok(ClaimOutcome::Busy(owner)) => Err(StepRefusal::refused(format!(
            "another command holds the claim on {slot} (process {}), so this add changed nothing. Ways forward: wait for that command to end, or stop it if it is not running",
            owner.pid
        ))),
        Err(error) => Err(StepRefusal::refused(format!(
            "the claim on {slot} cannot be taken ({error:?}), so nothing was changed"
        ))),
    };
}
