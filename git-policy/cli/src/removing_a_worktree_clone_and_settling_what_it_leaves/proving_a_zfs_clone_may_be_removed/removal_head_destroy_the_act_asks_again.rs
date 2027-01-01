//! The head destroy the forced act asks again,
//! which is the one request of the removal a holder can meet,
//! tried again while the pool says the dataset is busy,
//! and then searched for who keeps it.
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
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::held_worktree_record::{
    AHolderOfAHeldWorktree,
    LAYER_HOLDER_MARK,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_names_and_states::the_names_not_destroyed;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_holder_scan::{
    refuse_the_holders,
    remember_held_holders,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_inputs::RemovalCompletion;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_destruction::refuse_a_marked_or_replaced_origin;
/// The origin the checks before a destroy compare with.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::checking_the_origin_mark_and_where_a_process_stands::planned_origin::PlannedOrigin;
/// The search for who keeps a refused dataset busy,
/// and the lines a person reads about it.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finding_who_keeps_a_refused_destroy_busy::the_words_about_who_keeps_a_dataset_busy::the_lines_about;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finding_who_keeps_a_refused_destroy_busy::who_keeps_a_refused_destroy_busy::{
    AWayOfKeeping,
    WhoKeepsItBusy,
};
use std::path::Path;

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
fn the_head_destroy_the_act_asks_again(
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
struct TheHeadDestroyTheRemovalReaches<'a> {
    /// The plan the head destroy rewrites.
    plan: &'a mut DestructionPlan,
    /// The folder each write publishes into.
    folder: &'a PlanFolder,
    /// The slot this removal is removing,
    /// which a refused write's sentence names with the way back.
    slot: &'a str,
    /// The pool reads the absence proof makes.
    probe: &'a dyn DatasetReader,
    /// The device the one destroy goes to.
    device: &'a dyn DatasetDestroyDevice,
    /// The arm two forces reach,
    /// which answers the bound on the re-ask.
    forced_arm: &'a dyn TheHoldersAForceEnds,
}

/// What:
///  Whether the head destroy ended because the pool called the dataset busy,
///  with every one of the clone's own snapshots already gone.
///  `libc::EBUSY` is the kernel's number for "in use".
/// Why:
///  That answer means something uses the dataset,
///  and no name this run left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thePoolSaidBusy = (head, plan) => head.word === 'refused' && notDestroyed(plan).length === 0 && head.errno === EBUSY;
/// ```
fn the_pool_said_busy(
    head: &HeadDestroyed,
    plan: &DestructionPlan,
) -> bool {
    // What: `ok()` turns the conversion's `Result` into an `Option`, so two options can be compared.
    // Why:  the kernel's number is signed and the plan's is not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return head.errno === EBUSY;
    // ```
    return head.head == HeadWord::Refused
        && the_names_not_destroyed(plan).is_empty()
        && head.errno == u32::try_from(libc::EBUSY).ok();
}

/// What:
///  The holders a held worktree's record keeps for what a search found.
/// Why:
///  A removal the commit service carries out then leaves the worktree while they last,
///  and says so once,
///  instead of trying on every command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holders = found.keepers.flatMap(keeper => keeper.ways.map(way => record(keeper, way)));
/// ```
fn the_holders_to_record(
    found: &WhoKeepsItBusy,
    worktree: &Path,
) -> Vec<AHolderOfAHeldWorktree> {
    let mut holders: Vec<AHolderOfAHeldWorktree> = Vec::new();
    for keeper in &found.keepers {
        for way in &keeper.ways {
            // What: `unwrap_or_default` takes the name, or empty text where the namespace could not be read.
            // Why:  the record's field is text.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let namespace = keeper.namespace ?? '';
            // ```
            let mut namespace: String = keeper.namespace.clone().unwrap_or_default();
            // What: `match` picks the mount point each way is recorded at; a process itself is recorded at the worktree.
            // Why:  an overlay is marked, so the record ends when the overlay goes and not only when its process ends.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const at = way.kind === 'process' ? worktree : way.at;
            // ```
            let at: &Path = match way {
                AWayOfKeeping::Itself(_how) => worktree,
                AWayOfKeeping::AMount {
                    at,
                } => at.as_path(),
                AWayOfKeeping::ALayer {
                    at,
                    ..
                } => {
                    namespace = format!("{LAYER_HOLDER_MARK}{namespace}");
                    at.as_path()
                }
            };
            holders.push(AHolderOfAHeldWorktree {
                pid: keeper.pid,
                namespace,
                mount_point: at.display().to_string(),
                process_words: keeper.words.clone(),
            });
        }
    }
    return holders;
}

/// What:
///  Everything the head destroy of one removal is tried with.
///  `&'a mut` lends a value that may be changed.
/// Why:
///  Each try makes the checks before a destroy again,
///  which write the plan and the count of unfinished reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Tried = { input; folder; plan; planned; residual };
/// ```
pub(super) struct TheHeadDestroyThatIsTriedAgain<'a, 'b> {
    /// Everything the removal drives.
    pub input: &'a RemovalCompletion<'b>,
    /// The folder the plan is published into.
    pub folder: &'a PlanFolder,
    /// The plan each try rewrites.
    pub plan: &'a mut DestructionPlan,
    /// The origin the checks compare with.
    pub planned: &'a PlannedOrigin,
    /// The most reads one scan could not finish.
    pub residual: &'a mut usize,
}

/// What:
///  Destroy the clone's head,
///  trying again for as long as the removal waits for a passing holder,
///  and where the pool still says busy,
///  search once for who keeps it.
///  The answer is the last try and the lines of that search,
///  which are empty when the pool did not say busy.
/// Why:
///  A dataset the pool calls busy is used by something,
///  and a person can end it only when told what it is.
///
/// # Throws
/// A check before a try that refused,
/// or the destroy's own stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [head, keepers] = theHeadDestroyWhileThePoolSaysBusy({ input, folder, plan, planned, residual });
/// ```
pub(super) fn the_head_destroy_while_the_pool_says_busy(
    the: TheHeadDestroyThatIsTriedAgain<'_, '_>
) -> Result<(HeadDestroyed, Vec<String>), RemovalStop> {
    let input: &RemovalCompletion<'_> = the.input;
    // What: the wait a typed removal gives a passing block, and nothing for one the commit service carries out.
    // Why:  one deadline covers the whole removal, so this block shares it with the ones before it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wait = input.unmount.theWaitUnder(input.force);
    // ```
    let wait = input.unmount.the_wait_under(input.force);
    // What: `loop` is `while (true)`, and `break` with a value answers it.
    // Why:  a pool that says busy is asked again while the wait lasts, with the checks before a destroy made again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { check(); const head = destroy(); if (!busy(head) || !wait?.anotherTry()) break; }
    // ```
    let head: HeadDestroyed = loop {
        *the.residual = (*the.residual).max(refuse_the_holders(input, the.plan)?);
        refuse_a_marked_or_replaced_origin(input.check, the.planned, the.plan)?;
        // What: the destroy is asked under the two numbers the forced act answers, and that step is the destruction step's.
        // Why:  the removal may not name the folder that sets the bound, so the arm the crate root threads down answers it,
        //  and a build whose bound is unset stops here rather than reading one refusal as final.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const asked = theHeadDestroyTheActAsksAgain({ plan, folder, probe: input.probe, device: input.head, forcedArm: input.forcedArm });
        // ```
        let asked: HeadDestroyed =
            the_head_destroy_the_act_asks_again(TheHeadDestroyTheRemovalReaches {
                plan: &mut *the.plan,
                folder: the.folder,
                slot: input.entry.slot,
                probe: input.probe,
                device: input.head,
                forced_arm: input.forced_arm,
            })?;
        if the_pool_said_busy(&asked, the.plan)
            && let Some(a_wait) = wait
            && a_wait.another_try(
                input.entry.slot,
                format!(
                    "the pool refused to destroy `{}` as busy",
                    the.plan.facts.clone_dataset
                )
                .as_str(),
            )
        {
            continue;
        }
        break asked;
    };
    if !the_pool_said_busy(&head, the.plan) {
        return Ok((head, Vec::new()));
    }
    // What: the search for who keeps the dataset, made once, after the wait and before the clone is put back.
    // Why:  a clone back at its slot is mounted again, and its own users would then be named as keepers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = input.holders.whoKeepsItBusy(plan.cloneDataset, plan.target);
    // ```
    let found: WhoKeepsItBusy = input.holders.who_keeps_it_busy(
        the.plan.facts.clone_dataset.as_str(),
        the.plan.facts.target.as_path(),
    );
    remember_held_holders(
        input,
        the.plan,
        the_holders_to_record(&found, the.plan.facts.target.as_path()).as_slice(),
    );
    return Ok((head, the_lines_about(&found)));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "removal_head_destroy_the_act_asks_again_tests.rs"]
mod tests;
