//! What:
//!  The proof's reads of the clone itself:
//!  the clone's live identity,
//!  the absence proof's arms,
//!  and the dataset GUID the pool reported.
//! Why:
//!  A name the pool answers with another GUID is another object,
//!  and a name the pool does not answer is the head-gone state rather than a clone,
//!  so the proof refuses both before any claim is taken
//!  (`doc/planning/cli-git-zfs-cancelled-or-interrupted-removal-and-cancel-command-design.md`,
//!  its "The proof" section).
//!  These reads sit beside the records' own reads so a reader of either need not read both
//!  (rule `MXL`).
//!  Nothing here writes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const identity = liveIdentity(input, recorded);
//! const refusal = theCloneAbsenceArm(input, recorded, reason);
//! ```

use super::the_proof_inputs::TheRecordsProof;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_refusal::CancelRefusal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::RecordedBinding;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_clones_absence::{
    CloneAbsence,
    the_clone_absence,
};

/// What:
///  The clone's live identity,
///  proved to be the recorded GUID or refused with the reason.
/// Why:
///  A name the pool answers with another GUID is another object,
///  and a name the pool does not answer is the head-gone state rather than a clone.
///
/// # Errors
/// The identity that differs,
/// or the clone that is gone,
/// renamed or unreadable.
pub(crate) fn live_identity(
    input: &TheRecordsProof<'_>,
    recorded: &RecordedBinding,
) -> Result<monochromatic_zfs_request_to_openzfs_kernel_device::DatasetIdentity, CancelRefusal> {
    let identity = match input.reads.identity(recorded.clone_dataset.as_str()) {
        Ok(identity) => identity,
        Err(reason) => return Err(the_clone_absence_arm(input, recorded, &reason)),
    };
    let live_clone_guid: DatasetGuid = match dataset_guid_of(identity.stats.dds_guid) {
        Ok(guid) => guid,
        Err(said) => {
            return Err(CancelRefusal::TheCloneDoesNotAnswer {
                dataset: recorded.clone_dataset.clone(),
                reason: said,
            });
        }
    };
    if live_clone_guid != recorded.clone_guid {
        return Err(CancelRefusal::TheCloneIsNotTheRecordedOne {
            field: "cloneGuid",
            recorded: recorded.clone_guid.file_name(),
            live: live_clone_guid.file_name(),
        });
    }
    return Ok(identity);
}

/// The head-gone arm:
/// the clone's name does not answer,
/// so the absence proof decides whether the head is gone,
/// whether the name holds another object,
/// or whether the pool could not be read.
pub(super) fn the_clone_absence_arm(
    input: &TheRecordsProof<'_>,
    recorded: &RecordedBinding,
    reason: &str,
) -> CancelRefusal {
    return match the_clone_absence(
        input.absence,
        recorded.clone_dataset.as_str(),
        recorded.clone_guid,
    ) {
        Ok(CloneAbsence::Gone) => CancelRefusal::TheHeadIsGone {
            slot: String::from(input.slot),
            dataset: recorded.clone_dataset.clone(),
            guid: recorded.clone_guid.file_name(),
            said: format!(
                "no child of its pinned parent carries GUID `{}` either",
                recorded.clone_guid.file_name()
            ),
        },
        Ok(CloneAbsence::There {
            name,
            guid,
        }) => CancelRefusal::TheCloneIsNotTheRecordedOne {
            field: "cloneGuid",
            recorded: recorded.clone_guid.file_name(),
            live: format!("{} under `{name}`", guid.file_name()),
        },
        Ok(CloneAbsence::Reused {
            guid,
        }) => CancelRefusal::TheCloneIsNotTheRecordedOne {
            field: "cloneGuid",
            recorded: recorded.clone_guid.file_name(),
            live: guid.file_name(),
        },
        Err(stop) => CancelRefusal::TheCloneDoesNotAnswer {
            dataset: recorded.clone_dataset.clone(),
            reason: format!("{reason}; the absence proof answered {}", stop.message()),
        },
    };
}

/// One dataset GUID the pool reported,
/// or the refusal a GUID 0 owes.
pub(super) fn dataset_guid_of(guid: u64) -> Result<DatasetGuid, String> {
    if guid == 0 {
        return Err(String::from(
            "the pool reported GUID 0, and no live object has that identity",
        ));
    }
    return match DatasetGuid::parse(guid.to_string().as_str()) {
        Ok(parsed) => Ok(parsed),
        Err(_) => Err(String::from("the pool's GUID is not canonical")),
    };
}
