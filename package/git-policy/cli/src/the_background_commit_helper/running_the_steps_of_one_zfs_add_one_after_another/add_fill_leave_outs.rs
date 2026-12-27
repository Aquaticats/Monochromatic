//! What:
//!  The fill's leave-outs:
//!  the trash the clone's own content is set aside in,
//!  the record of what it holds,
//!  and the trash a resumed add finds.
//! Why:
//!  The clone carries files the caller's checkout holds and the new worktree must not,
//!  and each one goes into the trash rather than being removed,
//!  so a kill
//!  after the leave-out leaves a record of what was set aside
//!  (`doc/planning/cli-git-zfs-dirty-main-restore-on-rung-1-design.md`,
//!  "The restore",
//!  step 5).
//!  A resumed add finds the trash its own earlier run made and reuses it instead of leaving a second one,
//!  and keeps the kept list its earlier run wrote before the first move instead of following or replacing it.
//!  `add_fill.rs` runs the fill in order and would go over the file-size limit carrying these,
//!  and the trash's own words are the wrapper's trash module's,
//!  so this file is the leave-out and its record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const manifest = leaveOutTheClone(input); // the snapshot's own trash
//! const found = theExistingTrash(cloneRoot); // one trash, or none
//! ```

use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_fill_input_and_result::FillInput;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_snapshot_placeholders::remove_snapshot_placeholders;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_snapshot_placeholders_hand_over::HandOver;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_trash::{
    prune_snapshot_beside_destination,
    prune_snapshot_for_a_zfs_add,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_trash_shared::{
    Pruned,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::{
    SnapshotIdentity,
    leave_out_list_file_name,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_types::SinceAskingBegan;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_list_notes::ZfsLeaveOutRoute;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_outs_live_pool::LiveEarlierListPool;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::{
    TrashManifest,
    is_trash_name,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_own_manifest;
use std::path::{
    Path,
    PathBuf,
};

/// Whether this add follows an earlier kept list or writes a new one.
/// Why:
///  A resumed add whose own list already stands finds its clone already pruned,
///  so what it would walk there is shorter than the list written before the first move;
///  it takes the no-list branch and keeps that complete list.
///  A resumed add killed before its list was written still follows or writes one.
pub(crate) fn list_route_is_used(
    resumed_with_its_own_list: bool,
    has_origin_identity: bool,
) -> bool {
    return !resumed_with_its_own_list && has_origin_identity;
}

/// The trash the leave-out makes for the clone,
/// written so a kill after it leaves a record of what it set aside.
/// A resumed add takes the no-list branch,
/// because the clone is already pruned
/// and the list written before its first move is the complete one to keep.
pub(super) fn leave_out_the_clone(
    input: &FillInput<'_>,
    resumed: bool,
) -> Result<Option<TrashManifest>, String> {
    // What:     `route_values` is the snapshot identity only while this is not a resumed add.
    // Why:      A resumed add walks its own already-pruned clone and must neither follow nor overwrite the earlier list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const routeValues = listRouteIsUsed(resumed, hasOriginIdentity)
    //   ? [input.originSnapshotGuid, input.originSnapshotCreatetxg]
    //   : undefined;
    // ```
    let has_origin_identity: bool =
        input.origin_snapshot_guid.is_some() && input.origin_snapshot_createtxg.is_some();
    // What:     `own_list_stands` says whether this slot's list for this snapshot is already on disk.
    // Why:      A kill before that list was written leaves no complete list to keep,
    // so the resumed add still follows an earlier list or walks and writes its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownListStands = ids && exists(join(home, listFileName(slot, identity)));
    // ```
    let own_list_stands: bool = match (input.origin_snapshot_guid, input.origin_snapshot_createtxg)
    {
        (Some(guid), Some(creation_txg)) => {
            let own_identity: SnapshotIdentity = SnapshotIdentity {
                guid: guid.value(),
                creation_txg,
            };
            input
                .home
                .join(leave_out_list_file_name(input.slot, own_identity))
                .is_file()
        }
        _ => false,
    };
    let route_values: Option<(
        crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid,
        u64,
    )> = if list_route_is_used(resumed && own_list_stands, has_origin_identity) {
        match (input.origin_snapshot_guid, input.origin_snapshot_createtxg) {
            (Some(guid), Some(creation_txg)) => Some((guid, creation_txg)),
            _ => None,
        }
    } else {
        None
    };
    let pruned: Pruned = match route_values {
        Some((guid, creation_txg)) => {
            let origin_identity: SnapshotIdentity = SnapshotIdentity {
                guid: guid.value(),
                creation_txg,
            };
            let mut clock: SinceAskingBegan = SinceAskingBegan(std::time::Instant::now());
            let mut pool =
                LiveEarlierListPool::new(input.device, input.home, input.checkout_dataset);
            let mut route: ZfsLeaveOutRoute<'_> = ZfsLeaveOutRoute {
                home: input.home,
                slot: input.slot,
                origin_snapshot: input.origin_snapshot,
                origin_identity,
                pool: &mut pool,
                clock: &mut clock,
                stops: Some(input.stops),
            };
            prune_snapshot_for_a_zfs_add(
                input.clone_root,
                input.source,
                input.plan.destination.as_path(),
                &mut route,
            )?
        }
        None => {
            if !resumed {
                debug(
                    "worktreeLeaveOutsFollowAList",
                    "the record names no origin snapshot GUID and transaction group, so the leave-out list is not written",
                );
            }
            prune_snapshot_beside_destination(
                input.clone_root,
                input.source,
                input.plan.destination.as_path(),
            )?
        }
    };
    let mut hand_over: HandOver = HandOver::starting(pruned.trash);
    let root: std::fs::File = match open_root(input.clone_root) {
        Ok(root) => root,
        Err(error) => {
            return Err(format!(
                "the clone root {} cannot be opened without a link ({error})",
                input.clone_root.display()
            ));
        }
    };
    remove_snapshot_placeholders(&root, input.source, input.plan, &mut hand_over)?;
    let finished: Option<TrashManifest> = hand_over.finish();
    let manifest: Option<TrashManifest> = a_clones_trash(finished);
    if let Some(written) = manifest.as_ref() {
        worktree_trash_own_manifest::write(input.clone_root, written)?;
    }
    return Ok(manifest);
}

/// What:
///  Mark a clone's leave-out trash as kept until its worktree is removed.
/// Why:
///  A ZFS clone's trash shares its blocks with the source snapshot,
///  so removing its set-aside directories or its copied Git administration frees nothing;
///  the whole trash stays until the worktree goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kept = markKept(manifest); // manifest && { ...manifest, kept: true }
/// ```
pub(super) fn a_clones_trash(manifest: Option<TrashManifest>) -> Option<TrashManifest> {
    let mut kept = manifest?;
    kept.kept = true;
    return Some(kept);
}

/// The trash an earlier run of this add left,
/// when one stands.
pub(super) fn the_existing_trash(clone_root: &Path) -> Result<Option<TrashManifest>, String> {
    let parent: PathBuf = clone_root.join(TRASH_PARENT);
    let listing: std::fs::ReadDir = match std::fs::read_dir(parent.as_path()) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "the trash place {} cannot be listed ({error})",
                parent.display()
            ));
        }
    };
    let mut found: Vec<TrashManifest> = Vec::new();
    for listed in listing {
        let entry: std::fs::DirEntry = match listed {
            Ok(entry) => entry,
            Err(error) => {
                return Err(format!(
                    "the trash place {} cannot be listed ({error})",
                    parent.display()
                ));
            }
        };
        let Some(name) = entry.file_name().to_str().map(String::from) else {
            continue;
        };
        if !is_trash_name(name.as_str()) {
            continue;
        }
        let Some(manifest) = worktree_trash_own_manifest::read(clone_root, name.as_str()) else {
            return Err(format!(
                "the trash {name} under {} holds no record this add wrote, so nothing proves what it is; Ways forward: inspect it and remove it if it is not the add's",
                parent.display()
            ));
        };
        found.push(manifest);
    }
    return match found.len() {
        0 => Ok(None),
        1 => Ok(Some(found.remove(0))),
        _several => Err(format!(
            "the clone at {} holds more than one trash, and one add leaves one; Ways forward: inspect them and remove the ones this add did not make",
            clone_root.display()
        )),
    };
}

/// The trash a filled clone holds,
/// for the resume that finds the exchange already done.
pub fn the_trash_of_a_filled_clone(clone_root: &Path) -> Result<Option<TrashManifest>, String> {
    return the_existing_trash(clone_root);
}
