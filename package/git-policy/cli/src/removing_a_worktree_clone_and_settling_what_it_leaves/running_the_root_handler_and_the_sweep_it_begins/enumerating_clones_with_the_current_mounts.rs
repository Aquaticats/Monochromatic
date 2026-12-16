//! What:
//!  One pass through the configured clone parent after the checkout and pool have passed their checks.
//! Why:
//!  An attaching sweep can answer a second trigger in this process.
//!  A mount made during the first pass must be visible to the second,
//!  and a readiness pass must use the same mount and slot checks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const results = enumerateClones(configuration, store, boot, reader);
//! ```

use super::sweep_run::{
    SweepRun,
    sweep,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::per_slot_root_claim::SlotClaimDirectory;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::ZfsDatasetReader;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_first_attach::LiveFirstAttach;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_standing_mounts::LiveStandingMounts;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_turn_context_and_outcome::SweepContext;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::ReceiptsFolder;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_configuration::SweepConfiguration;
use std::path::Path;

/// What:
///  Take a new view of the standing mounts and enumerate the clone datasets once.
/// Why:
///  The reader owns a device descriptor across passes.
///  The mount table and every per-slot decision belong to this pass alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = sweep({ configuration, store, boot, reader, standing: readMounts() });
/// ```
pub(super) fn enumerate_clones(
    configuration: &SweepConfiguration,
    store: &Path,
    boot: &str,
    reader: &ZfsDatasetReader,
) -> SweepRun {
    let receipts: ReceiptsFolder = ReceiptsFolder::live();
    let claims: SlotClaimDirectory = SlotClaimDirectory::live();
    let clock = || {
        return crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso();
    };
    let standing: LiveStandingMounts = LiveStandingMounts::read();
    // The step asks this same reader when the walk stops at a slot that already stands on this clone's own mount, so one
    // copy of the kernel's table answers both the answer before the walk and the answer at it.
    let attach: crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_attach_step::RealAttachStep<
        '_,
        crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_attach_step_calls::RealRollbackCalls,
        crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_attach_step_calls::RealCloneMountCall,
    > = crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_attach_step::RealAttachStep::release(&standing);
    let first_attach: LiveFirstAttach = LiveFirstAttach::live();
    let context: SweepContext<'_> = SweepContext {
        parent_dataset: configuration.parent_dataset.as_str(),
        checkout: configuration.checkout.as_path(),
        checkout_dataset: configuration.checkout_dataset.as_str(),
        store,
        claims: &claims,
        receipts: &receipts,
        boot,
        time: &clock,
        reader,
        attach: &attach,
        first_attach: &first_attach,
        standing: &standing,
    };
    return sweep(&context);
}
