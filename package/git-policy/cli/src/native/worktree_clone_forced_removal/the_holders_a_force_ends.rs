//! What:
//!  The arm this build answers a two-force removal with:
//!  before the plan,
//!  the refusals a read can make and the endings of the holders that command may end,
//!  after it,
//!  the act's own caller,
//!  the ending its weighing gives each holder the scan named,
//!  and the bound the removal's destroy is re-asked under.
//! Why:
//!  The design's second round is to hand the force count to the forced arm,
//!  and the removal's own folder may not use this one:
//!  this one already uses the removal's folder for its plan's shapes,
//!  so the crate's `rust/folder-uses-links` rule holds the two in one loop it
//!  tolerates and allows a round to remove a use and never add one.
//!  The seam's shapes therefore live in `foundation`,
//!  which every frame between the crate root and the removal's completion already names
//!  (`foundation/the_holders_a_forced_removal_hands_over.rs`),
//!  and the value is threaded down from the crate root that builds this arm.
//!  What is built here is the arm such a removal is answered by:
//!  `before_the_clone_leaves_its_slot` makes the refusals the account's own reads can make,
//!  before the removal asks for the unmount,
//!  then ends in place the path holders of the command's own namespace that force may end,
//!  so a refusal leaves the worktree mounted where it stands with no plan written,
//!  and a holder that command may not end is refused by name with the line to run again,
//!  and `before_the_removal_acts` asks the act's own caller,
//!  which weighs every holder the fresh scan named and ends the ones the table ends,
//!  and it answers the removal with what the act did or with its sentence.
//!  A person's command reaches it,
//!  at two forces alone.
//!  The act ends a holder of this account's own session task through its pin,
//!  and three reads name a kind:
//!  the account the holder's task runs as,
//!  the user namespace that owns the holder namespace's mounts,
//!  which is what tells a locked holder,
//!  and the task's own control-group line,
//!  which the sparing comparison reads,
//!  as the unit half of the never-end set and the ancestor walk do too.
//!  A locked holder that is a service unit of this account's own user manager is the one kind
//!  whose ending is that manager's stop,
//!  made after every refusal the act can prove
//!  (`the_tasks_the_act_weighs.rs`,
//!  `names_the_accounts_own_unit`,
//!  and `the_stops_the_act_makes.rs`).
//!  The structural stage and the unmount stage of one holder namespace answer no caller,
//!  and the rounds beside this one build those.
//!  A holder whose kind this build cannot name refuses,
//!  because the design keeps a read the act could not make among its refusals
//!  (`ForcedRefusal::Blind`).
//!  A task of this account is the table's same-account kind,
//!  a task of another account is that kind,
//!  and a task of a namespace the kernel locked is the locked kind,
//!  which is the one kind of the three that the account does not decide.
//!  This build cannot yet tell a unit's task from a plain one,
//!  which the round that reads a task's own control group builds,
//!  and the kinds it names take the one ending the table gives them,
//!  so the naming moves the sentence's owed arm and never the act.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const beforeThePlan = arm.beforeTheCloneLeavesItsSlot({ slot, dataset, holders, ownNamespace, ownMounts });
//! const made = arm.beforeTheRemovalActs({ slot, dataset, commonDir, datasetGuid, holders, reread, rest });
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHolderItCannotEnd,
    TheActToMake,
    TheBoundsOnTheDestroysReAsk,
    TheEndingsItMade,
    TheHoldersAForceAsksAbout,
    TheHoldersAForceEnds,
    WhereTheActWasMade,
};
use crate::worktree_clone_forced_removal::forced_arm_numbers::TimeoutWindow;
use crate::worktree_clone_forced_removal::forced_arm_numbers::{
    RELEASE_ASK_PAUSE,
    the_release_wait,
};
use crate::worktree_clone_forced_removal::the_act_the_removal_asks_for::make_the_act;
use crate::worktree_clone_forced_removal::the_detached_child::THE_RECORDS_ROOT;
use crate::worktree_clone_forced_removal::the_holders_the_arm_ends_before_the_plan::{
    TheQuestionTheArmIsAsked,
    the_holders_the_arm_ends_before_the_plan,
};
use crate::worktree_clone_forced_removal::the_live_process_table::TheLiveProcessTable;
use crate::worktree_clone_forced_removal::the_unit_a_two_force_removal_reads::TheCommandOwnLine;
use crate::worktree_clone_forced_removal::the_unit_a_two_force_removal_reads::the_command_own_line;
use crate::worktree_clone_forced_removal::the_weighing_the_act_makes::TheActTheArmMakes;
use crate::worktree_clone_mount_protocol::request_nonce::RequestNonce;
use std::path::Path;

/// What:
///  The arm this build has:
///  it makes the refusals a read can make before the unmount,
///  and it asks the act's own caller once per removal at two forces.
/// Why:
///  The first call decides whether the removal can finish at all,
///  while nothing outside this process
///  has changed yet;
///  the second weighs every holder a fresh scan named after the plan,
///  ends the ones the table ends by ending their blockers through their own pins,
///  and sends the command to a child of its own session where one holder is its own session leader or an ancestor.
///  A run with no holder answers nothing and the removal goes on as it did,
///  and the bound the destroy's re-ask spends is answered here too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheForcedArmThisBuildHas implements TheHoldersAForceEnds {
///   beforeTheCloneLeavesItsSlot(request) { return theHoldersTheArmEndsBeforeThePlan({ ...request, recordsRoot: '/proc', nonce: freshNonce(), line: theCommandOwnLine(), window: theWindow, namespaces: '/proc' }); }
///   beforeTheRemovalActs(request) { return makeTheAct({ ...request }); }
/// }
/// ```
pub struct TheForcedArmThisBuildHas;

impl TheHoldersAForceEnds for TheForcedArmThisBuildHas {
    /// What:
    ///  Make the refusals the account's own reads can make,
    ///  before the removal asks for the unmount,
    ///  and then end in place the holders of the command's own namespace that force may end.
    /// Why:
    ///  The removal's order calls this before the clone leaves its slot,
    ///  so a refusal here leaves the worktree mounted where it stands and writes no plan,
    ///  and a holder the command may not end is named with the line to run again rather than handed to a program
    ///  of the removal's own.
    ///  The endings' lines travel back through the arm because the removal's folder may not read this one's shapes.
    ///  The act after the plan ends whatever appears in between,
    ///  and reads every refusal here again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const made = theHoldersTheArmEndsBeforeThePlan({ ...over, recordsRoot: '/proc', nonce: freshNonce(), line: theCommandOwnLine(), window, namespaces });
    /// ```
    fn before_the_clone_leaves_its_slot(
        &self,
        over: &TheHoldersAForceAsksAbout<'_>,
    ) -> Result<TheEndingsItMade, AHolderItCannotEnd> {
        // What: the request this act's own lines carry, made here because the plan's request does not exist yet.
        // Why:  a `blocker-ended` line without a request could not be tied to what asked for it, and the plan's nonce is
        //  written only after the unmount this act makes possible.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const nonce = RequestNonce.fresh();   // throws
        // ```
        let nonce: RequestNonce = RequestNonce::fresh().map_err(|refusal| {
            return AHolderItCannotEnd {
                said: refusal.message(),
            };
        })?;
        // What: the window the signal stage keeps, from the build's own two constants.
        // Why:  a build that leaves one unset answers the refusal that names the constant rather than a default.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const window = TimeoutWindow.ofTheConstants();
        // ```
        let window: TimeoutWindow = TimeoutWindow::of_the_constants().map_err(|refusal| {
            return AHolderItCannotEnd {
                said: refusal.to_string(),
            };
        })?;
        // What: the two answers of this command's own control-group file, read once.
        // Why:  the refusals and the set the endings are weighed against are measured from one read, so a holder
        //  cannot be weighed against a set the refusals never saw.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const line = theCommandOwnLine();
        // ```
        let line: TheCommandOwnLine = the_command_own_line();
        let namespaces = TheLiveProcessTable {
            records_root: Path::new(THE_RECORDS_ROOT),
        };
        return the_holders_the_arm_ends_before_the_plan(
            &TheQuestionTheArmIsAsked {
                slot: over.slot,
                dataset: over.dataset,
                holders: over.holders,
                own_namespace: over.own_namespace,
                own_mounts: over.own_mounts,
                records_root: Path::new(THE_RECORDS_ROOT),
                nonce: &nonce,
                line: &line,
                window,
                namespaces: &namespaces,
            },
            &mut std::thread::sleep,
        );
    }

    fn before_the_removal_acts(
        &self,
        over: &TheActToMake<'_>,
    ) -> WhereTheActWasMade {
        // What: the reads of a holder namespace's tasks, which a release answers from the process table the removal
        //       handed it.
        // Why:  a control states them instead, so no control mounts anything or reads another account's processes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const namespaces = new TheLiveProcessTable(over.recordsRoot);
        // ```
        let namespaces = TheLiveProcessTable {
            records_root: over.records_root,
        };
        let made: Result<WhereTheActWasMade, AHolderItCannotEnd> =
            make_the_act(&TheActTheArmMakes {
                slot: over.slot,
                dataset: over.dataset,
                common_dir: over.common_dir,
                dataset_guid: over.dataset_guid,
                holders: over.holders,
                reread: over.reread,
                rest: over.rest,
                records_root: over.records_root,
                namespaces: &namespaces,
                detached: false,
                claim: over.claim.clone(),
                trace: over.trace,
            });
        return match made {
            Ok(where_it_was_made) => where_it_was_made,
            Err(refusal) => WhereTheActWasMade::Refused {
                said: refusal.said,
            },
        };
    }

    /// What:
    ///  The bound on the destroy's re-ask and the pause between two asks,
    ///  as this build's own constants set them.
    /// Why:
    ///  The removal's order asks the pool's destroy and may not name this folder,
    ///  so the two numbers travel through the arm it is already handed;
    ///  a build that leaves the bound unset answers the refusal that names the constant rather than a default.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { wait: T_RELEASE, pause: RELEASE_ASK_PAUSE };   // throws while T_release is unset
    /// ```
    fn the_bounds_on_the_destroys_re_ask(&self) -> Result<TheBoundsOnTheDestroysReAsk, String> {
        let wait: std::time::Duration =
            the_release_wait().map_err(|refusal| return refusal.to_string())?;
        return Ok(TheBoundsOnTheDestroysReAsk {
            wait,
            pause: RELEASE_ASK_PAUSE,
        });
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_holders_a_force_ends_tests.rs"]
mod tests;
