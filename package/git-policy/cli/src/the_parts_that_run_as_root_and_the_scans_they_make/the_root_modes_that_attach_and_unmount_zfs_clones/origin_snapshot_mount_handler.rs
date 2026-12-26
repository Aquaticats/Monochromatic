//! What:
//!  The root half's origin snapshot mount:
//!  its reconcile of a mount left behind and the doctor's lines.
//! Why:
//!  It reads the places,
//!  records,
//!  calls and the act that takes a mount away from the other files of this request.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! reconcileOriginSnapshotMounts();
//! origin_snapshot_mount_doctor_lines(places);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::CloneMountReceipt;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptMountIdentity;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::ReceiptOutcome;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use std::fs::File;
use std::path::PathBuf;
use super::origin_snapshot_mount_places::TAG;
use super::origin_snapshot_mount_places::OriginSnapshotMountPlaces;
use super::origin_snapshot_mount_record::OriginSnapshotMountRecord;
use super::origin_snapshot_mount_record::read_record;
use super::origin_snapshot_mount_record::write_record;
use super::origin_snapshot_mount_record::remove_record;
use super::origin_snapshot_mount_folders::prepare_base;
use super::origin_snapshot_mount_folders::open_standing_parent;
use super::origin_snapshot_mount_folders::open_mount_point;
use super::origin_snapshot_mount_folders::owner_still_runs;
use super::origin_snapshot_mount_calls::OriginSnapshotMountCalls;
use super::origin_snapshot_mount_answers::take_record_away;
use super::per_slot_root_claim::SlotClaimDirectory;
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::Phase;
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::reach_transaction_phase;

/// Reconcile records left by an add killed,
/// a handler killed or an earlier sweep before anything asks.
pub(crate) fn reconcile_origin_snapshot_mounts(
    places: &OriginSnapshotMountPlaces,
    calls: &dyn OriginSnapshotMountCalls,
    boot: &str,
    time: &str,
    claims: &SlotClaimDirectory,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let records: PathBuf = places.records();
    if !records.exists() {
        return lines;
    }
    let base: File = match prepare_base(places, None) {
        Ok(base) => base,
        Err(said) => {
            warn(TAG, said.as_str());
            return lines;
        }
    };
    let entries = match std::fs::read_dir(records.as_path()) {
        Ok(entries) => entries,
        Err(error) => {
            warn(
                TAG,
                format!(
                    "the origin snapshot mount record folder {} could not be listed ({error})",
                    records.display()
                )
                .as_str(),
            );
            return lines;
        }
    };
    let base_id: u64 = calls.mount_id(&base).unwrap_or(0);
    for entry in entries.flatten() {
        let Some(dataset) = DatasetGuid::parse(entry.file_name().to_string_lossy().as_ref()).ok()
        else {
            continue;
        };
        let record_before_claim: OriginSnapshotMountRecord = match read_record(places, dataset) {
            Ok(Some(record)) => record,
            Ok(None) => continue,
            Err(said) => {
                warn(TAG, said.as_str());
                continue;
            }
        };
        // What: one pass answers and reconciles one slot's origin snapshot under the slot's own claim.
        // Why:  a boot pass and an event pass run the same sweep under the same root SlotClaimDirectory,
        //  which the event answer takes too in sweep_one_clone; this one claim is what keeps the two passes
        //  from meeting on one request, so no second claim is written.
        let initial_slot: String = record_before_claim.slot.clone();
        if let Err(error) = reach_transaction_phase(Phase::OriginSnapshotBeforeClaim, None) {
            warn(TAG, format!("the origin snapshot record of `{}` was left for the next sweep: the before-claim marker failed: {error}", record_before_claim.clone).as_str());
            continue;
        }
        let Ok(_claim) = claims.claim(initial_slot.as_str()) else {
            continue;
        };
        let record: OriginSnapshotMountRecord = match read_record(places, dataset) {
            Ok(Some(reread)) => reread,
            Ok(None) => continue,
            Err(said) => {
                warn(TAG, said.as_str());
                continue;
            }
        };
        if record.slot != initial_slot {
            warn(TAG, format!("the origin snapshot record of `{}` changed its slot while its claim was awaited, so the sweep leaves it for the next pass", record.clone).as_str());
            drop(_claim);
            continue;
        }
        if let Err(error) = reach_transaction_phase(Phase::OriginSnapshotBeforeAct, None) {
            warn(TAG, format!("the origin snapshot record of `{}` was left for the next sweep: the before-act marker failed: {error}", record.clone).as_str());
            drop(_claim);
            continue;
        }
        let live: bool = owner_still_runs(record.owner_pid, record.owner_birth.as_str());
        if !live {
            lines.push(format!(
                "origin-snapshot-mount: the add process {} that mounted `{}` at {} no longer runs, so the sweep takes the mount away",
                record.owner_pid,
                record.source,
                places.mount_path(&record.nonce).display()
            ));
            take_record_away(places, calls, &base, &record, "its add process ended");
            continue;
        }
        if record.mount_id.is_none() {
            let parent: Option<File> = match open_standing_parent(&base, record.nonce.as_str()) {
                Ok(folder) => folder,
                Err(said) => {
                    warn(TAG, said.as_str());
                    continue;
                }
            };
            // What: only a proved absence of the mount allows the folder and record to go.
            // Why:  an unreadable mount number is not proof the mount is gone, and removing its folder while the mount stands keeps the snapshot busy.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const mounted = try { mountIdOfPoint } catch { undefined };
            // if (mounted === undefined) continue; // wait for the next sweep
            // if (mounted === 0) { removeRecord(); removeDir(); continue; }
            // ```
            let mounted_id: Option<u64> = match parent.as_ref() {
                None => Some(0),
                Some(held) => match open_mount_point(held) {
                    Ok(None) => Some(0),
                    Ok(Some(target)) => match calls.mount_id(&target) {
                        Ok(id) if id == base_id => Some(0),
                        Ok(id) => Some(id),
                        Err(said) => {
                            warn(TAG, said.as_str());
                            None
                        }
                    },
                    Err(said) => {
                        warn(TAG, said.as_str());
                        None
                    }
                },
            };
            let Some(live_mount_id) = mounted_id else {
                continue;
            };
            if live_mount_id == 0 {
                let _ = remove_record(places, dataset);
                let _ = calls.remove_dir(&base, record.nonce.as_str());
                continue;
            }
            let mut updated: OriginSnapshotMountRecord = record.clone();
            updated.mount_id = Some(live_mount_id);
            if let Err(said) = write_record(places, &updated) {
                warn(TAG, said.as_str());
                continue;
            }
            let receipt: CloneMountReceipt = CloneMountReceipt {
                dataset,
                operation: MountOperation::Mount,
                nonce: record.nonce.clone(),
                outcome: ReceiptOutcome::Done,
                mount: Some(ReceiptMountIdentity {
                    mount_id: live_mount_id,
                    device: 0,
                    inode: 0,
                    source: record.source.clone(),
                    canonical_path: places.mount_path(&record.nonce).display().to_string(),
                }),
                failed_step: None,
                errno: None,
                said: None,
                boot: String::from(boot),
                time: String::from(time),
            };
            let _ = places.receipts.publish(&receipt);
            lines.push(format!(
                "origin-snapshot-mount: the handler was killed between mounting `{}` at {} and filing its receipt; the mount stands and the receipt was filed again",
                record.source,
                places.mount_path(&record.nonce).display()
            ));
            continue;
        }
        let receipt_missing: bool = match places.receipts.read(dataset) {
            Ok(Some(filed)) => filed.nonce != record.nonce,
            _ => true,
        };
        if receipt_missing {
            let mount_id: u64 = record.mount_id.unwrap_or(0);
            let receipt: CloneMountReceipt = CloneMountReceipt {
                dataset,
                operation: MountOperation::Mount,
                nonce: record.nonce.clone(),
                outcome: ReceiptOutcome::Done,
                mount: Some(ReceiptMountIdentity {
                    mount_id,
                    device: 0,
                    inode: 0,
                    source: record.source.clone(),
                    canonical_path: places.mount_path(&record.nonce).display().to_string(),
                }),
                failed_step: None,
                errno: None,
                said: None,
                boot: String::from(boot),
                time: String::from(time),
            };
            let _ = places.receipts.publish(&receipt);
            lines.push(format!(
                "origin-snapshot-mount: the receipt for `{}` at {} was missing and was filed again",
                record.source,
                places.mount_path(&record.nonce).display()
            ));
        }
    }
    return lines;
}

/// The lines `doctor` prints for every origin snapshot mount a record names.
pub(crate) fn origin_snapshot_mount_doctor_lines(
    places: &OriginSnapshotMountPlaces
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let records: PathBuf = places.records();
    if !records.exists() {
        return lines;
    }
    let entries = match std::fs::read_dir(records.as_path()) {
        Ok(entries) => entries,
        Err(error) => {
            return vec![format!(
                "zfs: origin-snapshot-mount: unknown: the record folder {} could not be listed ({error})",
                records.display()
            )];
        }
    };
    for entry in entries.flatten() {
        let Some(dataset) = DatasetGuid::parse(entry.file_name().to_string_lossy().as_ref()).ok()
        else {
            continue;
        };
        match read_record(places, dataset) {
            Ok(Some(record)) => {
                let standing: &str = if record.mount_id.is_some() {
                    "a snapshot mount stands"
                } else {
                    "a snapshot mount was requested and not recorded as complete"
                };
                let owner: &str = if owner_still_runs(record.owner_pid, record.owner_birth.as_str())
                {
                    "its add process still runs"
                } else {
                    "its add process no longer runs and the next sweep takes the mount away"
                };
                lines.push(format!(
                    "zfs: origin-snapshot-mount: finding: mount: {standing} for `{}` at {} (snapshot `{}`, nonce {}, account {}, {owner}); the next handler sweep reconciles it, or run `git monochromatic-git-policy-cli doctor` after that sweep",
                    record.clone,
                    places.mount_path(&record.nonce).display(),
                    record.source,
                    record.nonce.as_str(),
                    record.account
                ));
            }
            Ok(None) => {}
            Err(said) => lines.push(format!("zfs: origin-snapshot-mount: unknown: {said}")),
        }
    }
    return lines;
}
