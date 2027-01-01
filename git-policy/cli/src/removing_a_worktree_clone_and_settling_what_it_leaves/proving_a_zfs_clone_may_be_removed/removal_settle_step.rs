//! What:
//!  The Git settle of one removal,
//!  called only with the proof that this slot's clone is gone.
//! Why:
//!  The settle removes a registration,
//!  a pointer and a folder the next add reuses,
//!  so no caller may reach it on a guess
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Removal and recovery",
//!  step 5).
//!  The absence is proved here again rather than taken from the caller's own word,
//!  and the live settle itself refuses a registration of another identity.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const settled = settleTheRegistration(input, plan);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_removals::TheSubmodulesFolder;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::clone_destruction_proof::{
    CloneDestructionProof,
    TheLiveCloneAnswer,
    prove_the_recorded_clone_is_gone,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::recorded_lock_facts::{
    RecordedClone,
    read_the_recorded_facts,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_inputs::RemovalCompletion;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_records_end::WhichCloneThisRunDestroyed;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_settle::{
    SettleAnswer,
    SettleRequest,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_clones_absence::CloneAbsence;

/// What:
///  The Git settle,
///  which runs only with a proof that this slot's clone is gone.
/// Why:
///  The settle removes a registration,
///  a pointer and a folder the next add reuses,
///  so it is the one removal-side step that may not be retried on a guess twice.
///
/// # Throws
/// A pool that cannot prove the absence,
/// or the settle's own refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settled = settleTheRegistration(input, plan);
/// ```
fn a_settle_debug_refusal<T, E: std::fmt::Debug>(
    result: Result<T, E>,
    step: &'static str,
) -> Result<T, RemovalStop> {
    return match result {
        Ok(value) => Ok(value),
        Err(refusal) => Err(RemovalStop::TheSettleRefused {
            step: String::from(step),
            said: format!("{refusal:?}"),
        }),
    };
}

pub(crate) fn settle_the_registration(
    input: &RemovalCompletion<'_>,
    plan: &DestructionPlan,
    which_clone_this_run_destroyed: WhichCloneThisRunDestroyed,
) -> Result<SettleAnswer, RemovalStop> {
    match crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_clones_absence::the_clone_absence(
        input.probe,
        plan.facts.clone_dataset.as_str(),
        plan.facts.clone_guid,
    )? {
        CloneAbsence::Gone => {}
        CloneAbsence::There {
            name,
            ..
        } => {
            return Err(RemovalStop::TheSettleRefused {
                step: String::from("the clone's absence"),
                said: format!("`{name}` still answers"),
            });
        }
        CloneAbsence::Reused {
            guid,
        } => {
            return Err(RemovalStop::TheSettleRefused {
                step: String::from("the clone's absence"),
                said: format!("the name answers GUID `{}`", guid.file_name()),
            });
        }
    }
    let record = a_settle_debug_refusal(
        read_the_recorded_facts(input.entry.common_dir, input.entry.slot),
        "the binding's lock facts",
    )?;
    let Some(_registration) = record.registration.clone() else {
        return Ok(SettleAnswer {
            wrote_the_lost_lock: false,
            released_the_lock: false,
            removed_the_registration: false,
            removed_the_underlay: false,
            lines: Vec::new(),
        });
    };
    // What: the clone the lock's release is proved against is the one the binding names when this run destroyed another object under that name.
    // Why: the absence check above proved the name answers nothing, so both GUIDs are gone; the lock belongs to the add's clone, and the
    //  release compares its proof with the binding's own clone (`making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::lock_release`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clone = which === 'the-records-own' ? {dataset: plan.dataset, guid: plan.guid} : {dataset: record.dataset, guid: record.guid};
    // ```
    let clone: RecordedClone = match which_clone_this_run_destroyed {
        WhichCloneThisRunDestroyed::TheRecordsOwn => RecordedClone {
            dataset: plan.facts.clone_dataset.clone(),
            guid: Some(plan.facts.clone_guid),
        },
        WhichCloneThisRunDestroyed::ThePoolsAnswerUnderTheRecordsName => RecordedClone {
            dataset: record.clone.dataset.clone(),
            guid: record.clone.guid,
        },
    };
    let proof: CloneDestructionProof = match prove_the_recorded_clone_is_gone(
        input.entry.slot,
        &clone,
        &TheLiveCloneAnswer::Absent,
    ) {
        Ok(proof) => proof,
        Err(refusal) => {
            return Err(RemovalStop::TheSettleRefused {
                step: String::from("the destruction proof"),
                said: refusal.words(),
            });
        }
    };
    return input.settle.settle_the_registration(&SettleRequest {
        common_dir: input.entry.common_dir,
        slot: input.entry.slot,
        slot_path: plan.facts.target.as_path(),
        registration_id: plan.facts.registration_id.as_slice(),
        admin: plan.facts.admin.as_str(),
        slot_identity: record.slot_identity,
        proof: &proof,
        // One force is Git's own way past the `modules` folder it refuses without one, so the settle of a command that
        // carried it may delete that folder, and a command that carried none may not.
        the_submodules_folder: if input.force.is_given() {
            TheSubmodulesFolder::Goes
        } else {
            TheSubmodulesFolder::Kept
        },
    });
}

/// What:
///  The Git settle of a removal whose clone is owed and still stands.
/// Why:
///  The folder and Git's entry must go at once while the clone stays unmounted,
///  so the absence proof the ordinary settle makes is not asked;
///  the registration's own identity and the lock's sentence are still checked by the live settle.
///
/// # Throws
/// A settle refusal or a binding that cannot be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settled = settleTheRegistrationOfAnOwedClone(input, plan);
/// ```
pub(crate) fn settle_the_registration_of_an_owed_clone(
    input: &RemovalCompletion<'_>,
    plan: &DestructionPlan,
) -> Result<SettleAnswer, RemovalStop> {
    let record = a_settle_debug_refusal(
        read_the_recorded_facts(input.entry.common_dir, input.entry.slot),
        "the binding's lock facts",
    )?;
    let Some(_registration) = record.registration.clone() else {
        return Ok(SettleAnswer {
            wrote_the_lost_lock: false,
            released_the_lock: false,
            removed_the_registration: false,
            removed_the_underlay: false,
            lines: Vec::new(),
        });
    };
    let proof: CloneDestructionProof = CloneDestructionProof::an_owed_clone(
        input.entry.slot,
        plan.facts.clone_dataset.as_str(),
        plan.facts.clone_guid,
    );
    return input.settle.settle_the_registration(&SettleRequest {
        common_dir: input.entry.common_dir,
        slot: input.entry.slot,
        slot_path: plan.facts.target.as_path(),
        registration_id: plan.facts.registration_id.as_slice(),
        admin: plan.facts.admin.as_str(),
        slot_identity: record.slot_identity,
        proof: &proof,
        the_submodules_folder: TheSubmodulesFolder::Kept,
    });
}

/// One plan write through the folder that publishes it whole.
/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "removal_settle_step_tests.rs"]
mod tests;
