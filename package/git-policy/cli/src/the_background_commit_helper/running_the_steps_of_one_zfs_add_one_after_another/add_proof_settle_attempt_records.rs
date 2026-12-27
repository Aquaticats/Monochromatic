//! What:
//!  The records of one proof retry settle:
//!  clearing this attempt's clone fields and destroying what it made after its clone is gone,
//!  ending at `registered` with every record of the attempt removed,
//!  and giving the add new names beside a clone set aside for the commit service.
//! Why:
//!  Both a running retry settle and a later add that resumes one stopped between its writes finish the same tail,
//!  and the clone fields go before the phase that drops them;
//!  the next attempt takes a new capture,
//!  snapshot and clone,
//!  and none of them may read what was recorded for the clone set aside.
//!  The settle marker goes last,
//!  so a kill in between is finished by the next add.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! returnTheSlotToRegistered(steps, record);
//! startOverBesideTheSetAsideClone(steps, record);
//! ```

use super::add_proof_compare_clone_removal_cleanup::destroy_the_adds_origin_snapshot;
use super::add_proof_kept_path::remove_kept_path;
use super::add_proof_objects::remove_a_record;
use super::add_proof_retry::remove_settle_marker;
use super::add_proof_set_the_refused_clone_aside::give_the_add_new_names;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
    write_the_record,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::remove_capture;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    clone_inventory_name,
    origin_inventory_name,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;

/// What:
///  Clear this attempt's clone fields and destroy what it made after its clone is gone,
///  ending at `registered` with every record of the attempt removed.
/// Why:
///  Both a running retry settle and a later add that resumes one stopped between its writes finish this same tail,
///  and the clone fields go before the phase that drops them.
///
/// # Errors
/// The clone inventory cannot be removed,
/// the origin snapshot cannot be destroyed,
/// or a record cannot be written or removed.
pub(super) fn return_the_slot_to_registered(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<(), StepRefusal> {
    // What: a record that still names its clone moves to `snapshotted` with the clone fields cleared.
    // Why:  the parser refuses `registered` while origin fields stand and `settling` without a clone GUID,
    //  so this write is the valid step between destroying the clone and destroying the snapshot.
    let clone_fields_stand: bool = record.clone_guid.is_some()
        && matches!(
            record.phase,
            Phase::Mounted | Phase::Cloned | Phase::Settling | Phase::Snapshotted
        );
    if clone_fields_stand {
        record.phase = Phase::Snapshotted;
        record.settle_reason = None;
        record.clone_guid = None;
        record.clone_createtxg = None;
        write_the_record(steps, record)?;
        // What: a control's stop between the two writes kills the add here.
        // Why:  the next add meets `snapshotted` without clone fields and finishes this tail.
        steps.stops.after("retry-clone-forgotten");
    }
    remove_a_record(
        steps.home_path,
        clone_inventory_name(steps.route.slot.as_str()).as_str(),
    )?;
    destroy_the_adds_origin_snapshot(steps.device, record).map_err(StepRefusal::refused)?;
    // What: the origin snapshot fields go with the phase that no longer names a snapshot.
    // Why:  a `registered` record carrying origin fields is one the parser refuses.
    if record.phase != Phase::Registered || record.origin_snapshot_guid.is_some() {
        record.phase = Phase::Registered;
        record.settle_reason = None;
        record.origin_snapshot_guid = None;
        record.origin_snapshot_createtxg = None;
        record.origin_dataset = None;
        record.origin_dataset_guid = None;
        write_the_record(steps, record)?;
    }
    remove_a_record(
        steps.home_path,
        origin_inventory_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_capture(steps.home_path, steps.route.slot.as_str());
    remove_kept_path(steps.home_path, steps.route.slot.as_str());
    crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::remove_lists_for_slot(steps.home_path, steps.route.slot.as_str());
    remove_settle_marker(steps.home_path, steps.route.slot.as_str())
        .map_err(StepRefusal::refused)?;
    return Ok(());
}

/// What:
///  Take away this attempt's own records and give the add new names,
///  leaving the set-aside clone,
///  its origin snapshot and its records to the commit service.
/// Why:
///  The next attempt takes a new capture,
///  snapshot and clone,
///  and none of them may read what was recorded for the clone set aside.
///  The settle marker goes last,
///  so a kill in between is finished by the next add.
///
/// # Errors
/// A record cannot be removed or written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startOverBesideTheSetAsideClone(steps: Steps, record: BindingRecord): void
/// ```
pub(super) fn start_over_beside_the_set_aside_clone(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<(), StepRefusal> {
    // `as_str` lends the slot's name.
    let slot: &str = steps.route.slot.as_str();
    remove_a_record(steps.home_path, clone_inventory_name(slot).as_str())?;
    remove_a_record(steps.home_path, origin_inventory_name(slot).as_str())?;
    remove_capture(steps.home_path, slot);
    remove_kept_path(steps.home_path, slot);
    crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::remove_lists_for_slot(steps.home_path, slot);
    // `map_err` turns a refusal's text into the step's refusal.
    give_the_add_new_names(slot, record).map_err(StepRefusal::refused)?;
    write_the_record(steps, record)?;
    remove_settle_marker(steps.home_path, slot).map_err(StepRefusal::refused)?;
    return Ok(());
}
