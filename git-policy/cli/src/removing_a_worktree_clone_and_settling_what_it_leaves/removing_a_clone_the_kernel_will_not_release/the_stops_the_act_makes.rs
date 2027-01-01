//! What:
//!  The stop of the act's locked units as the act asks it:
//!  one method,
//!  the release's own answer to it,
//!  and the questions both ask before anything is stopped.
//! Why:
//!  The act's own file may not reach this account's session bus itself:
//!  a control that runs one of the act's arms may ask no manager anything,
//!  and a build made for tests answers neither of this session's two places
//!  (`what_the_wrapper_and_the_commit_helper_say_to_each_other/reaching_the_service_of_a_worktree/session_runtime_directory_and_bus_address.rs`).
//!  So the act asks one method and a control answers it with a stand-in.
//!  The stop is an act,
//!  so it comes after the last refusal the act that ends the holders makes:
//!  `end_here` (`the_acts_shapes_and_endings.rs`) asks this method only once its
//!  whole list of holders has been weighed and no refusal was found,
//!  and a removal whose read refuses reaches this file not at all.
//!  The unit is never the one the command itself runs in:
//!  a holder the never-end set spares by the requester's own unit is refused
//!  before this file is asked,
//!  and that refusal names it
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "A two-force removal stops and names its own shell").
//!  An act whose holders include no locked unit of this account's own manager touches no bus and spends no wait,
//!  which is what keeps an ordinary two-force removal the act it was.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = stops.theStopTheLockedUnits({ slot, weighed, journal, requester });   // throws AHolderItCannotEnd
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::AHolderItCannotEnd;
use crate::waits_logs_names_and_checksums_used_everywhere::the_record_limits_and_printed_words_of_a_judged_lock::stale_ref_lock_message::shell_quote;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::a_service_unit_stopped_through_the_accounts_manager::the_accounts_own_session_bus;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_arm_numbers::the_stop_wait;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_endings::HolderKind;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_seams_of_a_stop::TheSeamsOfAStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_sentences_of_the_stops::the_bus_that_is_not_there;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_stop_of_one_locked_unit::{
    TheStopsTheActMakes,
    stop_the_units,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_weighing_the_act_makes::AHolderTheActWeighed;
use std::path::Path;
use std::time::Duration;

/// What:
///  The stop of the locked units,
///  as the act asks it.
/// Why:
///  A control that runs an arm of the act may ask this account's manager nothing,
///  so the act asks one method and the control answers it with its own stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface StopsTheLockedUnits { theStopTheLockedUnits(work: TheStopsTheActMakes): string[]; }
/// ```
pub(super) trait StopsTheLockedUnits {
    /// What:
    ///  The lines of the units this act stopped and of the tasks it ended where a stop did not end them,
    ///  in the act's own order,
    ///  or the sentence that stops the removal.
    /// Why:
    ///  The act puts these lines in front of the ones its own signal stage makes,
    ///  so a person reads what was stopped before what was ended.
    ///
    /// # Errors
    /// A task's control-group line could not be read,
    /// the line names no unit of this account's own manager,
    /// no session bus answered,
    /// a unit's tasks could not be read,
    /// a task outlived the stage,
    /// or a stage found the process that asked gone.
    fn the_stop_the_locked_units(
        &self,
        work: &TheStopsTheActMakes<'_>,
    ) -> Result<Vec<String>, AHolderItCannotEnd>;
}

/// What:
///  The release's own answer to the act:
///  this account's own session bus and the release's own waits.
/// Why:
///  The bus and the two waits are the three values a control may not reach,
///  so they are read in this one place and no other file of this folder names any of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheStopsThroughTheAccountsManager implements StopsTheLockedUnits {}
/// ```
pub(super) struct TheStopsThroughTheAccountsManager;

impl StopsTheLockedUnits for TheStopsThroughTheAccountsManager {
    /// What:
    ///  Stop the act's locked units through this account's own user manager,
    ///  with the release's own waits.
    /// Why:
    ///  An act with no locked unit of this account's own manager returns no line
    ///  and reads no bus,
    ///  which is what keeps every other two-force removal the act it was.
    ///
    /// # Errors
    /// Every answer `stop_the_units` refuses with,
    /// and the sentence a session with no bus answers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// theStopTheLockedUnits(work) { if (!hasOne(work.weighed)) return []; const bus = theAccountsOwnSessionBus() ?? throw; return stopTheUnits(work, seamsOfTheRelease(bus, theStopWait(), work.requester)); }
    /// ```
    fn the_stop_the_locked_units(
        &self,
        work: &TheStopsTheActMakes<'_>,
    ) -> Result<Vec<String>, AHolderItCannotEnd> {
        if !the_act_has_a_locked_unit(work.weighed) {
            return Ok(Vec::new());
        }
        let Some(bus) = the_accounts_own_session_bus() else {
            return Err(the_bus_that_is_not_there(work.slot));
        };
        let wait: Duration = match the_stop_wait() {
            Ok(wait) => wait,
            Err(refused) => {
                return Err(AHolderItCannotEnd {
                    said: format!(
                        "two forces were given, and this removal of the slot {} met a locked holder that is a service unit of this account's own user manager, and the wait its stop is given has no value in this build ({refused}), so nothing was stopped and nothing was ended",
                        shell_quote(Path::new(work.slot))
                    ),
                });
            }
        };
        return stop_the_units(
            work,
            &TheSeamsOfAStop::of_the_release(bus.as_path(), wait, work.requester),
        );
    }
}

/// What:
///  Whether an act's weighed holders include a locked holder of this account's own service unit.
/// Why:
///  That kind is the only one this folder's stop acts on,
///  and the question is asked before any bus or wait is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hasOne = weighed.some((holder) => holder.proved.kind === 'locked-unit-holder');
/// ```
fn the_act_has_a_locked_unit(weighed: &[AHolderTheActWeighed]) -> bool {
    for holder in weighed.iter() {
        if holder.proved.kind == HolderKind::LockedUnitHolder {
            return true;
        }
    }
    return false;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_stops_the_act_makes_tests.rs"]
mod tests;
