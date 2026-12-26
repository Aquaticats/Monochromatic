//! What:
//!  Mounting one origin snapshot for a request.
//! Why:
//!  The one act that makes the private folder,
//!  writes the record,
//!  mounts and answers stands apart from the proof and unmount.

use super::origin_snapshot_mount_request::OriginSnapshotMountRequest;
use super::sweep_clone_check::VerifiedClone;
use super::sweep_dataset_facts::CloneObjectFacts;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::CloneMountReceipt;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptMountIdentity;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use std::fs::File;
use std::path::Path;
use std::path::PathBuf;
use std::os::unix::fs::MetadataExt;
use super::origin_snapshot_mount_places::MOUNT_POINT_NAME;
use super::origin_snapshot_mount_places::ORIGIN_SNAPSHOT_MOUNT_ATTRIBUTES;
use super::origin_snapshot_mount_places::TAG;
#[cfg(feature = "test-only-switches")]
use super::origin_snapshot_mount_places::ORIGIN_SNAPSHOT_STOP_AFTER_VARIABLE;
use super::origin_snapshot_mount_places::OriginSnapshotMountPlaces;
use super::origin_snapshot_mount_record::OriginSnapshotMountRecord;
use super::origin_snapshot_mount_record::read_record;
use super::origin_snapshot_mount_record::write_record;
use super::origin_snapshot_mount_record::remove_record;
use super::origin_snapshot_mount_folders::prepare_base;
use super::origin_snapshot_mount_folders::path_on_or_below;
use super::origin_snapshot_mount_folders::make_private_folder;
use super::origin_snapshot_mount_folders::open_standing_parent;
use super::origin_snapshot_mount_calls::OriginSnapshotMountCalls;
use super::origin_snapshot_mount_proof::receipt_of;
use super::origin_snapshot_mount_proof::refuse_with_receipt;

/// Mount the snapshot for a proved mount request.
pub(super) fn mount_for_request(
    places: &OriginSnapshotMountPlaces,
    calls: &dyn OriginSnapshotMountCalls,
    request: &OriginSnapshotMountRequest,
    verified: &VerifiedClone,
    facts: &CloneObjectFacts,
    checkout: &Path,
    boot: &str,
    time: &str,
) -> Result<String, String> {
    let base: File = prepare_base(places, Some(request.account))?;
    let private: PathBuf = places.mount_path(&request.nonce);
    if path_on_or_below(private.as_path(), checkout) {
        let said: String = format!(
            "the private snapshot path {} would stand on or below the live checkout {}",
            private.display(),
            checkout.display()
        );
        return refuse_with_receipt(
            places,
            verified,
            &request.nonce,
            MountOperation::Mount,
            "private-place",
            said,
            boot,
            time,
        );
    }
    if let Some(existing) = read_record(places, verified.dataset)? {
        if existing.nonce == request.nonce {
            if let Some(mount_id) = existing.mount_id {
                let mut updated: OriginSnapshotMountRecord = existing.clone();
                updated.owner_pid = request.owner_pid;
                updated.owner_birth = request.owner_birth.clone();
                write_record(places, &updated)?;
                let mount: ReceiptMountIdentity = ReceiptMountIdentity {
                    mount_id,
                    device: 0,
                    inode: 0,
                    source: existing.source.clone(),
                    canonical_path: private.display().to_string(),
                };
                let receipt: CloneMountReceipt = receipt_of(
                    verified,
                    &request.nonce,
                    MountOperation::Mount,
                    ReceiptOutcome::Done,
                    Some(mount),
                    None,
                    None,
                    None,
                    boot,
                    time,
                );
                if let Err(error) = places.receipts.publish(&receipt) {
                    return Err(error.message());
                }
                return Ok(format!(
                    "origin snapshot `{}` already mounted at {} for `{}`",
                    facts.origin,
                    private.display(),
                    verified.dataset_name
                ));
            }
        } else {
            let said: String = format!(
                "another origin snapshot mount for `{}` stands under nonce {}, so this request does not replace it",
                verified.dataset_name,
                existing.nonce.as_str()
            );
            return refuse_with_receipt(
                places,
                verified,
                &request.nonce,
                MountOperation::Mount,
                "mount-present",
                said,
                boot,
                time,
            );
        }
    }
    let folder: File = match make_private_folder(&base, request.nonce.as_str(), request.account) {
        Ok(folder) => folder,
        Err(said) => {
            return refuse_with_receipt(
                places,
                verified,
                &request.nonce,
                MountOperation::Mount,
                "private-folder",
                said,
                boot,
                time,
            );
        }
    };
    let mut record: OriginSnapshotMountRecord = OriginSnapshotMountRecord {
        clone: verified.dataset_name.clone(),
        slot: verified.slot.clone(),
        dataset_guid: verified.dataset,
        nonce: request.nonce.clone(),
        source: facts.origin.clone(),
        snapshot_guid: request.snapshot_guid,
        snapshot_createtxg: request.snapshot_createtxg,
        account: request.account,
        owner_pid: request.owner_pid,
        owner_birth: request.owner_birth.clone(),
        mount_id: None,
    };
    write_record(places, &record)?;
    let mounted: Result<u64, String> = calls.mount(
        facts.origin.as_str(),
        &folder,
        ORIGIN_SNAPSHOT_MOUNT_ATTRIBUTES,
    );
    let mount_id: u64 = match mounted {
        Ok(id) => id,
        Err(said) => {
            // What: a mount the attach placed before its refusal is unmounted before any folder goes.
            // Why:  a failed mount call can still leave the mount standing, and removing its folder would keep the origin snapshot busy.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (mountStanding(base, folder)) await unmountItsParent();
            // if (!unmounted) return refuseWithReceipt(...); // keep folder and record for the next sweep
            // removeDir(base, nonce); removeRecord(dataset);
            // ```
            let base_id: Option<u64> = calls.mount_id(&base).ok();
            let mount_stands: bool = match calls.mount_id(&folder) {
                Ok(folder_id) => base_id != Some(folder_id),
                Err(_unreadable) => true,
            };
            let mut unmount_failed: Option<String> = None;
            if mount_stands {
                let live_id: Option<u64> = match crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_folders::open_mount_point(&folder)
                    .ok()
                    .flatten()
                {
                    Some(point) => calls.mount_id(&point).ok(),
                    None => None,
                };
                match (live_id, open_standing_parent(&base, request.nonce.as_str())) {
                    (Some(expected), Ok(Some(parent))) => {
                        if let Err((_errno, why)) =
                            calls.unmount(&parent, MOUNT_POINT_NAME, expected)
                        {
                            unmount_failed = Some(why);
                        }
                    }
                    (Some(_expected), Ok(None)) => {}
                    (Some(_expected), Err(why)) => unmount_failed = Some(why),
                    (None, _) => {
                        unmount_failed =
                            Some(String::from("the standing mount's id could not be read"))
                    }
                }
            }
            if let Some(why) = unmount_failed {
                warn(
                    TAG,
                    format!(
                        "the refused origin snapshot mount of `{}` at {} is still mounted, so its folder and record stay for the next sweep: {why}",
                        verified.dataset_name,
                        places.mount_path(&request.nonce).display()
                    )
                    .as_str(),
                );
            } else {
                let _ = calls.remove_dir(&base, request.nonce.as_str());
                let _ = remove_record(places, verified.dataset);
            }
            return refuse_with_receipt(
                places,
                verified,
                &request.nonce,
                MountOperation::Mount,
                "mount",
                said,
                boot,
                time,
            );
        }
    };
    #[cfg(feature = "test-only-switches")]
    if crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::text(ORIGIN_SNAPSHOT_STOP_AFTER_VARIABLE).as_deref() == Some("mount") {
        std::process::exit(137);
    }
    record.mount_id = Some(mount_id);
    write_record(places, &record)?;
    let folder_facts: std::fs::Metadata = match folder.metadata() {
        Ok(metadata) => metadata,
        Err(error) => {
            return Err(format!(
                "the mounted snapshot folder {} could not be read ({error})",
                private.display()
            ));
        }
    };
    let identity: ReceiptMountIdentity = ReceiptMountIdentity {
        mount_id,
        device: folder_facts.dev(),
        inode: folder_facts.ino(),
        source: facts.origin.clone(),
        canonical_path: private.display().to_string(),
    };
    let receipt: CloneMountReceipt = receipt_of(
        verified,
        &request.nonce,
        MountOperation::Mount,
        ReceiptOutcome::Done,
        Some(identity),
        None,
        None,
        None,
        boot,
        time,
    );
    if let Err(refusal) = places.receipts.publish(&receipt) {
        return Err(format!(
            "the origin snapshot mount receipt could not be filed ({})",
            refusal.message()
        ));
    }
    return Ok(format!(
        "origin snapshot `{}` mounted at {} for `{}`",
        facts.origin,
        private.display(),
        verified.dataset_name
    ));
}
