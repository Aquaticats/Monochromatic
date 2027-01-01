//! What:
//!  The owed plan whose slot folder is already gone.
//! Why:
//!  An owed removal removes the worktree folder and Git's entry at once and keeps its plan keyed by the clone's GUID,
//!  so the cancel command still finds the plan and says plainly that this removal cannot be cancelled.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const refusal = owedPlanAtASlotWithoutItsFolder(commonDir, slot, slotPath);
//! ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_refusal::CancelRefusal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_an_existing_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The owed plan whose slot folder is already gone,
///  so a removal that removed the folder and the binding still tells its caller it cannot be cancelled.
/// Why:
///  An owed removal goes at once and leaves only the plan keyed by its clone's GUID,
///  and the cancel command still has to say plainly that this removal cannot be cancelled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = owedPlanAtASlotWithoutItsFolder(commonDir, slot, slotPath);
/// ```
pub(crate) fn an_owed_plan_at_a_slot_without_its_folder(
    common_dir: &Path,
    slot: &str,
    slot_path: &Path,
) -> Option<CancelRefusal> {
    let folder: PathBuf = plans_folder(common_dir);
    let entries = std::fs::read_dir(folder.as_path()).ok()?;
    for entry in entries.flatten() {
        let name: std::ffi::OsString = entry.file_name();
        let Some(text) = name.to_str() else {
            continue;
        };
        let Ok(guid) = DatasetGuid::parse(text) else {
            continue;
        };
        let Ok(Some(plan)) = read_an_existing_plan(common_dir, guid) else {
            continue;
        };
        if plan.head != HeadWord::Owed || plan.facts.target != slot_path {
            continue;
        }
        return Some(CancelRefusal::AnOwedRemovalCannotBeCancelled {
            slot: String::from(slot),
            clone: plan.facts.clone_dataset.clone(),
            path: folder.join(text),
        });
    }
    return None;
}
