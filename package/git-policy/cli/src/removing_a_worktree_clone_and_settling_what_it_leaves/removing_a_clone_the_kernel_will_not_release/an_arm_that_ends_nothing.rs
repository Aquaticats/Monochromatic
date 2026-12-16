//! What:
//!  The arm a control hands a forwarded run or a removal when its subject is not what the arm does:
//!  one that answers every question with no ending and nothing said.
//! Why:
//!  A control whose subject is the copy,
//!  the removal or the loop still calls the frames the release threads the arm through,
//!  and the release's own arm asks the forced folder's table and refuses every holder it is handed,
//!  which would stop every removal such a control drives.
//!  So a control that is not about the arm passes this one,
//!  and the count's own controls pass a spy of their own
//!  (`removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures`).
//!  It ends nothing,
//!  signals nothing and unmounts nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class TheArmThatEndsNothing implements TheHoldersAForceEnds { endTheHolders() { return { lines: [] }; } }
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::{
    AHolderItCannotEnd,
    TheActToMake,
    TheBoundsOnTheDestroysReAsk,
    TheEndingsItMade,
    TheHoldersAForceAsksAbout,
    TheHoldersAForceEnds,
    WhereTheActWasMade,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_arm_numbers::{
    RELEASE_ASK_PAUSE,
    the_release_wait,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holders_a_force_ends::{
    the_callers_property,
    the_force_property,
};
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;

/// What:
///  An arm that answers every request with no line and no refusal.
/// Why:
///  A control that hands it over proves its own subject without the forced folder's table stopping the run,
///  and a removal that ends nothing goes on as it does with no holder at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const arm = new TheArmThatEndsNothing();
/// ```
pub struct TheArmThatEndsNothing;

impl TheHoldersAForceEnds for TheArmThatEndsNothing {
    /// What:
    ///  No refusal and no ending,
    ///  because the kinds this arm simulates are the ones a read never refuses.
    /// Why:
    ///  A control of another subject must not be stopped before the unmount by an arm it is not about,
    ///  and a control of the order's own lines must not read an ending this arm never made;
    ///  the release's own refusals and endings are the arm its own controls state.
    ///  Both positions answer nothing,
    ///  so a removal a control drives meets one refusal-free arm at each.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return;   // nothing refused
    /// ```
    fn the_read_and_its_refusals_before_the_locks_answer(
        &self,
        _over: &TheHoldersAForceAsksAbout<'_>,
    ) -> Result<(), AHolderItCannotEnd> {
        return Ok(());
    }

    /// What:
    ///  No refusal and no ending,
    ///  because the kinds this arm simulates are the ones a read never refuses.
    /// Why:
    ///  A control of another subject must not be stopped before the unmount by an arm it is not about,
    ///  and a control of the order's own lines must not read an ending this arm never made;
    ///  the release's own refusals and endings are the arm its own controls state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { lines: [] };   // nothing ended
    /// ```
    fn end_the_holders_the_read_passed(
        &self,
        _over: &TheHoldersAForceAsksAbout<'_>,
    ) -> Result<TheEndingsItMade, AHolderItCannotEnd> {
        return Ok(TheEndingsItMade::default());
    }

    fn before_the_removal_acts(
        &self,
        _over: &TheActToMake<'_>,
    ) -> WhereTheActWasMade {
        // What: nothing was ended, so the report gains no line and the removal goes on.
        // Why:  a control of another subject must not be stopped by the arm it is not about.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'in-this-command', lines: [] };
        // ```
        return WhereTheActWasMade::InThisCommand {
            lines: Vec::new(),
        };
    }

    /// What:
    ///  The wait and the pause of this build,
    ///  which a control is not about and so answers with the build's own numbers.
    /// Why:
    ///  A removal a control drives still reaches the destroy,
    ///  and the re-ask's bound is the release's and not the control's subject,
    ///  so it is answered here rather than planted per control.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { wait: T_RELEASE, pause: RELEASE_ASK_PAUSE };
    /// ```
    fn the_bounds_on_the_destroys_re_ask(&self) -> Result<TheBoundsOnTheDestroysReAsk, String> {
        return Ok(TheBoundsOnTheDestroysReAsk {
            wait: the_release_wait().map_err(|refusal| return refusal.to_string())?,
            pause: RELEASE_ASK_PAUSE,
        });
    }

    /// What:
    ///  The caller property one `unmount` intent travels with,
    ///  which this standby answers the release's own way,
    ///  because a control is not about the value and a removal still writes what it must.
    /// Why:
    ///  A forced removal that wrote no caller property would be a different removal from the release's,
    ///  so the standby reads this machine's own identity as the release does,
    ///  and the count decides whether the removal keeps the value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return theCallersProperty(nonce);   // the release's own places
    /// ```
    fn the_callers_property(
        &self,
        nonce: &str,
    ) -> Result<NvList, String> {
        return the_callers_property(nonce);
    }

    /// What:
    ///  The force property one `unmount` intent travels with,
    ///  answered the release's own way for the same reason.
    /// Why:
    ///  A removal of two forces writes this word,
    ///  and a control of another subject must still reach its end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return theForceProperty(nonce);
    /// ```
    fn the_force_property(
        &self,
        nonce: &str,
    ) -> Result<NvList, String> {
        return the_force_property(nonce);
    }
}
