//! What:
//!  The answer to an unmount request whose clone is already unmounted.
//! Why:
//!  A removal waits for this answer before it destroys the clone,
//!  and three states reach it without a mount call:
//!  a finished unmount whose slot record is gone,
//!  a staged unmount an earlier run left,
//!  and a clone no mount table row names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function answerAnUnmountThatHasAlreadyHappened({ context, verified, request, slot, mountId }): CloneOutcome
//! ```

/// The scan of who still holds the clone,
/// which is filed for the removal that waits.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holders_before_the_first_mount_call::ThePreflightTheUnmountTurnMakes;
/// The request one sweep answers.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::MountIntent;
/// How an unmount ended.
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_answers::UnmountOutcome;
/// The clone the scan is about.
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_preflight::TheSlotTheBindIsAbout;
/// The clone the sweep has verified against the pool.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_clone_check::VerifiedClone;
/// What one sweep knows,
/// and what it answers for one clone.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_turn_context_and_outcome::{
    CloneOutcome,
    SweepContext,
};
/// The receipt an answered request leaves.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_unmount_answers::answer_the_unmount;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  File a fresh scan of the clone's holders and answer the request as unmounted,
///  naming the mount that is gone,
///  or `0` when none is known.
/// Why:
///  The removal reads the scan before it destroys the clone,
///  because another mount namespace can still hold a copy this host's table does not list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fileTheScan(slot, verified, request.nonce); return answer({ unmounted: { mountId, slot } });
/// ```
pub(super) fn answer_an_unmount_that_has_already_happened(
    context: &SweepContext<'_>,
    verified: &VerifiedClone,
    request: &MountIntent,
    slot: &Path,
    mount_id: u64,
) -> CloneOutcome {
    let preflight: ThePreflightTheUnmountTurnMakes<'static> =
        ThePreflightTheUnmountTurnMakes::live();
    let at: TheSlotTheBindIsAbout<'_> = TheSlotTheBindIsAbout {
        slot_path: slot,
        dataset: verified.dataset,
        dataset_name: verified.dataset_name.as_str(),
        nonce: &request.nonce,
        forced: false,
        mount_id,
    };
    let _filed = preflight.file_the_scan_for_the_request(&at);
    return answer_the_unmount(
        context,
        verified,
        request,
        UnmountOutcome::Unmounted {
            mount_id,
            slot: slot.to_path_buf(),
            bind_gone: true,
        },
    );
}
