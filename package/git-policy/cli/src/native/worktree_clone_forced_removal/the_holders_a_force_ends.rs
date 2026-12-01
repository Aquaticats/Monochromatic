//! What:
//!  The arm this build answers a two-force removal with:
//!  the refusals a read can make before the clone leaves its slot,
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
//!  so a refusal leaves the worktree mounted where it stands with no plan written,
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
//!  as the locked-unit refusal and the ancestor walk do too.
//!  A locked holder that is a service unit of this account's own user manager refuses the act
//!  (`the_weighing_the_act_makes.rs`,
//!  `names_the_accounts_own_unit`).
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
//! const made = arm.beforeTheRemovalActs({ slot, dataset, commonDir, datasetGuid, holders, reread, rest });
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHolderItCannotEnd,
    TheActToMake,
    TheBoundsOnTheDestroysReAsk,
    TheHoldersAForceAsksAbout,
    TheHoldersAForceEnds,
    WhereTheActWasMade,
};
use crate::worktree_clone_forced_removal::forced_arm_numbers::{
    RELEASE_ASK_PAUSE,
    the_release_wait,
};
use crate::worktree_clone_forced_removal::the_act_the_removal_asks_for::make_the_act;
use crate::worktree_clone_forced_removal::the_detached_child::THE_RECORDS_ROOT;
use crate::worktree_clone_forced_removal::the_live_process_table::TheLiveProcessTable;
use crate::worktree_clone_forced_removal::the_refusals_before_the_clone_leaves_its_slot::{
    TheReadBeforeTheUnmount,
    the_refusals_before_the_clone_leaves_its_slot,
};
use crate::worktree_clone_forced_removal::the_weighing_the_act_makes::TheActTheArmMakes;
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
///   beforeTheCloneLeavesItsSlot(request) { return theRefusalsBeforeTheCloneLeavesItsSlot({ ...request, recordsRoot: '/proc' }); }
///   beforeTheRemovalActs(request) { return makeTheAct({ ...request }); }
/// }
/// ```
pub struct TheForcedArmThisBuildHas;

impl TheHoldersAForceEnds for TheForcedArmThisBuildHas {
    /// What:
    ///  Make the refusals the account's own reads can make,
    ///  before the removal asks for the unmount.
    /// Why:
    ///  The removal's order calls this before the clone leaves its slot,
    ///  so a refusal here leaves the worktree mounted where it stands and writes no plan;
    ///  the endings are the act's and stay after the plan.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// theRefusalsBeforeTheCloneLeavesItsSlot({ slot: over.slot, holders: over.holders, blind: over.blind, recordsRoot: '/proc' });
    /// ```
    fn before_the_clone_leaves_its_slot(
        &self,
        over: &TheHoldersAForceAsksAbout<'_>,
    ) -> Result<(), AHolderItCannotEnd> {
        return the_refusals_before_the_clone_leaves_its_slot(&TheReadBeforeTheUnmount {
            slot: over.slot,
            holders: over.holders,
            blind: over.blind,
            records_root: Path::new(THE_RECORDS_ROOT),
        });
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
                blind: over.blind,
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
