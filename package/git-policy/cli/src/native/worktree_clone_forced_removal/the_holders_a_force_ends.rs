//! What:
//!  The arm this build answers a two-force removal with:
//!  the kind it names each holder the arm is handed by,
//!  the ending the table gives that kind,
//!  and the sentence it answers while it makes no ending.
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
//!  it is asked once per scan that saw a holder,
//!  it asks `ending_of` for every kind it can name,
//!  and it says what that answer is.
//!  No command reaches it yet,
//!  and the round that threads the seam down is the one that makes one reach it.
//!  It ends nothing:
//!  the mechanism that ends a holder of each kind is what the rounds after this one build,
//!  and the sentence says so rather than promising an end this build does not make.
//!  A holder whose kind this build cannot name refuses,
//!  because the design keeps a read the act could not make among its refusals
//!  (`ForcedRefusal::Blind`).
//!  The kind is named by the account the holder's task runs as,
//!  which is the one fact a scan of this account may read about a task it did not start:
//!  a task of this account is the table's same-account kind,
//!  and a task of another account is that kind.
//!  This build cannot yet tell a unit's task from a plain one,
//!  which the round that reads a task's own control group builds,
//!  and all three kinds take the one ending the table gives them,
//!  so the naming moves the sentence's owed arm and never the act.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const made = arm.endTheHolders({ slot, dataset, holders });   // throws a refusal this build makes no ending under
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHolderItCannotEnd,
    TheActToMake,
    TheBoundsOnTheDestroysReAsk,
    TheHoldersAForceEnds,
    WhereTheActWasMade,
};
use crate::worktree_clone_forced_removal::forced_arm_numbers::{
    RELEASE_ASK_PAUSE,
    the_release_wait,
};
use crate::worktree_clone_forced_removal::the_act_the_removal_asks_for::make_the_act;
use crate::worktree_clone_forced_removal::the_tasks_a_holder_namespace_has::TheLiveProcessTable;
use crate::worktree_clone_forced_removal::the_weighing_the_act_makes::TheActTheArmMakes;

/// What:
///  The arm this build has:
///  it asks the table for each holder's kind and makes no ending.
/// Why:
///  The count's path is what this round builds and the endings are the rounds
///  after it,
///  so the arm answers with the table's own word for each kind and with the arm
///  that kind still owes,
///  and it must end nothing:
///  no signal,
///  no unmount and no unit is touched here.
///  A run with no holder answers nothing and the removal goes on as it did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheForcedArmThisBuildHas implements TheHoldersAForceEnds {
///   endTheHolders(request) { ... throw new AHolderItCannotEnd(sentence); }
/// }
/// ```
pub struct TheForcedArmThisBuildHas;

impl TheHoldersAForceEnds for TheForcedArmThisBuildHas {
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
