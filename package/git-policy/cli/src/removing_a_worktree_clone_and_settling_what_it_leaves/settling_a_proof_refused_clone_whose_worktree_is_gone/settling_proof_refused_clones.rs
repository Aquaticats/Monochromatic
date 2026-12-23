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

use super::settling_clone_notices::{
    forget_settling_clone_notice,
    record_settling_clone_notice,
};
use super::settling_clone_pool::{
    ListedSnapshot,
    SettlingClonePool,
    TheSettleProofRequest,
};
use super::settling_proof_refused_clone_words::settling_refused_words;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::remove_capture;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::remove_the_fill_tree;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::{
    Phase,
    SettleReason,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::read_binding;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    clone_inventory_name,
    home_folder,
    origin_inventory_name,
    record_name_of,
    RecordKind,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_slots_claim::{
    TheClaim,
    give_the_claim_back,
    take_the_slots_claim,
};
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_kept_path::remove_kept_path;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_retry::{
    read_settle_marker,
    remove_settle_marker,
};
use std::path::Path;

/// What:
///  How one settling clone's service pass ended.
/// Why:
///  A settled clone names how many own snapshots went with it,
///  a clone whose proof failed names the reason a person reads once,
///  and a refusal without a notice names a step that could not complete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SettledCloneEnd =
///   | { kind: 'settled'; slot; snapshots }
///   | { kind: 'left-in-settling'; slot; reason }
///   | { kind: 'refused'; slot; reason };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SettledCloneEnd {
    /// The clone,
    /// its own snapshots,
    /// the origin snapshot and the records are gone.
    Settled {
        /// The slot the clone belonged to.
        slot: String,
        /// How many of the clone's own snapshots were destroyed first.
        snapshots: usize,
    },
    /// The proof could not be given,
    /// so the clone stays and a notice names why.
    LeftInSettling {
        /// The slot the clone belongs to.
        slot: String,
        /// The sentence the person reads once.
        reason: String,
    },
    /// A later step refused after the proof,
    /// and the binding still stands.
    Refused {
        /// The slot the clone belongs to.
        slot: String,
        /// What refused.
        reason: String,
    },
}

/// Whether the slot folder and the Git registration are both gone.
fn the_worktree_is_gone(record: &BindingRecord) -> bool {
    let slot_gone: bool = match record.slot_path() {
        Some(path) => std::fs::symlink_metadata(path.as_path()).is_err(),
        None => true,
    };
    let registration_gone: bool = match record.registration_path() {
        Some(path) => std::fs::symlink_metadata(path.as_path()).is_err(),
        None => true,
    };
    return slot_gone && registration_gone;
}

/// The slots whose binding names this settle's state,
/// in name order.
fn listed_settling_slots(home: &Path) -> Result<Vec<String>, String> {
    let entries = match std::fs::read_dir(home) {
        Ok(listed) => listed,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(format!(
                "the clone record folder {} cannot be listed ({error})",
                home.display()
            ));
        }
    };
    let mut slots: Vec<String> = Vec::new();
    for listed in entries.flatten() {
        let name = listed.file_name();
        let Some(text) = name.to_str() else {
            continue;
        };
        let Some(record) = record_name_of(text) else {
            continue;
        };
        if record.kind != RecordKind::Binding {
            continue;
        }
        slots.push(record.slot);
    }
    slots.sort();
    return Ok(slots);
}

/// The snapshot names whose creation group is the clone's own,
/// or the refusal naming the inherited snapshot that cannot be shown to belong to it.
fn own_snapshot_names(
    clone: &str,
    clone_createtxg: u64,
    listed: Vec<ListedSnapshot>,
) -> Result<Vec<String>, String> {
    let mut names: Vec<String> = Vec::new();
    for snapshot in listed {
        if snapshot.createtxg <= clone_createtxg {
            return Err(format!(
                "the clone `{clone}` holds snapshot `{}` at creation transaction group {}, which is at or below the clone's own {}, so it belongs to the history the clone inherited and cannot be shown to hold nothing the clone did not",
                snapshot.name, snapshot.createtxg, clone_createtxg
            ));
        }
        names.push(snapshot.name);
    }
    names.sort();
    return Ok(names);
}

/// Remove one record file,
/// reading a name already gone as done.
fn remove_a_record(
    home: &Path,
    name: &str,
) -> Result<(), String> {
    let path = home.join(name);
    return match std::fs::remove_file(path.as_path()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!(
            "the record {} cannot be removed ({error})",
            path.display()
        )),
    };
}

/// Remove every record of a settled clone,
/// the binding last.
fn remove_the_settled_records(
    common_dir: &Path,
    home: &Path,
    slot: &str,
) -> Result<(), String> {
    remove_settle_marker(home, slot)?;
    remove_the_fill_tree(home, slot);
    remove_kept_path(home, slot);
    remove_capture(home, slot);
    remove_a_record(home, origin_inventory_name(slot).as_str())?;
    remove_a_record(home, clone_inventory_name(slot).as_str())?;
    remove_a_record(home, binding_name(slot).as_str())?;
    forget_settling_clone_notice(common_dir, slot);
    return Ok(());
}

/// What:
///  Settle the clone of one binding whose worktree is gone,
///  under the slot's live claim.
/// Why:
///  The claim keeps another command off the slot from the live read to the last record,
///  and the binding is read again under the claim so a newer add is never settled by an older read.
///
/// # Errors
/// A step after the proof refused,
/// with a sentence naming it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const end = settleOneSettlingClone(commonDir, home, slot, pool);
/// ```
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
            return Err(format!("the binding cannot be read ({})", refusal.message(&home.join(binding_name(slot)))));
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
    let slot_path = match record.slot_path() {
        Some(path) => path,
        None => {
            return Err(String::from("the record names no slot path"));
        }
    };
    let slot_gone_before: bool =
        std::fs::symlink_metadata(slot_path.as_path()).is_err();
    let marker = match read_settle_marker(home, slot, &record.nonce) {
        Ok(marker) => marker,
        Err(said) => {
            return leave_in_settling(common_dir, slot, &record, &said);
        }
    };
    let baseline: Option<String> = marker.and_then(|found| found.tree);
    let clone_createtxg: u64 = match record.clone_createtxg {
        Some(txg) => txg,
        None => {
            return leave_in_settling(
                common_dir,
                slot,
                &record,
                "the binding records no clone creation transaction group",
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
            );
        }
    };
    let mut destroyed_snapshots: usize = 0;
    let Some(live) = live else {
        pool.destroy_origin_snapshot(&record)?;
        remove_the_settled_records(common_dir, home, slot)?;
        if slot_gone_before {
            let _empty = std::fs::remove_dir(slot_path.as_path());
        }
        return Ok(SettledCloneEnd::Settled {
            slot: String::from(slot),
            snapshots: 0,
        });
    };
    if live.guid != clone_guid
        || live.createtxg != clone_createtxg
        || live.origin != record.origin_snapshot
    {
        return leave_in_settling(
            common_dir,
            slot,
            &record,
            format!(
                "the name `{}` answers GUID {} at transaction group {} from snapshot `{}`, and the binding records GUID {} at transaction group {} from snapshot `{}`",
                record.clone_dataset,
                live.guid.file_name(),
                live.createtxg,
                live.origin,
                clone_guid.file_name(),
                clone_createtxg,
                record.origin_snapshot
            )
            .as_str(),
        );
    }
    let request = TheSettleProofRequest {
        common_dir,
        home,
        slot,
        record: &record,
        baseline: baseline.as_deref(),
    };
    if let Err(said) = pool.prove_the_clone_holds_only_the_adds_changes(request) {
        return leave_in_settling(common_dir, slot, &record, said.as_str());
    }
    let listed: Vec<ListedSnapshot> = match pool.listed_snapshots(record.clone_dataset.as_str())
    {
        Ok(listed) => listed,
        Err(said) => {
            return leave_in_settling(
                common_dir,
                slot,
                &record,
                format!("the clone's snapshots could not be listed ({said})").as_str(),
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
            return leave_in_settling(common_dir, slot, &record, said.as_str());
        }
    };
    if !names.is_empty() {
        pool.destroy_snapshots(record.pool.as_str(), names.as_slice())?;
        destroyed_snapshots = names.len();
    }
    let after = match pool.clone_at_name(record.clone_dataset.as_str()) {
        Ok(found) => found,
        Err(said) => return Err(said),
    };
    match after {
        Some(live) if live.guid == clone_guid && live.createtxg == clone_createtxg => {}
        _other => {
            return Err(String::from(
                "the clone's identity changed before its destroy, so nothing else was destroyed",
            ));
        }
    }
    pool.destroy_clone(&record)?;
    pool.destroy_origin_snapshot(&record)?;
    remove_the_settled_records(common_dir, home, slot)?;
    if slot_gone_before {
        let _empty = std::fs::remove_dir(slot_path.as_path());
    }
    return Ok(SettledCloneEnd::Settled {
        slot: String::from(slot),
        snapshots: destroyed_snapshots,
    });
}

/// Record the one notice and answer the ending for a proof that could not be given.
fn leave_in_settling(
    common_dir: &Path,
    slot: &str,
    record: &BindingRecord,
    why: &str,
) -> Result<SettledCloneEnd, String> {
    let sentence: String = settling_refused_words(slot, record, why);
    let _logged_missing: Result<(), String> =
        record_settling_clone_notice(common_dir, slot, sentence.as_str());
    return Ok(SettledCloneEnd::LeftInSettling {
        slot: String::from(slot),
        reason: sentence,
    });
}

/// What:
///  The slots whose binding is a proof settle and whose worktree is gone,
///  read without opening the pool.
/// Why:
///  A repository with no such slot must cost no device open,
///  and a control asks this list to show the state it planted is the one the settle reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const slots = proofRefusedSlotsWhoseWorktreeIsGone(commonDir);
/// ```
///
/// # Errors
/// The clone record folder cannot be listed.
pub fn proof_refused_slots_whose_worktree_is_gone(
    common_dir: &Path,
) -> Result<Vec<String>, String> {
    let home = home_folder(common_dir);
    let slots: Vec<String> = listed_settling_slots(home.as_path())?;
    let mut found: Vec<String> = Vec::new();
    for slot in slots {
        let record: BindingRecord = match read_binding(home.as_path(), slot.as_str()) {
            Ok(record) => record,
            Err(_unreadable) => continue,
        };
        if record.phase == Phase::Settling
            && record.settle_reason == Some(SettleReason::Proof)
            && the_worktree_is_gone(&record)
        {
            found.push(slot);
        }
    }
    return Ok(found);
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
pub fn settle_proof_refused_clones_with_the_worktree_gone(
    common_dir: &Path,
    pool: &dyn SettlingClonePool,
) -> Result<Vec<SettledCloneEnd>, String> {
    let home = home_folder(common_dir);
    let slots: Vec<String> = proof_refused_slots_whose_worktree_is_gone(common_dir)?;
    let mut ends: Vec<SettledCloneEnd> = Vec::new();
    for slot in slots {
        let end: SettledCloneEnd =
            settle_one(common_dir, home.as_path(), slot.as_str(), pool)?;
        ends.push(end);
    }
    return Ok(ends);
}
