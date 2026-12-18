//! The head destroy the forced act asks again,
//! which is the one request of the removal a holder can meet.
//!
//! The two numbers it asks under are the act's own,
//! and this crate's removal folder may not name the folder that sets them,
//! so they arrive through the arm the crate root threads down to the removal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const head = theHeadDestroyTheActAsksAgain({ plan, folder, probe, device, forcedArm });
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
    TheBoundsOnTheDestroysReAsk,
    TheHoldersAForceEnds,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::DatasetReader;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_publication::PlanFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_head_destroy::{
    DatasetDestroyDevice,
    HeadDestroyRequest,
    HeadDestroyed,
    destroy_the_head,
    wait_out_the_pause,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;

/// What:
///  The head destroy one removal reaches,
///  asked under the two numbers the forced act answers.
/// Why:
///  The bound on asking a destroy again is the act's,
///  and the removal's folder may not name the folder that holds it,
///  so the numbers arrive through the arm the crate root threads down.
///  A build whose bound is unset stops here,
///  before any ask,
///  rather than reading one refusal as final.
///
/// # Throws
/// The arm's answer when it has no bound,
/// or the head destroy's own stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const head = theHeadDestroyTheActAsksAgain({ plan, folder, probe, device, forcedArm });
/// ```
pub(super) fn the_head_destroy_the_act_asks_again(
    request: TheHeadDestroyTheRemovalReaches<'_>
) -> Result<HeadDestroyed, RemovalStop> {
    let bounds: TheBoundsOnTheDestroysReAsk =
        match request.forced_arm.the_bounds_on_the_destroys_re_ask() {
            Ok(bounds) => bounds,
            Err(said) => {
                return Err(RemovalStop::TheReAskBoundHasNoValue {
                    said,
                });
            }
        };
    return destroy_the_head(&mut HeadDestroyRequest {
        plan: request.plan,
        folder: request.folder,
        slot: request.slot,
        probe: request.probe,
        device: request.device,
        wait: bounds.wait,
        pause: bounds.pause,
        sleep: &wait_out_the_pause,
    });
}

/// What:
///  Everything that step reads:
///  the plan it writes,
///  its folder,
///  the pool's proof and its device,
///  and the arm whose answer is the two bounds.
/// Why:
///  One value keeps a caller from handing one clone's plan to another's pool reads,
///  and a control that answers the arm answers the bound the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheHeadDestroyTheRemovalReaches = { plan; folder; slot; probe; device; forcedArm };
/// ```
pub(super) struct TheHeadDestroyTheRemovalReaches<'a> {
    /// The plan the head destroy rewrites.
    pub plan: &'a mut DestructionPlan,
    /// The folder each write publishes into.
    pub folder: &'a PlanFolder,
    /// The slot this removal is removing,
    /// which a refused write's sentence names with the way back.
    pub slot: &'a str,
    /// The pool reads the absence proof makes.
    pub probe: &'a dyn DatasetReader,
    /// The device the one destroy goes to.
    pub device: &'a dyn DatasetDestroyDevice,
    /// The arm two forces reach,
    /// which answers the bound on the re-ask.
    pub forced_arm: &'a dyn TheHoldersAForceEnds,
}
