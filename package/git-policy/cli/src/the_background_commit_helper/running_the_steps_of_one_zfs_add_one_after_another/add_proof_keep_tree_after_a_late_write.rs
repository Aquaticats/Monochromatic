//! What:
//!  Turning a change found by the clone's write watch after its unmount into a kept tree:
//!  mounting the clone again at its slot,
//!  recording the changed path for the next command,
//!  and answering the kept-tree sentence.
//! Why:
//!  The watch's check runs after the unmount so nobody can write through the slot,
//!  and a change found there must leave the clone mounted again as every other kept tree is.
//!  The remount is a trait so a host control can answer it without a pool,
//!  and the release hands in the slot mount a normal add uses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! keepTheTreeIfWrittenAfterTheComparison(watch, slot, cloneRoot, record, home, remount);
//! ```
use super::add_proof_kept_path::{
    KeptPathFact,
    publish_kept_path,
};
use super::add_proof_origin_tree_walk::entry_of_path;
use super::add_proof_tree::the_tree_is_kept_line;
use super::add_proof_unmounted_clone::mount_the_clone_at_its_slot;
use super::add_proof_writes_after_the_comparison::{
    LateChange,
    WritesAfterTheComparison,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::Steps;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use std::path::Path;

/// What:
///  A way to mount the clone again at its slot after the late check found a change.
/// Why:
///  The kept tree must be mounted where it was,
///  and a host control answers the remount without a ZFS pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface RemountsTheClone { mountAgain(): void }
/// ```
pub(crate) trait RemountsTheClone {
    /// Mount the clone again at its slot.
    fn mount_again(&self) -> Result<(), String>;
}

/// What:
///  The release's remount through the existing slot mount request.
/// Why:
///  The clone was unmounted through the handler,
///  so mounting it again uses the same slot property and mount request a normal add uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MountTheCloneAtItsSlot implements RemountsTheClone { device; record; slot; slotPath; }
/// ```
pub(crate) struct MountTheCloneAtItsSlot<'a> {
    /// The opened pool device.
    pub(crate) device: &'a OpenedDevice,
    /// The add's binding record.
    pub(crate) record: &'a BindingRecord,
    /// The slot name.
    pub(crate) slot: &'a str,
    /// The slot path.
    pub(crate) slot_path: &'a Path,
}

impl RemountsTheClone for MountTheCloneAtItsSlot<'_> {
    fn mount_again(&self) -> Result<(), String> {
        return mount_the_clone_at_its_slot(
            self.device,
            self.record,
            self.slot,
            self.slot_path,
        );
    }
}

/// What:
///  Keep the tree when a change arrived after the comparison began,
///  mount it again at its slot,
///  and name the path or the reason in the kept-tree sentence.
/// Why:
///  The clone is unmounted before this check so no writer can reach it through its slot,
///  and a change found here must leave the clone mounted again as the other kept trees are.
///  The changed path is recorded in the kept-path record so later commands keep the tree without another comparison.
///
/// # Errors
/// A change is found,
/// or the write watch cannot be read;
/// either way the answer is the kept-tree sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepTheTreeIfWrittenAfterTheComparison(watch, slot, cloneRoot, record, home, remount): void;
/// ```
pub(crate) fn keep_the_tree_if_written_after_the_comparison(
    watch: Option<WritesAfterTheComparison>,
    slot: &str,
    clone_root: &Path,
    record: &BindingRecord,
    home: &Path,
    remount: &dyn RemountsTheClone,
) -> Result<(), String> {
    let Some(armed) = watch else {
        return Ok(());
    };
    let change: LateChange = match armed.what_changed_since_it_was_armed() {
        Ok(None) => return Ok(()),
        Ok(Some(found)) => found,
        Err(reason) => LateChange {
            path: None,
            why: format!("the write watch could not be read after the unmount ({reason})"),
        },
    };
    let mut why: String = change.why;
    match remount.mount_again() {
        Ok(()) => {
            if let Some(path) = change.path.as_deref() {
                // The changed path is kept in the record as it stands after the remount,
                // so the next command can keep this tree by checking that one path.
                if let Ok(found) = entry_of_path(clone_root, path) {
                    let facts: Option<Vec<u8>> = match found {
                        Some(entry) => Some(entry.facts),
                        None => None,
                    };
                    let fact: KeptPathFact = KeptPathFact {
                        path: path.to_vec(),
                        facts,
                    };
                    let _published: Result<(), String> =
                        publish_kept_path(home, slot, &record.nonce, &fact);
                }
            }
        }
        Err(error) => {
            why.push_str(
                format!("; the clone could not be mounted again at its slot ({error})").as_str(),
            );
        }
    }
    return Err(the_tree_is_kept_line(
        slot,
        clone_root,
        record.clone_dataset.as_str(),
        record.origin_snapshot.as_str(),
        why.as_str(),
    ));
}

/// What:
///  The late check over one route's steps and binding record,
///  mounting the clone again at the route's own slot.
/// Why:
///  The retry settle and the fallback make the same check from their steps,
///  and one named call keeps both within the file line limit and names the mount once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepTheTreeIfWrittenAfterTheComparisonAtSlot(watch, steps, record): void;
/// ```
pub(crate) fn keep_the_tree_if_written_after_the_comparison_at_slot(
    watch: Option<WritesAfterTheComparison>,
    steps: &Steps<'_>,
    record: &BindingRecord,
) -> Result<(), String> {
    let remount: MountTheCloneAtItsSlot<'_> = MountTheCloneAtItsSlot {
        device: steps.device,
        record,
        slot: steps.route.slot.as_str(),
        slot_path: steps.route.destination.as_path(),
    };
    return keep_the_tree_if_written_after_the_comparison(
        watch,
        steps.route.slot.as_str(),
        steps.route.destination.as_path(),
        record,
        steps.home_path,
        &remount,
    );
}
