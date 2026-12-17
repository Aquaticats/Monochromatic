//! What:
//!  Whether a drawn tree has gone longer than any commit holds one without being renewed.
//! Why:
//!  A tree a renewal named is judged by that reading,
//!  and one no renewal named by its modification time.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const nothingHolds = (tree, now) => { const renewed = renewedAt(tree); return renewed ? nothingHoldsTheReading(renewed, ClaimTime.read()) : age(tree, now) > TWO_HOURS; };
//! ```

use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_drawn_renewal_reading::{
    nothing_holds_after,
    nothing_holds_the_reading,
    renewed_at,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use std::path::Path;
use std::time::SystemTime;

/// What:
///  Whether a drawn tree has gone longer than any commit holds one without being renewed.
/// Why:
///   This is the whole of the question a tree in use is told from an abandoned one by:
///  a tree is marked as used when it is drawn and again when it is taken,
///  a command renews what it holds,
///  and a command that stopped renews nothing,
///  so the answer needs no lock,
///  no process and no record of one.
///  A tree a renewal named is judged by that reading (`nothing_holds_the_reading`),
///  never by the wall clock,
///  because a wall clock that steps forward as a machine resumes
///  makes a tree a live command holds read as abandoned (`claim_time.rs`).
///  A tree no renewal named is judged by its own modification time as before,
///  which is the tree the service drew and no command took yet,
///  and the tree that a release before this reading drew.
///  A tree whose age cannot be told,
///  or one dated in the future,
///  is never old enough:
///  a wrong clock must not delete a live tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nothingHolds = (tree, now) => { const renewed = renewedAt(tree); return renewed ? nothingHoldsTheReading(renewed, ClaimTime.read()) : age(tree, now) > TWO_HOURS; };
/// ```
pub(super) fn nothing_holds(
    drawn: &Path,
    now: SystemTime,
) -> bool {
    // The reading the renewal wrote is the clock this tree is judged by, whatever the wall clock says.
    if let Some(renewed) = renewed_at(drawn) {
        return nothing_holds_the_reading(&renewed, &ClaimTime::read());
    }
    let Ok(metadata) = std::fs::symlink_metadata(drawn) else {
        return false;
    };
    let Ok(modified) = metadata.modified() else {
        return false;
    };
    let Ok(age) = now.duration_since(modified) else {
        return false;
    };
    return age > nothing_holds_after();
}
