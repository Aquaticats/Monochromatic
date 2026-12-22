//! What:
//!  The unmount turn once the clone's slot is claimed.
//! Why:
//!  The slot claim and the answer that releases it stay in the unmount arm,
//!  and the turn itself reads and moves here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = answerUnmountUnderTheClaim(context, verified, request, properties);
//! ```

use super::sweep_unmount_request_may_be_answered::refuse_unless_the_request_may_be_answered;
use super::sweep_unmount_under_the_claim_end_record::{canonical_slot_for_the_answer, end_the_slot_record_after_unmount};
use super::sweep_unmount_under_the_claim_turn_slot_record_state::{
    previous_done_and_still_mounted,
    the_clone_is_mounted_nowhere,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_clone_check::VerifiedClone;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_turn_context_and_outcome::{
    CloneOutcome,
    SweepContext,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::caller_property::the_force_word_a_clone_carries;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holders_before_the_first_mount_call::ThePreflightTheUnmountTurnMakes;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::{
    CloneFolderIdentity,
    LookAgainAtSlotRequest,
    SlotIdentityStore,
    StoreRefusal,
    look_again_at_the_slot,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::MountIntent;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::slot_walk_calls::LiveSlotWalk;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_identity::StagedFolderIdentity;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_recovery::recover_a_staged_unmount;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls::LiveStagingCalls;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_checks::ExpectedMount;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn::unmount_the_clone;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_answers::UnmountOutcome;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_request::UnmountRequest;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_home_and_cache::{
    open_cache,
    passwd_home_of,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_record::{
    USER_CACHE_PIN_PATH,
    UserCachePin,
    read_pin,
};
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// The unmount turn once this clone's slot is claimed,
/// so two handlers cannot act on one clone.
pub(super) fn answer_unmount_under_the_claim(
    context: &SweepContext<'_>,
    verified: &VerifiedClone,
    request: &MountIntent,
    properties: &monochromatic_zfs_request_to_openzfs_kernel_device::NvList,
) -> CloneOutcome {
    let store: SlotIdentityStore = match SlotIdentityStore::open_under_root_control(context.store) {
        Ok(store) => store,
        Err(refusal) => {
            return crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_unmount_answers::refuse_an_unmount(
                context,
                verified,
                request,
                "slot-identity",
                refusal.message(),
            );
        }
    };
    let canonical_slot_for_the_answer =
        canonical_slot_for_the_answer(context, verified.slot.as_str());
    let recorded: CloneFolderIdentity = match store.slot(verified.slot.as_str()) {
        Ok(recorded) => recorded,
        Err(StoreRefusal::NoSlotRecord {
            ..
        }) => {
            let (previous_done, still_mounted): (bool, bool) = previous_done_and_still_mounted(
                context,
                verified,
                canonical_slot_for_the_answer.as_path(),
            );
            if previous_done && !still_mounted {
                let preflight: ThePreflightTheUnmountTurnMakes<'static> =
                    ThePreflightTheUnmountTurnMakes::live();
                let at: crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_preflight::TheSlotTheBindIsAbout<'_> =
                    crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_preflight::TheSlotTheBindIsAbout {
                        slot_path: canonical_slot_for_the_answer.as_path(),
                        dataset: verified.dataset,
                        dataset_name: verified.dataset_name.as_str(),
                        nonce: &request.nonce,
                        forced: false,
                        mount_id: 0,
                    };
                let _filed = preflight.file_the_scan_for_the_request(&at);
                return crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_unmount_answers::answer_the_unmount(
                    context,
                    verified,
                    request,
                    UnmountOutcome::Unmounted {
                        mount_id: 0,
                        slot: canonical_slot_for_the_answer,
                        bind_gone: true,
                    },
                );
            }
            return crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_unmount_answers::refuse_an_unmount(
                context,
                verified,
                request,
                "slot-identity",
                format!(
                    "no slot identity record stands for `{}`; a previous unmount's done receipt {} and the host table {} a mount of the clone. Ways forward: check the slot record and the clone's mount state, then retry",
                    verified.slot,
                    if previous_done { "stands" } else { "does not stand" },
                    if still_mounted { "still lists" } else { "does not list" }
                ),
            );
        }
        Err(refusal) => {
            return crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_unmount_answers::refuse_an_unmount(
                context,
                verified,
                request,
                "slot-identity",
                refusal.message(),
            );
        }
    };
    if let Some(refused) = refuse_unless_the_request_may_be_answered(context, verified, request) {
        return refused;
    }
    let owner_uid = match std::fs::metadata(context.checkout) {
        Ok(facts) => facts.uid(),
        Err(error) => {
            return crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_unmount_answers::refuse_an_unmount(
                context,
                verified,
                request,
                "account-home",
                format!("the checkout's owner could not be read: {error}"),
            );
        }
    };
    let home = match passwd_home_of(owner_uid) {
        Ok(home) => home,
        Err(refusal) => {
            return crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_unmount_answers::refuse_an_unmount(
                context,
                verified,
                request,
                "account-home",
                refusal.message(),
            );
        }
    };
    let cache = match open_cache(home.as_path()) {
        Ok(cache) => cache,
        Err(refusal) => {
            return crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_unmount_answers::refuse_an_unmount(
                context,
                verified,
                request,
                "user-cache",
                refusal.message(),
            );
        }
    };
    let pin: UserCachePin = match read_pin(Path::new(USER_CACHE_PIN_PATH)) {
        Ok(pin) => pin,
        Err(refusal) => {
            return crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_unmount_answers::refuse_an_unmount(
                context,
                verified,
                request,
                "user-cache-pin",
                refusal.message(),
            );
        }
    };
    let canonical_slot = context
        .checkout
        .join(".claude/worktrees")
        .join(verified.slot.as_str());
    let calls = LiveStagingCalls;
    let cache_path = home.join(".cache");
    let recovery = recover_a_staged_unmount(
        &crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_recovery_outcome::StagedSweep {
            cache: &cache,
            cache_path: cache_path.as_path(),
            guid: verified.dataset,
            boot: context.boot,
            pin: &pin,
            calls: &calls,
        },
        canonical_slot.as_path(),
        0,
    );
    match recovery {
        crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_recovery_outcome::RecoveryOutcome::Finished {
            mount_id,
        } => {
            // What: the holder scan of this request is filed beside the receipt, without letting its answer refuse.
            // Why:  a finished staged unmount is answered done as on main; the wrapper checks the root scan under this
            //  request's nonce before every delete, so the scan is still filed for it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const preflight = ThePreflightTheUnmountTurnMakes.live();
            // preflight.fileTheScanForTheRequest({ ...at });
            // return answerTheUnmount(..., Unmounted);
            // ```
            let preflight: ThePreflightTheUnmountTurnMakes<'static> =
                ThePreflightTheUnmountTurnMakes::live();
            let at: crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_preflight::TheSlotTheBindIsAbout<'_> =
                crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_preflight::TheSlotTheBindIsAbout {
                    slot_path: canonical_slot.as_path(),
                    dataset: verified.dataset,
                    dataset_name: verified.dataset_name.as_str(),
                    nonce: &request.nonce,
                    forced: false,
                    mount_id,
                };
            let _filed = preflight.file_the_scan_for_the_request(&at);
            return crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_unmount_answers::answer_the_unmount(
                context,
                verified,
                request,
                UnmountOutcome::Unmounted {
                    mount_id,
                    slot: canonical_slot.clone(),
                    bind_gone: true,
                },
            );
        }
        crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_recovery_outcome::RecoveryOutcome::BindRemoved
        | crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_recovery_outcome::RecoveryOutcome::NotStaged => {}
        crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_unmount_recovery_outcome::RecoveryOutcome::Refused {
            step,
            said,
        } => {
            return crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_unmount_answers::refuse_an_unmount(
                context,
                verified,
                request,
                step.as_str(),
                said,
            );
        }
    }
    // What: a clone no row of the mount table names,
    //  at a slot nothing is mounted on,
    //  is answered as unmounted without a mount call.
    // Why:  the unmount this request asks for has already happened,
    //  and looking for the clone at its slot would refuse a removal that has nothing left to unmount (issue 7217).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (mountedNowhere(verified.datasetName, slot)) { fileTheScan(); answer(unmounted); endTheSlotRecord(); return answered; }
    // ```
    if the_clone_is_mounted_nowhere(verified.dataset_name.as_str(), canonical_slot.as_path()) {
        let preflight: ThePreflightTheUnmountTurnMakes<'static> =
            ThePreflightTheUnmountTurnMakes::live();
        let at: crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_preflight::TheSlotTheBindIsAbout<'_> =
            crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_preflight::TheSlotTheBindIsAbout {
                slot_path: canonical_slot.as_path(),
                dataset: verified.dataset,
                dataset_name: verified.dataset_name.as_str(),
                nonce: &request.nonce,
                forced: false,
                mount_id: 0,
            };
        let _filed = preflight.file_the_scan_for_the_request(&at);
        let answered: CloneOutcome = crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_unmount_answers::answer_the_unmount(
            context,
            verified,
            request,
            UnmountOutcome::Unmounted {
                mount_id: 0,
                slot: canonical_slot.clone(),
                bind_gone: true,
            },
        );
        end_the_slot_record_after_unmount(context, verified, &store);
        return answered;
    }
    let fresh = match look_again_at_the_slot(&LookAgainAtSlotRequest {
        checkout: context.checkout,
        slot: verified.slot.as_str(),
    }) {
        Ok(fresh) => fresh,
        Err(refusal) => {
            return crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_unmount_answers::refuse_an_unmount(
                context,
                verified,
                request,
                "look-again",
                refusal.message(),
            );
        }
    };
    let expected = ExpectedMount {
        mount_id: fresh.mount_id,
        parent_mount_id: fresh.parent_mount_id,
        device: fresh.slot_identity.device,
        inode: fresh.slot_identity.inode,
        canonical_slot: canonical_slot.clone(),
        source: verified.dataset_name.clone(),
        guid: verified.dataset,
    };
    let slot_identity: StagedFolderIdentity = StagedFolderIdentity::from_clone_folder(&recorded);
    let guids = crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_unmount_answers::HandlerDatasetGuids {
        reader: context.reader,
    };
    let walk = LiveSlotWalk;
    // What: the force word the clone's own force property carries, read under the slot's claim this arm already holds.
    // Why:  the word is what turns the same request into a forced one, and the read of it is made under the claim so no
    //       other sweep can change the clone's property between it and the turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const force: RequestNonce | undefined = theForceWordACloneCarries(properties, verified.datasetName);
    // ```
    let force: Option<RequestNonce> =
        the_force_word_a_clone_carries(Some(properties), verified.dataset_name.as_str());
    // What: the read every removal makes over every holder namespace before the turn's first mount call.
    // Why:  the owner answered on 2026-12-07 that root scans at every removal, so the arm is handed whether or not the
    //       clone carries this request's force word, and the read decides what the count makes of the holders it saw.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const preflight = ThePreflightTheUnmountTurnMakes.live();
    // ```
    let preflight: ThePreflightTheUnmountTurnMakes<'static> =
        ThePreflightTheUnmountTurnMakes::live();
    let turn = UnmountRequest {
        checkout: context.checkout,
        slot: verified.slot.as_str(),
        nonce: &request.nonce,
        expected: &expected,
        slot_identity: &slot_identity,
        pin: &pin,
        cache: &cache,
        cache_path: cache_path.as_path(),
        boot: context.boot,
        calls: &calls,
        walk: &walk,
        guids: &guids,
        force: force.as_ref(),
        preflight: Some(&preflight),
    };
    let outcome: UnmountOutcome = unmount_the_clone(&turn);
    let unmounted: bool = outcome.unmounted();
    let answered: CloneOutcome = crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_unmount_answers::answer_the_unmount(context, verified, request, outcome);
    if unmounted {
        end_the_slot_record_after_unmount(context, verified, &store);
    }
    return answered;
}
