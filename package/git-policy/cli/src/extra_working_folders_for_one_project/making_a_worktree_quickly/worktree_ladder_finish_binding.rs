//! What:
//!  What one add holds once real Git returned:
//! the binding of the worktree to the directories Git made for it,
//! and the claim on the stage name,
//! which is released unless a rung took it.
//! Why:
//!  Every write the ladder makes goes to the bound worktree and is checked against the binding,
//! so a worktree that was moved or replaced meanwhile is never written,
//! and a run against a replacement is never taken for the add's.
//! A binding that cannot be proven ends the ladder for this add and leaves what Git made as it is.
//! A claim a rung took travels on to the copy,
//! so the record of an add never disappears between the end of its checkout and the copy.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const bound = bind({ claim, source, plan }); // throws a reason
//! releaseClaim({ claim, swapped }); // a failure is logged, never thrown
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::{
    begin_step,
    end_step,
};
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding::{
    Bound,
    bind_registration,
};
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::SnapshotSource;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim_held_by_a_command::StageClaim;

/// The tag every line about the ladder's work is tagged with.
/// Why:
///  The subject is one,
/// so every file it was split into carries the same word,
///  and a person's search of the log keeps finding all of it.
pub(crate) const TAG: &str = "worktreeLadder";

/// What:
///  Bind the add to the directories Git made,
/// and write that binding to the add's record.
/// Why:
///   Every write below goes to the bound worktree and is checked against the binding.
/// A binding that cannot be proven ends
///  the ladder for this add,
/// leaving what Git made as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bound = await bind(claim, source, plan); // throws a reason
/// ```
pub(crate) fn bind(
    claim: &StageClaim,
    source: &SnapshotSource,
    plan: &AddPlan,
) -> Result<Bound, String> {
    let bind_registration_entered: bool = begin_step("bindRegistration");
    let bind_registration_outcome =
        bind_registration(source.common_dir.as_path(), plan.destination.as_path());
    end_step(bind_registration_entered);
    let bound: Bound = bind_registration_outcome?;
    let record_binding_entered: bool = begin_step("recordBinding");
    let record_binding_outcome = claim.record_binding(&bound.binding);
    end_step(record_binding_entered);
    if let Err(error) = record_binding_outcome {
        warn(TAG, format!("the binding of the add could not be recorded ({}); an interruption will be reported by path only", error.0).as_str());
    }
    return Ok(bound);
}

/// Release the claim on a stage name,
/// saying so when that fails;
/// flushing nothing when a subvolume was swapped into place.
pub(crate) fn release_claim(
    claim: StageClaim,
    swapped: bool,
) {
    let release_claim_entered: bool = begin_step("releaseClaim");
    let released: Result<(), WorktreeCopyError> = if swapped {
        claim.release_unsynced()
    } else {
        claim.release()
    };
    end_step(release_claim_entered);
    if let Err(error) = released {
        warn(
            TAG,
            format!("the stage claim could not be released ({})", error.0).as_str(),
        );
    }
}
