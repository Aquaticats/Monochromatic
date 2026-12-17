//! What:
//!  The reads the removal command's proof makes,
//!  each with the refusal it owes:
//!  the slot's pointer,
//!  its binding,
//!  the plan beside them,
//!  the clone's own request,
//!  the clone's live identity,
//!  the plan's owner,
//!  the absence proof's three answers,
//!  and the two small decisions those reads need.
//! Why:
//!  The command acts only on what it can prove,
//!  and a person who typed another slot's name must not be told a removal was reversed
//!  (`doc/planning/cli-git-zfs-cancelled-or-interrupted-removal-and-cancel-command-design.md`,
//!  its "The proof" section).
//!  A damaged pointer,
//!  a missing or mismatched binding,
//!  a plan of another clone,
//!  a clone whose identity differs,
//!  a request that is no local one,
//!  a plan whose owner still runs,
//!  and a name the pool does not answer are all refused here,
//!  before any claim is taken.
//!  Nothing here writes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const recorded = readTheRecords(input);
//! const plan = readThePlan(input, recorded);
//! const intent = readTheRequest(input, recorded, plan !== undefined);
//! ```

use super::the_proof_inputs::{
    TheRecordsProof,
    WORKTREES_FOLDER,
};
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::clone_slot_git_pointer::read_the_slot_git_pointer;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::slot_name_refusal;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::{
    IntentReading,
    MountIntent,
    MountOperation,
    read_intent,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_refusal::CancelRefusal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_pointer_refusal_as_a_cancel_refusal::of_pointer;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_an_existing_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::{
    RecordedBinding,
    read_the_recorded_binding,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_clones_absence::{
    CloneAbsence,
    the_clone_absence,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::staging_record_name;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::open_folder;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The records that name one slot's clone:
///  its pointer,
///  its binding,
///  and the plan beside them.
/// Why:
///  These are the reads a caller's mistake must be refused on,
///  and the plan's owner speaks for the removal where a claim cannot.
///
/// # Errors
/// The pointer,
/// binding or plan that cannot be read or that names another object,
/// or a plan whose owner still runs.
pub(super) fn read_the_records(
    input: &TheRecordsProof<'_>
) -> Result<RecordedBinding, CancelRefusal> {
    if let Some(reason) = slot_name_refusal(input.slot) {
        return Err(CancelRefusal::NotBeingRemoved {
            slot: String::from(input.slot),
            found: format!("`{}` is not a slot name ({reason}).", input.slot),
        });
    }
    let slot_path: PathBuf = input.checkout.join(WORKTREES_FOLDER).join(input.slot);
    let folder: std::fs::File = match open_folder(slot_path.as_path()) {
        Ok(folder) => folder,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound
                && let Some(refusal) =
                    an_owed_plan_at_a_slot_without_its_folder(input, slot_path.as_path())
            {
                return Err(refusal);
            }
            return Err(CancelRefusal::ThePointerIsNotOneGitdirLine {
                slot: String::from(input.slot),
                said: format!(
                    "the slot folder {} could not be read ({error})",
                    slot_path.display()
                ),
            });
        }
    };
    read_the_slot_git_pointer(&folder, input.checkout, input.slot)
        .map_err(|refusal| return of_pointer(input.slot, &refusal))?;
    let recorded: RecordedBinding = read_the_recorded_binding(input.common_dir, input.slot)
        .map_err(|stop| return of_a_removal_stop(input.slot, &stop))?;
    if recorded.slot != input.slot {
        return Err(CancelRefusal::TheBindingIsNotThisSlots {
            slot: String::from(input.slot),
            said: format!("is filed as the slot `{}`", recorded.slot),
        });
    }
    let plan: Option<DestructionPlan> = read_the_plan(input, &recorded)?;
    if let Some(standing_plan) = &plan
        && let Some(owner) = live_plan_owner(standing_plan)
    {
        return Err(CancelRefusal::ALiveRemoval {
            owner,
        });
    }
    return Ok(recorded);
}

/// What:
///  The owed plan whose slot folder is already gone,
///  so a removal that removed the folder and the binding still tells its caller it cannot be cancelled.
/// Why:
///  An owed removal goes at once and leaves only the plan keyed by its clone's GUID,
///  and the cancel command still has to say plainly that this removal cannot be cancelled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = owedPlanAtASlotWithoutItsFolder(input, slotPath);
/// ```
fn an_owed_plan_at_a_slot_without_its_folder(
    input: &TheRecordsProof<'_>,
    slot_path: &Path,
) -> Option<CancelRefusal> {
    let folder: PathBuf = plans_folder(input.common_dir);
    let entries = std::fs::read_dir(folder.as_path()).ok()?;
    for entry in entries.flatten() {
        let name: std::ffi::OsString = entry.file_name();
        let Some(text) = name.to_str() else {
            continue;
        };
        let Ok(guid) = DatasetGuid::parse(text) else {
            continue;
        };
        let Ok(Some(plan)) = read_an_existing_plan(input.common_dir, guid) else {
            continue;
        };
        if plan.head != HeadWord::Owed || plan.facts.target != slot_path {
            continue;
        }
        return Some(CancelRefusal::AnOwedRemovalCannotBeCancelled {
            slot: String::from(input.slot),
            clone: plan.facts.clone_dataset.clone(),
            path: folder.join(text),
        });
    }
    return None;
}

/// What:
///  The plan that stands for one clone,
///  proved to name that clone.
/// Why:
///  A plan of another clone is a disagreement between two records,
///  and a plan this build cannot read may describe a destroy nobody can settle.
///
/// # Errors
/// The plan that cannot be read,
/// or one that names another clone than the binding does.
pub(crate) fn read_the_plan(
    input: &TheRecordsProof<'_>,
    recorded: &RecordedBinding,
) -> Result<Option<DestructionPlan>, CancelRefusal> {
    let plan_path: PathBuf = plans_folder(input.common_dir).join(recorded.clone_guid.file_name());
    let plan: Option<DestructionPlan> =
        read_an_existing_plan(input.common_dir, recorded.clone_guid).map_err(|refusal| {
            return CancelRefusal::ThePlanIsUnreadable {
                path: plan_path.clone(),
                said: refusal.message(plan_path.as_path()),
            };
        })?;
    let Some(standing_plan) = &plan else {
        return Ok(None);
    };
    if standing_plan.facts.clone_guid != recorded.clone_guid {
        return Err(CancelRefusal::ThePlanIsOfAnotherClone {
            path: plan_path,
            plan_guid: standing_plan.facts.clone_guid.file_name(),
            recorded_guid: recorded.clone_guid.file_name(),
        });
    }
    if standing_plan.facts.clone_dataset != recorded.clone_dataset {
        return Err(CancelRefusal::TheRecordsDisagree {
            what: String::from("the plan and the binding name different clone datasets"),
            first: standing_plan.facts.clone_dataset.clone(),
            second: recorded.clone_dataset.clone(),
        });
    }
    if standing_plan.head == HeadWord::Owed {
        return Err(CancelRefusal::AnOwedRemovalCannotBeCancelled {
            slot: String::from(input.slot),
            clone: recorded.clone_dataset.clone(),
            path: plan_path,
        });
    }
    return Ok(plan);
}

/// What:
///  The clone's own request and the at-least-one-removal-record rule.
/// Why:
///  A local `mount` request beside no plan and no staged record is a pending add and not a removal,
///  and a slot with no removal record at all is a mistyped name rather than a state.
///
/// # Errors
/// A clone that does not answer,
/// a request that is no local one,
/// or a slot with no removal record.
pub(super) fn read_the_request(
    input: &TheRecordsProof<'_>,
    recorded: &RecordedBinding,
    has_plan: bool,
) -> Result<MountIntent, CancelRefusal> {
    let identity = live_identity(input, recorded)?;
    let intent: MountIntent =
        match read_intent(Some(&identity.properties), recorded.clone_dataset.as_str()) {
            IntentReading::Request(request) => request,
            IntentReading::Absent => {
                return Err(CancelRefusal::TheIntentIsNotALocalRequest {
                    clone: recorded.clone_dataset.clone(),
                    said: String::from("no local value"),
                });
            }
            IntentReading::Inherited {
                from,
            } => {
                return Err(CancelRefusal::TheIntentIsNotALocalRequest {
                    clone: recorded.clone_dataset.clone(),
                    said: format!("an inherited value from `{from}`"),
                });
            }
            IntentReading::Refused(refusal) => {
                return Err(CancelRefusal::TheIntentIsNotALocalRequest {
                    clone: recorded.clone_dataset.clone(),
                    said: refusal.message(),
                });
            }
        };
    if !has_plan
        && intent.operation != MountOperation::Unmount
        && !staged_record_stands(input.home, recorded.clone_guid, input.slot)?
    {
        return Err(CancelRefusal::NotBeingRemoved {
            slot: String::from(input.slot),
            found: format!(
                "Its destruction plan is not there, no staged-folder record stands in the account's cache, and the clone's own property asks for `{}`.",
                intent.operation.word()
            ),
        });
    }
    return Ok(intent);
}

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
    let identity = input
        .reads
        .identity(recorded.clone_dataset.as_str())
        .map_err(|reason| return the_clone_absence_arm(input, recorded, &reason))?;
    let live_clone_guid: DatasetGuid =
        dataset_guid_of(identity.stats.dds_guid).map_err(|said| {
            return CancelRefusal::TheCloneDoesNotAnswer {
                dataset: recorded.clone_dataset.clone(),
                reason: said,
            };
        })?;
    if live_clone_guid != recorded.clone_guid {
        return Err(CancelRefusal::TheCloneIsNotTheRecordedOne {
            field: "cloneGuid",
            recorded: recorded.clone_guid.file_name(),
            live: live_clone_guid.file_name(),
        });
    }
    return Ok(identity);
}

/// What:
///  Whether the plan's owner still runs,
///  as `<pid>:<birth identity>`.
/// Why:
///  A plan whose owner runs names a removal that is running,
///  and the command refuses rather than reversing under it,
///  which is what the design's agreement of the plan's owner with the claim's means.
///  An owner this machine cannot probe is neither proved alive nor proved dead,
///  so it is reported and the command refuses.
pub(super) fn live_plan_owner(plan: &DestructionPlan) -> Option<String> {
    let owner: &str = plan.facts.owner.as_str();
    let (pid_text, birth) = owner.split_once(':')?;
    let pid: i64 = pid_text.parse().ok()?;
    return match process_birth_identity(pid) {
        Ok(None) => None,
        Ok(Some(current)) => (current == birth).then(|| return owner.to_string()),
        Err(error) => Some(format!(
            "{owner} (whether it still runs cannot be decided: {error})"
        )),
    };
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
    return DatasetGuid::parse(guid.to_string().as_str())
        .map_err(|_| return String::from("the pool's GUID is not canonical"));
}

/// A staging record can be the only evidence of an unfinished removal.
/// Only a missing name proves absence when neither the plan nor the request answers the question.
fn staged_record_stands(
    home: &Path,
    clone_guid: DatasetGuid,
    slot: &str,
) -> Result<bool, CancelRefusal> {
    let path: PathBuf = home.join(".cache").join(staging_record_name(clone_guid));
    return match std::fs::symlink_metadata(&path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(CancelRefusal::TheStagingLookupFailed {
            slot: String::from(slot),
            path,
            said: error.to_string(),
        }),
    };
}

/// One removal's stop as this command's refusal,
/// naming the slot the record belongs to.
pub(super) fn of_a_removal_stop(
    slot: &str,
    stop: &RemovalStop,
) -> CancelRefusal {
    return match stop {
        RemovalStop::NoBinding {
            reason,
            ..
        } => CancelRefusal::NoBinding {
            slot: String::from(slot),
            reason: reason.clone(),
        },
        other => CancelRefusal::TheBindingIsNotThisSlots {
            slot: String::from(slot),
            said: format!("cannot be read as this removal's ({})", other.message()),
        },
    };
}
