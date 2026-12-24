//! What:
//!  Every proof-refused clone whose worktree is gone,
//!  settled to its end under its slot's claim,
//!  with a snapshots-made-in-the-meantime check before any destroy.
//! Why:
//!  The binding record says the clone was made and the proof refused,
//!  and the spot's folder and registration are both gone:
//!  no command runs at that spot,
//!  so only the service can finish it.
//!  Nothing is destroyed on a record's word:
//!  the clone's identity,
//!  origin and creation group are read from the pool,
//!  the add's own tree proof runs,
//!  and the clone's own snapshots are destroyed from the live listing before its head.
//!  A snapshot at or below the clone's own creation group belongs to the origin's history,
//!  so it cannot be shown to hold nothing the clone did not;
//!  the settle refuses and names it.
//!  When the proof cannot be given the clone,
//!  its snapshots and the origin snapshot stay,
//!  and one notice names what is missing and what a person can do.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ends = settleProofRefusedClonesWithTheWorktreeGone(commonDir, pool);
//! ```

use super::settling_clone_pool::{
    ListedSnapshot,
    SettlingClonePool,
    TheSettleProofRequest,
};
use super::settling_proof_refused_clone_steps::{
    SettledCloneEnd,
    leave_in_settling,
    own_snapshot_names,
    proof_refused_slots_whose_worktree_is_gone,
    remove_the_settled_records,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::whether_the_recorded_worktree_is_gone::the_worktree_is_gone;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::{
    Phase,
    SettleReason,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::read_binding;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    home_folder,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_slots_claim::{
    TheClaim,
    give_the_claim_back,
    take_the_slots_claim,
};
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_retry::read_settle_marker;
use std::path::Path;

/// Settle the clone of one binding whose worktree is gone,
/// under the slot's live claim.
fn settle_one(
    common_dir: &Path,
    home: &Path,
    slot: &str,
    pool: &dyn SettlingClonePool,
) -> Result<SettledCloneEnd, String> {
    let mut claim = match take_the_slots_claim(common_dir, slot) {
        TheClaim::Held(claim) => claim,
        TheClaim::Busy(_owner) => {
            return Ok(SettledCloneEnd::Refused {
                slot: String::from(slot),
                reason: String::from("another command holds this slot's claim"),
            });
        }
        TheClaim::Refused {
            said,
        } => {
            return Err(format!("the slot's claim could not be taken ({said})"));
        }
    };
    let result: Result<SettledCloneEnd, String> =
        settle_under_the_claim(common_dir, home, slot, pool);
    if let Err(said) = give_the_claim_back(&mut claim) {
        return Err(format!("the slot's claim could not be released ({said})"));
    }
    return result;
}

/// The proof and the destroys,
/// inside the slot's claim.
fn settle_the_proved_clone(
    common_dir: &Path,
    home: &Path,
    slot: &str,
    record: &BindingRecord,
    pool: &dyn SettlingClonePool,
    baseline: Option<&str>,
    clone_guid: DatasetGuid,
    clone_createtxg: u64,
) -> Result<SettledCloneEnd, String> {
    let request = TheSettleProofRequest {
        common_dir,
        home,
        slot,
        record,
        baseline,
    };
    if let Err(said) = pool.prove_the_clone_holds_only_the_adds_changes(request) {
        return leave_in_settling(common_dir, slot, record, said.as_str(), pool);
    }
    let listed: Vec<ListedSnapshot> = match pool.listed_snapshots(record.clone_dataset.as_str())
    {
        Ok(listed) => listed,
        Err(said) => {
            return leave_in_settling(
                common_dir,
                slot,
                record,
                format!("the clone's snapshots could not be listed ({said})").as_str(),
                pool,
            );
        }
    };
    let names: Vec<String> = match own_snapshot_names(
        record.clone_dataset.as_str(),
        clone_createtxg,
        listed,
    ) {
        Ok(names) => names,
        Err(said) => {
            return leave_in_settling(common_dir, slot, record, said.as_str(), pool);
        }
    };
    let mut destroyed_snapshots: usize = 0;
    if !names.is_empty() {
        // A completed removal destroys a clone with its own snapshots (SPEC.md),
        // and the proof answered is that the tree holds nothing of its own.
        pool.destroy_snapshots(record.pool.as_str(), names.as_slice())?;
        destroyed_snapshots = names.len();
    }
    let after = pool.clone_at_name(record.clone_dataset.as_str())?;
    match after {
        Some(live) if live.guid == clone_guid && live.createtxg == clone_createtxg => {}
        _other => {
            return Err(String::from(
                "the clone's identity changed before its destroy, so nothing else was destroyed",
            ));
        }
    }
    pool.destroy_clone(record)?;
    pool.destroy_origin_snapshot(record)?;
    remove_the_settled_records(common_dir, home, slot)?;
    if let Some(slot_path) = record.slot_path() {
        let _empty = std::fs::remove_dir(slot_path.as_path());
    }
    return Ok(SettledCloneEnd::Settled {
        slot: String::from(slot),
        snapshots: destroyed_snapshots,
    });
}

/// The settle's own steps,
/// inside the slot's claim.
fn settle_under_the_claim(
    common_dir: &Path,
    home: &Path,
    slot: &str,
    pool: &dyn SettlingClonePool,
) -> Result<SettledCloneEnd, String> {
    let record: BindingRecord = match read_binding(home, slot) {
        Ok(record) => record,
        Err(refusal) => {
            return Err(format!(
                "the binding cannot be read ({})",
                refusal.message(&home.join(binding_name(slot)))
            ));
        }
    };
    if record.phase != Phase::Settling || record.settle_reason != Some(SettleReason::Proof) {
        return Ok(SettledCloneEnd::Refused {
            slot: String::from(slot),
            reason: String::from("the binding no longer names a proof settle"),
        });
    }
    if !the_worktree_is_gone(&record) {
        return Ok(SettledCloneEnd::Refused {
            slot: String::from(slot),
            reason: String::from("the worktree still stands, so the add's own resume finishes it"),
        });
    }
    let marker = match read_settle_marker(home, slot, &record.nonce) {
        Ok(marker) => marker,
        Err(said) => {
            return leave_in_settling(common_dir, slot, &record, &said, pool);
        }
    };
    let baseline: Option<String> = match marker {
        Some(found) => found.tree,
        None => None,
    };
    let clone_createtxg: u64 = match record.clone_createtxg {
        Some(txg) => txg,
        None => {
            return leave_in_settling(
                common_dir,
                slot,
                &record,
                "the binding records no clone creation transaction group",
                pool,
            );
        }
    };
    let clone_guid = match record.clone_guid {
        Some(guid) => guid,
        None => {
            return leave_in_settling(
                common_dir,
                slot,
                &record,
                "the binding records no clone GUID",
                pool,
            );
        }
    };
    let live = match pool.clone_at_name(record.clone_dataset.as_str()) {
        Ok(found) => found,
        Err(said) => {
            return leave_in_settling(
                common_dir,
                slot,
                &record,
                format!("the clone's identity could not be read ({said})").as_str(),
                pool,
            );
        }
    };
    let Some(live_found) = live else {
        pool.destroy_origin_snapshot(&record)?;
        remove_the_settled_records(common_dir, home, slot)?;
        if let Some(slot_path) = record.slot_path() {
            let _empty = std::fs::remove_dir(slot_path.as_path());
        }
        return Ok(SettledCloneEnd::Settled {
            slot: String::from(slot),
            snapshots: 0,
        });
    };
    if live_found.guid != clone_guid
        || live_found.createtxg != clone_createtxg
        || live_found.origin != record.origin_snapshot
    {
        return leave_in_settling(
            common_dir,
            slot,
            &record,
            format!(
                "the name `{}` answers GUID {} at transaction group {} from snapshot `{}`, and the binding records GUID {} at transaction group {} from snapshot `{}`",
                record.clone_dataset,
                live_found.guid.file_name(),
                live_found.createtxg,
                live_found.origin,
                clone_guid.file_name(),
                clone_createtxg,
                record.origin_snapshot
            )
            .as_str(),
        pool,
        );
    }
    return settle_the_proved_clone(
        common_dir,
        home,
        slot,
        &record,
        pool,
        baseline.as_deref(),
        clone_guid,
        clone_createtxg,
    );
}

/// What:
///  Settle every proof-refused clone of one repository whose worktree is gone.
/// Why:
///  A repository with no clone record folder pays one failed listing and nothing else,
///  and a clone whose worktree still stands is left to the add's own resume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ends = settleProofRefusedClonesWithTheWorktreeGone(commonDir, pool);
/// ```
///
/// # Errors
/// The clone record folder cannot be listed or one slot's claim cannot be taken or released.
pub(crate) fn settle_proof_refused_clones_with_the_worktree_gone(
    common_dir: &Path,
    pool: &dyn SettlingClonePool,
) -> Result<Vec<SettledCloneEnd>, String> {
    let home = home_folder(common_dir);
    let slots: Vec<String> = proof_refused_slots_whose_worktree_is_gone(common_dir)?;
    let mut ends: Vec<SettledCloneEnd> = Vec::new();
    for slot in slots {
        // What:     `match` takes the slot's ending or its error; an error is made an ending of its own.
        // Why:      One slot's refusal is said, and every later slot is still served.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { ends.push(settleOne(slot)); } catch (reason) { ends.push({ kind: 'refused', slot, reason }); }
        // ```
        match settle_one(common_dir, home.as_path(), slot.as_str(), pool) {
            Ok(end) => ends.push(end),
            Err(reason) => ends.push(SettledCloneEnd::Refused {
                slot,
                reason,
            }),
        }
    }
    return Ok(ends);
}
