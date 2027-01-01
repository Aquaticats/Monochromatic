//! What:
//!  Settling the unfinished add of one slot under that slot's claim:
//!  finish its exchange,
//!  or roll it back,
//!  and answer which.
//! Why:
//!  A command inside the worktree,
//!  a typed removal and the commit service's try all settle an add,
//!  and one function that takes the claim,
//!  reads the record again and gives the claim back keeps them from doing it differently.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const line = await settleOne(meeting, insideSlot, addDestination, removalDestination, realGit, overlay);
//! ```

use super::add_proof_kept_path::remove_kept_path;
use super::add_proof_retry::remove_settle_marker;
use super::add_proof_unmounted_clone::the_record_names_an_unmounted_clone as note_an_unmounted_clone;
use super::add_route_claim::take_the_claim;
use super::unfinished_add_finish::{
    fill_is_ready_to_exchange,
    finish_the_unfinished_add,
};
use super::unfinished_add_recovery_result::RecoveryEnd;
use super::unfinished_add_recovery_slots::{
    Meeting,
    a_typed_add_or_removal_names_this_slot,
    inside_this_slot,
};
use super::unfinished_add_rollback::roll_back_the_unfinished_add;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::remove_capture;
/// Import the question whether a removal asked this try to let go.
/// What:
///  `give_way_if_asked` answers a refusal when it did.
/// Why:
///  A try that took the claim after a removal asked gives it back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { giveWayIfAsked } from './unfinished_add_attempt_record';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::{
    GAVE_WAY,
    SERVICE_STOPPED,
    give_way_if_asked,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::{
    RecordRefusalAtTheFile,
    read_binding,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    home_folder,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// Settle one meeting under its slot's claim.
pub(super) fn settle_one(
    meeting: &Meeting<'_>,
    inside_slot: Option<&Path>,
    add_destination: Option<&Path>,
    removal_destination: Option<&Path>,
    real_git: &Path,
    overlay: &[(OsString, OsString)],
    service_stops: Option<&crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::Stops>,
) -> Result<Option<String>, String> {
    let settled: Option<RecoveryEnd> = settle_one_end(
        meeting,
        inside_slot,
        add_destination,
        removal_destination,
        real_git,
        overlay,
        service_stops,
    )?;
    return match settled {
        Some(end) => Ok(Some(end.line(meeting.slot))),
        None => Ok(None),
    };
}

/// Settle one meeting under its slot's claim and answer which ending it made.
pub(super) fn settle_one_end(
    meeting: &Meeting<'_>,
    inside_slot: Option<&Path>,
    add_destination: Option<&Path>,
    removal_destination: Option<&Path>,
    real_git: &Path,
    overlay: &[(OsString, OsString)],
    service_stops: Option<&crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::Stops>,
) -> Result<Option<RecoveryEnd>, String> {
    let slot_path: PathBuf = match meeting.record.slot_path() {
        Some(path) => path,
        None => {
            return Err(String::from(
                "the record names no slot path, so nothing settles it",
            ));
        }
    };
    // The add continues its recorded request through the route's own resume, and the removal route clears the slot
    //  and prints what it removed.
    if a_typed_add_or_removal_names_this_slot(
        meeting.record,
        [add_destination, removal_destination],
    ) {
        return Ok(None);
    }
    let inside_this_slot: bool = inside_this_slot(slot_path.as_path(), inside_slot);
    let home_path: PathBuf = home_folder(meeting.common_dir);
    let mut claim = match take_the_claim(home_path.as_path(), meeting.slot) {
        Ok(claim) => claim,
        Err(refusal) => {
            if inside_this_slot {
                return Err(format!(
                    "the slot `{}` is held by another running add ({}) and its folder may hold the clone's copied Git administration, so this command did not run there",
                    meeting.slot, refusal.message
                ));
            }
            return Ok(None);
        }
    };
    let mut record: BindingRecord = match read_binding(home_path.as_path(), meeting.slot) {
        Ok(record) => record,
        Err(RecordRefusalAtTheFile::Missing) => {
            let _released: Result<(), _> = claim.release();
            return Ok(None);
        }
        Err(refusal) => {
            let _released: Result<(), _> = claim.release();
            if inside_this_slot {
                return Err(format!(
                    "the record of the slot `{}` cannot be read ({}) and its folder may hold the clone's copied Git administration, so this command did not run there",
                    meeting.slot,
                    refusal.message(&home_path.join(binding_name(meeting.slot)))
                ));
            }
            return Ok(None);
        }
    };
    if !matches!(
        record.phase,
        Phase::Snapshotted | Phase::Cloned | Phase::Mounted
    ) {
        let _released: Result<(), _> = claim.release();
        return Ok(None);
    }
    // The phase follows the clone out of its slot before a stop can hand the claim to an add,
    // so the add resumes from the phase the record names.
    if let Err(reason) =
        note_an_unmounted_clone(meeting.common_dir, &home_path, meeting.slot, &mut record)
    {
        let _released: Result<(), _> = claim.release();
        return Err(reason);
    }
    let stops: crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::Stops =
        match service_stops {
            Some(given) => given.clone(),
            None => match crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::Stops::from_environment() {
                Ok(stops) => stops,
                Err(reason) => {
                    let _released: Result<(), _> = claim.release();
                    return Err(reason);
                }
            },
        };
    if let Err(word) = stops.hold("cloned-recorded") {
        let _released: Result<(), _> = claim.release();
        return Err(word);
    }
    // A command that asked while this try took the claim gets it at once.
    if let Err(word) = give_way_if_asked() {
        let _released: Result<(), _> = claim.release();
        return Err(word);
    }
    let settled: Result<RecoveryEnd, String> = if fill_is_ready_to_exchange(&record) {
        match finish_the_unfinished_add(
            meeting.common_dir,
            home_path.as_path(),
            meeting.slot,
            &record,
            real_git,
            overlay,
        ) {
            Ok(()) => Ok(RecoveryEnd::FinishedTheExchange),
            Err(reason) => Err(reason),
        }
    } else {
        match roll_back_the_unfinished_add(
            meeting.common_dir,
            home_path.as_path(),
            &record,
            &mut claim,
        ) {
            Ok(()) => Ok(RecoveryEnd::RolledBack),
            Err(reason) => Err(reason),
        }
    };
    let end: RecoveryEnd = match settled {
        Ok(end) => end,
        Err(reason) => {
            let _released: Result<(), _> = claim.release();
            if reason == GAVE_WAY || reason == SERVICE_STOPPED {
                return Err(reason);
            }
            return Err(format!(
                "the unfinished ZFS add at `{}` cannot be settled ({reason})",
                meeting.slot
            ));
        }
    };
    if let Err(error) = claim.release() {
        return Err(format!(
            "the unfinished ZFS add at `{}` was settled and its claim could not be released ({error:?})",
            meeting.slot
        ));
    }
    remove_capture(home_path.as_path(), meeting.slot);
    remove_kept_path(home_path.as_path(), meeting.slot);
    let _marker: Result<(), String> = remove_settle_marker(home_path.as_path(), meeting.slot);
    return Ok(Some(end));
}
