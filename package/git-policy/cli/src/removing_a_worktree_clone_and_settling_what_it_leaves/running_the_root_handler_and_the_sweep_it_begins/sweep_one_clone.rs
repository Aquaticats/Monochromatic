//! What:
//!  One clone's whole turn of the sweep:
//!  read what the dataset says,
//!  verify it,
//!  read its durable intent,
//!  take the slot's claim,
//!  read the clone again under the claim,
//!  recognise a mount of this clone that already stands at the slot,
//!  claim this boot's first attach,
//!  record the slot's first observation,
//!  attach,
//!  record the first attach's outcome,
//!  answer the request with its receipt (the attach's answer before the release,
//!  a standing mount's after it),
//!  release the claim,
//!  and read the intent once more.
//! Why:
//!  The order is the design's:
//!  the checks,
//!  then the intent,
//!  then the claim under which the desired state and identities are rechecked,
//!  then the attach,
//!  and one receipt per clone
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Requests,
//! results and ordering",
//!  which says "Recheck desired state and identities under a per-slot root claim";
//!  `doc/planning/cli-git-zfs-slot-identity-store-per-slot-files-design.md`,
//!  "The sweep plan step 8").
//!  A malformed intent is refused before any filesystem operation on its behalf,
//!  an inherited intent authorizes nothing,
//!  and a slot another sweep holds is left to that sweep rather than queued.
//!  A refusal files no receipt,
//!  except an unavailable key's,
//!  which files a `refused` receipt naming that step so the waiting command learns of it at once
//!  (`doc/decision/cli-git-zfs-step-8-sweep-choices.md`,
//!  "Receipts for refusals"),
//!  and a slot folder holding other contents,
//!  which files a `refused` receipt naming the `slot-entries` step so the waiting nudge stops.
//!  The holder reads the intent again after it releases the claim,
//!  so a request that arrived while it held the slot is acted on in a second turn rather than lost
//!  (the same decision,
//!  "A slot whose claim is held").
//!  A clone whose durable intent is `mount` keeps that intent after it attached,
//!  so the ordinary sweep is one over a clone already mounted at its slot:
//!  that mount is recognised as this clone's own and the `done` receipt is kept,
//!  instead of the walk refusing the slot and a `refused` receipt overwriting it.
//!  Where that read answers nothing and the walk later stops at the slot,
//!  the attach step asks the same proof and answers the mount it finds,
//!  so a mount this clone already holds at its slot is answered `done` under the request's nonce rather than refused.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = sweepOneClone(context, listed.name, listed.identity);
//! ```

use monochromatic_zfs_request_to_openzfs_kernel_device::DatasetIdentity;

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_attach_answer::answer_the_attach;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_clone_check::{
    VerifiedClone,
    verify,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::{
    CloneObjectFacts,
    facts_of,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_intent_read_again::{
    reread_under_the_claim,
    the_intent_changed,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_one_clone_answers::{
    answer_the_standing_mount,
    record_the_first_attach,
    the_first_attach_outcome,
    the_first_attach_refusal,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_refused_clone_answers::refused_by_the_checks;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_slot_first_observation::ensure_the_slot_record;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_refused_clone_answers::refuse_a_request_with_a_receipt;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_attach_step_answers::SLOT_ENTRIES_STEP;
use super::sweep_unmount_under_the_claim::answer_unmount;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::{
    debug,
    warn,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_start_probe::first_attach_record::FirstAttachClaim;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::LookAgainAtSlotRequest;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_attach_step_answers::{
    AttachRequest,
    AttachStepOutcome,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    IntentReading,
    MountIntent,
    MountOperation,
    read_intent,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_slot_and_owed_properties::is_destruction_owed;
/// Module tag for diagnostics.
const TAG: &str = "sweepOneClone";
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_turn_context_and_outcome::CloneOutcome;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_turn_context_and_outcome::INTENT_STEP;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_turn_context_and_outcome::SweepContext;

/// What:
///  Use the listing's first observation of this clone,
///  or read it if only a name was supplied,
///  verify it,
///  and answer what its intent asked for.
/// Why:
///  One function is the whole turn so the order cannot differ between the
///  sweep a boot runs and the sweep a ZED event starts,
///  and the holder reads the intent again after it releases the claim at most once,
///  so a change made during the turn is acted on and a change made during the
///  second turn waits for the next trigger rather than looping here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = sweepOneClone(context, name, listedIdentity);
/// ```
pub fn sweep_one_clone(
    context: &SweepContext<'_>,
    name: &str,
    listed_identity: Option<DatasetIdentity>,
) -> CloneOutcome {
    return sweep_one_clone_once(context, name, listed_identity, true);
}

/// The turn itself,
/// with the one re-read after the claim's release allowed or not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = sweepOneCloneOnce(context, name, listedIdentity, mayReadAgain);
/// ```
fn sweep_one_clone_once(
    context: &SweepContext<'_>,
    name: &str,
    listed_identity: Option<DatasetIdentity>,
    may_read_again: bool,
) -> CloneOutcome {
    // Listing a child already obtained its statistics and properties. Only this first
    // observation can use them. The claim checks and any second turn read the pool anew.
    let observation: Result<DatasetIdentity, crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::ReadFailure> = match listed_identity {
        Some(identity) => Ok(identity),
        None => context.reader.identity(name),
    };
    let facts: CloneObjectFacts = match observation {
        Ok(identity) => facts_of(name, &identity),
        Err(reason) => {
            warn(
                TAG,
                format!("`{name}` could not be read: {reason}").as_str(),
            );
            return CloneOutcome::Refused {
                name: String::from(name),
                slot: None,
                step: String::from("read"),
                said: reason.message(),
            };
        }
    };
    let verified: VerifiedClone =
        match verify(&facts, context.parent_dataset, context.checkout_dataset) {
            Ok(verified) => verified,
            Err(refusal) => return refused_by_the_checks(context, name, &facts, &refusal),
        };
    // What: the clone's own origin snapshot mount request is answered before the old
    //  desired-state intent is read, so a new account half's request is handled while an
    //  older account half's clone still follows exactly its old path.
    // Why: the snapshot request and the clone mount intent are independent properties.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const snapshotLine = answerOriginSnapshotRequest(facts, verified, context);
    // ```
    // What: the snapshot request is answered under the slot's claim, the same root SlotClaimDirectory the reconcile takes.
    // Why:  a boot pass and an event pass run this sweep and the reconcile under this one claim, so they never answer
    //  one request at once; no second claim is needed.
    {
        let answer_claim = context.claims.claim(verified.slot.as_str()).ok();
        if answer_claim.is_some() {
            match crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_answers::answer_origin_snapshot_request(
                &crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_places::OriginSnapshotMountPlaces::live(),
                &crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_calls::LiveOriginSnapshotMountCalls,
                &facts,
                &verified,
                context.reader,
                context.checkout,
                context.checkout_dataset,
                context.boot,
                &(context.time)(),
            ) {
                Ok(Some(line)) => debug(TAG, line.as_str()),
                Ok(None) => {}
                Err(said) => {
                    warn(TAG, said.as_str());
                    // What: the reason is also sent to the journal as an entry.
                    // Why:  ZED redirects this program's standard error to /dev/null, so a warning alone never reaches the journal a person reads.
                    let _sent: bool =
                        crate::waits_logs_names_and_checksums_used_everywhere::keeping_a_line_the_wrapper_printed_in_the_journal::client_journal::record_entry(
                            crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_words_of_one_entry::Priority::Warning,
                            said.as_str(),
                            &[],
                        );
                }
            }
        }
        drop(answer_claim);
    }
    if is_destruction_owed(Some(&facts.properties), name) {
        return CloneOutcome::NothingAsked {
            name: String::from(name),
            slot: verified.slot,
            why: String::from("the clone's destruction is owed, so the sweep leaves it unmounted"),
        };
    }
    let request: MountIntent = match read_intent(Some(&facts.properties), name) {
        IntentReading::Absent => {
            return CloneOutcome::NothingAsked {
                name: String::from(name),
                slot: verified.slot,
                why: String::from("no local mount intent"),
            };
        }
        IntentReading::Inherited {
            from,
        } => {
            return CloneOutcome::NothingAsked {
                name: String::from(name),
                slot: verified.slot,
                why: format!("the mount intent is inherited from {from}"),
            };
        }
        IntentReading::Refused(refusal) => {
            return CloneOutcome::Refused {
                name: String::from(name),
                slot: Some(verified.slot),
                step: String::from(INTENT_STEP),
                said: refusal.message(),
            };
        }
        IntentReading::Request(request) => request,
    };
    if request.operation == MountOperation::Unmount {
        return answer_unmount(context, &verified, &request, &facts.properties);
    }
    return mount_the_clone(context, name, &verified, &request, may_read_again);
}

/// What:
///  Take the claim,
///  read the clone again under it,
///  recognise a mount of this clone that already stands at the slot,
///  claim this boot's first attach,
///  record the slot's first observation,
///  attach,
///  record the outcome,
///  and release.
/// Why:
///  The claim is what lets parallel sweeps work without acting on the same mount twice,
///  and the desired state and the identities are rechecked under it so a sweep
///  that waited attaches nothing an intent changed in the meantime asked it not to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = mountTheClone(context, name, verified, request, mayReadAgain);
/// ```
fn mount_the_clone(
    context: &SweepContext<'_>,
    name: &str,
    verified: &VerifiedClone,
    request: &MountIntent,
    may_read_again: bool,
) -> CloneOutcome {
    let claim = match context.claims.claim(verified.slot.as_str()) {
        Ok(claim) => claim,
        Err(refusal) => {
            return CloneOutcome::Held {
                name: String::from(name),
                slot: verified.slot.clone(),
                said: refusal.message(),
            };
        }
    };
    let under_the_claim: (VerifiedClone, MountIntent) = match reread_under_the_claim(context, name)
    {
        Ok(reread) => reread,
        Err(outcome) => {
            claim.release();
            return turn_again_after_the_release(context, name, request, outcome, may_read_again);
        }
    };
    if under_the_claim.0.dataset != verified.dataset
        || under_the_claim.1.nonce != request.nonce
        || under_the_claim.1.operation != request.operation
    {
        claim.release();
        let after_the_release: &str = if may_read_again {
            "and the intent is read again after the claim is released"
        } else {
            "and the next trigger reads it again, because this turn has already read it once more"
        };
        let said: String = format!(
            "the clone `{name}` was read as GUID {} asking `{}` under nonce {} before this sweep took slot `{}`, and under the claim it reads as GUID {} asking `{}` under nonce {}. Nothing was attached on the first reading, {after_the_release}",
            verified.dataset.file_name(),
            request.operation.word(),
            request.nonce.as_str(),
            verified.slot,
            under_the_claim.0.dataset.file_name(),
            under_the_claim.1.operation.word(),
            under_the_claim.1.nonce.as_str()
        );
        warn(TAG, said.as_str());
        let refused: CloneOutcome = CloneOutcome::Refused {
            name: String::from(name),
            slot: Some(verified.slot.clone()),
            step: String::from(INTENT_STEP),
            said,
        };
        return turn_again_after_the_release(context, name, request, refused, may_read_again);
    }
    if let Some(mount) = context.standing.standing_mount_of(
        &LookAgainAtSlotRequest {
            checkout: context.checkout,
            slot: verified.slot.as_str(),
        },
        verified.dataset_name.as_str(),
    ) {
        claim.release();
        let answered: CloneOutcome = answer_the_standing_mount(context, verified, request, mount);
        return turn_again_after_the_release(context, name, request, answered, may_read_again);
    }
    // This boot's first attach is claimed after the key check that the re-read ran and before the walk that opens the
    // slot, which is the order the start-probe design states; a sweep that finds this clone already mounted above has
    // claimed nothing, because it attached nothing.
    let first_attach: Option<FirstAttachClaim> = context.first_attach.claim();
    if let Err(refusal) = ensure_the_slot_record(context, verified) {
        claim.release();
        record_the_first_attach(
            context,
            first_attach,
            &the_first_attach_refusal(verified, refusal.step, None),
        );
        let refused: CloneOutcome = if refusal.step == SLOT_ENTRIES_STEP {
            refuse_a_request_with_a_receipt(context, verified, request, refusal.step, refusal.said)
        } else {
            CloneOutcome::Refused {
                name: verified.dataset_name.clone(),
                slot: Some(verified.slot.clone()),
                step: String::from(refusal.step),
                said: refusal.said,
            }
        };
        return turn_again_after_the_release(context, name, request, refused, may_read_again);
    }
    let outcome: AttachStepOutcome = context.attach.attach(&AttachRequest {
        checkout: context.checkout,
        slot: verified.slot.as_str(),
        clone: name,
        store: context.store,
    });
    record_the_first_attach(
        context,
        first_attach,
        &the_first_attach_outcome(verified, &outcome),
    );
    // The answer is filed before the intent is read once more, so a mount this turn made is answered under the nonce it
    // was made for even when a request arrived meanwhile.
    let answered: CloneOutcome = answer_the_attach(context, verified, request, outcome);
    claim.release();
    return turn_again_after_the_release(context, name, request, answered, may_read_again);
}

/// What:
///  Turn once more after every release of a claim this turn took,
///  when the intent changed while the claim was held.
/// Why:
///  The project decided the holder reads the intent again after it releases the claim,
///  so a request that arrived during a sweep is acted on rather than left to a trigger that may not come.
///  The same rule holds wherever the turn releases a claim it took,
///  not only after an attach:
///  a standing mount,
///  a changed reading under the claim and a refused re-read all release it.
///  One turn may re-read,
///  so a request that keeps changing cannot make the sweep loop.
///  A turn whose own answer is a failure keeps that answer,
///  because a retained mount must reach the run's failure count rather than be replaced by the second turn's refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = turnAgainAfterTheRelease(context, name, request, answered, mayReadAgain);
/// ```
fn turn_again_after_the_release(
    context: &SweepContext<'_>,
    name: &str,
    request: &MountIntent,
    answered: CloneOutcome,
    may_read_again: bool,
) -> CloneOutcome {
    if !may_read_again || !the_intent_changed(context, name, request) {
        return answered;
    }
    debug(TAG, format!("the intent of `{name}` changed while the slot was claimed, so the sweep turns once more").as_str());
    let second: CloneOutcome = sweep_one_clone_once(context, name, None, false);
    if matches!(answered, CloneOutcome::Failed { .. }) {
        return answered;
    }
    return second;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "sweep_one_clone_tests.rs"]
mod tests;
