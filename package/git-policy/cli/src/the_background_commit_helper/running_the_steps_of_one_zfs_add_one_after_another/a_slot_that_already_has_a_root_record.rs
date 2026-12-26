//! What:
//!  The name and identity checks before a ZFS add can request a mount.
//! Why:
//!  Removing a managed worktree can remove the folder and leave its root-owned identity.
//!  A new folder cannot claim that identity.
//!  Checking while holding the slot claim keeps an interrupted add on its own resume path and lets an
//!  unused slot take the same fallback as a source the fill cannot restore.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (!binding && cannotAttach(slot)) { proveUnused(slot); return decline(slot); }
//! ```

use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::clone_slot_walk_to_the_parent::hold_the_worktrees_parent;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::slot_identity_store::{SLOT_IDENTITY_STORE_PATH, SlotIdentityStore};
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::slot_identity_store_refusals::StoreRefusal;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_decline::Decline;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_gate::RouteFacts;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_plan_stop::refuse_while_a_plan_stands;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::StepRefusal;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::DatasetReader;
/// The handler's own parser checks both the component and the complete dataset name.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_clone_check::slot_of;
/// A name refusal explains the rejected character without suggesting a key change.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_clone_refusals::CloneRefusal;
use std::path::Path;
/// Import the question whether a dataset is a clone an add gave up.
/// What:
///  `is_a_given_up_clone` asks the records the commit service works from.
/// Why:
///  Such a clone at the slot's usual name does not occupy the slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isAGivenUpClone } from './given_up_clone_records';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::is_a_given_up_clone;

/// What:
///  What prevents the handler from accepting a new folder under this name.
/// Why:
///  Only an absent slot record under the recorded parent makes this the handler's first observation.
///  No add can repair an identity mismatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// compareParent(store.parent(), holdParent(checkout)); return store.has(slot);
/// ```
fn why_a_new_folder_cannot_be_recorded(
    checkout: &Path,
    slot: &str,
    opened: Result<SlotIdentityStore, StoreRefusal>,
) -> Option<String> {
    let store = match opened {
        Ok(store) => store,
        Err(error) => return Some(error.message()),
    };
    let recorded = match store.parent() {
        Ok(identity) => identity,
        Err(error) => return Some(error.message()),
    };
    let held = match hold_the_worktrees_parent(checkout) {
        Ok(parent) => parent,
        Err(error) => return Some(error.message()),
    };
    if let Some(field) = recorded.differences_after_mount(&held.identity).first() {
        return Some(format!(
            "the worktrees directory {} differs from its root record in {}. Inspect the directory and its record with `git monochromatic-git-policy-cli doctor` before another managed add",
            held.canonical.display(),
            field.name()
        ));
    }
    return match store.slot(slot) {
        Err(StoreRefusal::NoSlotRecord {
            ..
        }) => None,
        Err(error) => Some(error.message()),
        Ok(_) => Some(format!(
            "the root record {} already names a folder for this slot. A new folder cannot replace its identity. Choose a new worktree name for a ZFS clone",
            store.path().join(slot).display()
        )),
    };
}

/// What:
///  Check the name the mount handler will derive before making or resuming a clone.
/// Why:
///  OpenZFS accepts names the handler cannot mount.
///  Only a fresh add at an unused destination can switch to ordinary Git.
///  A binding still owns its slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reason = checkMountName(dataset) ?? (bound ? undefined : checkNewFolder());
/// if (reason && bound) throw keepRegistration(reason);
/// if (reason) return fallbackOnlyIfVacant(reason);
/// ```
pub(super) fn check_the_slot_before_add(
    route: &RouteFacts,
    device: &dyn DatasetReader,
    bound: bool,
) -> Result<Option<Decline>, StepRefusal> {
    // Use the same parent and dataset that will be sent to the pool.
    let dataset = route.clone_dataset();
    // The sweep's full error includes advice about an existing dataset. Only its name rule applies here.
    if let Err(refusal) = slot_of(&dataset, &route.container_dataset) {
        // Keep unexpected layout failures out of the ordinary fallback.
        let CloneRefusal::SlotName {
            reason,
            ..
        } = refusal
        else {
            return Err(StepRefusal::refused(refusal.message()));
        };
        // Give the caller the actual name and the restriction that prevented the mount.
        let message = format!(
            "the handler cannot mount `{}` because {reason}. For a ZFS clone try a fresh name such as `topic-2`",
            route.slot
        );
        if bound {
            // The earlier add may have created a locked registration and a clone that never mounted.
            return Err(StepRefusal::refused(format!(
                "{message}. This path already has a binding. Leave it in place and inspect `git worktree list` and `git monochromatic-git-policy-cli doctor` from the main checkout before recovery"
            )));
        }
        // Preserve the ordinary path's plan, folder and dataset checks under the claim.
        return the_fallback_for_an_unused_slot(route, device, message);
    }
    if bound {
        // An existing managed add resumes through its own identity checks.
        return Ok(None);
    }
    let store = SlotIdentityStore::open_under_root_control(Path::new(SLOT_IDENTITY_STORE_PATH));
    let Some(reason) =
        why_a_new_folder_cannot_be_recorded(route.source_root.as_path(), &route.slot, store)
    else {
        return Ok(None);
    };
    return the_fallback_for_an_unused_slot(route, device, reason);
}

/// What:
///  The fallback only after proving the name is unoccupied.
/// Why:
///  A removal plan may be the only surviving evidence of a bound clone.
///  Check it again under the claim before leaving the add to ordinary Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// refuseIfPlanned(route); checkPathAndPool(route); return decline(reason);
/// ```
pub(super) fn the_fallback_for_an_unused_slot(
    route: &RouteFacts,
    device: &dyn DatasetReader,
    reason: String,
) -> Result<Option<Decline>, StepRefusal> {
    refuse_while_a_plan_stands(route, device)?;
    let destination = route.destination.as_path();
    match std::fs::symlink_metadata(destination) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Ok(_) => {
            return Err(StepRefusal::refused(format!(
                "{} is occupied ({reason}). Inspect the existing worktree with `git worktree list` before adding at that path",
                destination.display()
            )));
        }
        Err(error) => {
            return Err(StepRefusal::refused(format!(
                "{} cannot be checked for an existing worktree ({error}). {reason}. Check access to its parent before adding there",
                destination.display()
            )));
        }
    }
    let dataset: String = route.clone_dataset();
    match device.identity(&dataset) {
        Err(failure) if failure.errno == Some(libc::ENOENT) => {}
        // A clone an add set aside keeps its name until the commit service removes it, and belongs to no slot.
        Ok(_) if is_a_given_up_clone(route.common_dir.as_path(), &dataset) => {}
        Ok(_) => {
            return Err(StepRefusal::refused(format!(
                "the clone dataset `{dataset}` still exists ({reason}). Inspect the clone and its registration before adding there"
            )));
        }
        Err(failure) => {
            return Err(StepRefusal::refused(format!(
                "the clone dataset `{dataset}` could not be checked ({failure}). {reason}. Check the pool and the worktree registration before adding there"
            )));
        }
    }
    return Ok(Some(Decline::a_new_folder_the_handler_cannot_record(
        reason,
    )));
}

/// The same walk and record reads on disposable worktrees.
#[cfg(test)]
#[path = "a_slot_that_already_has_a_root_record_tests.rs"]
mod tests;
