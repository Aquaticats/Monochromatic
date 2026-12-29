//! What:
//!  The two ways a landed-worktree sweep begins:
//!  after the merge that just ran,
//!  and from the durable record a merge wrote for the commit service.
//! Why:
//!  Both choose their candidate branches and start the same walk over the registrations,
//!  and this file keeps those two beginnings beside the walk that follows them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sweep = sweepLandedWorktrees(place, before, now, landedBranch);
//! const recorded = sweepLandedWorktreesForRecord(place, record, control, sweepId);
//! ```

/// What:
///  `LandedCandidate` is a branch and the tip it held when the merge landed it,
///  `LandedSweepRecord` is the durable record one merge writes,
///  `LandedSweep` is the answer a sweep fills,
///  and `LandedPlace` is where it looks.
/// Why:
///  These are the facts and answer of both entry points.
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::{
    LandedPlace,
    LandedSweep,
    LandedSweepControl,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::{
    LandedCandidate,
    LandedSweepRecord,
};
/// What:
///  `Lineage` decides which branches a merge landed from the branches' reflogs.
/// Why:
///  Both entry points filter candidates by it.
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_which_was_made_from_which::Lineage;
/// What:
///  `candidates_landed_by_merge_with_reasons` names the branches the merge brought in.
/// Why:
///  The immediate sweep starts from that answer.
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_landed_branches::candidates_landed_by_merge_with_reasons;
/// What:
///  `sweep_selected` walks the registrations and examines every candidate.
/// Why:
///  Both entry points hand it their selected candidates.
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal::sweep_selected;

/// What:
///  The worktrees whose branch this merge landed,
///  removed when every condition holds and left with their reason otherwise.
/// Why:
///   The event that ends a worktree's use is its branch landing,
///  so the set is the branches contained in the new head and not those already contained in the head before the merge:
///  a branch that merely sat on an older commit of the landed branch is not work this merge brought in,
///  and neither is one that has never moved since it was made:
///  the commits it points at came from another branch,
///  which the merge brought in on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sweepLandedWorktrees(place, before, now, landedBranch)
/// ```
pub fn sweep_landed_worktrees(
    place: &LandedPlace<'_>,
    before: &str,
    now: &str,
    landed_branch: &str,
) -> LandedSweep {
    let mut sweep: LandedSweep = LandedSweep {
        landed_branch: String::from(landed_branch),
        ..LandedSweep::default()
    };
    // What: one reader remembers each branch's reflog for the whole sweep.
    // Why:  the candidates and the walk of their worktrees ask about the same branches.
    let lineage: Lineage<'_> = Lineage::read(place.context, place.common_dir);
    let landed: Vec<LandedCandidate> = match candidates_landed_by_merge_with_reasons(
        place.context,
        place.cwd,
        place.common_dir,
        before,
        now,
        landed_branch,
        &lineage,
    ) {
        Ok(found) => {
            let mut landed: Vec<LandedCandidate> = Vec::new();
            for one in found.into_iter() {
                landed.push(LandedCandidate {
                    reference: one.landing.reference,
                    tip: one.landing.tip,
                    kept_reason: one.kept_reason,
                });
            }
            landed
        }
        Err(reason) => {
            sweep.failed = Some(reason);
            return sweep;
        }
    };
    return sweep_selected(
        place,
        &landed,
        sweep,
        &lineage,
        &LandedSweepControl::none(),
        None,
        Some(now),
    );
}

/// What:
///  Sweep the worktrees of the candidate branches a merge recorded.
/// Why:
///   The merge has already chosen the branches it landed and the tips they held then,
///  and the service reads those from the durable record when it runs.
///  A branch whose tip is another commit now keeps its worktree,
///  because somebody began to work in it again between the merge and this examination.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sweep = sweepLandedWorktreesForRecord(place, record);
/// ```
pub(crate) fn sweep_landed_worktrees_for_record(
    place: &LandedPlace<'_>,
    record: &LandedSweepRecord,
    control: &LandedSweepControl,
    sweep_id: Option<&str>,
) -> LandedSweep {
    let sweep: LandedSweep = LandedSweep {
        landed_branch: record.landed_branch.clone(),
        ..LandedSweep::default()
    };
    // What: keep only the candidates whose work the recorded branch received.
    // Why:  a record an earlier release wrote can list a base that was only brought into a branch made from it
    //       (issue 7271).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const candidates = record.candidates.filter((one) => lineage.landed(one.reference, receiving));
    // ```
    let lineage: Lineage<'_> = Lineage::read(place.context, place.common_dir);
    let receiving: String = format!("refs/heads/{}", record.landed_branch);
    let mut candidates: Vec<LandedCandidate> = Vec::new();
    for one in &record.candidates {
        if lineage.landed(one.reference.as_str(), receiving.as_str()) {
            candidates.push(one.clone());
        }
    }
    return sweep_selected(
        place,
        &candidates,
        sweep,
        &lineage,
        control,
        sweep_id,
        Some(record.after.as_str()),
    );
}
