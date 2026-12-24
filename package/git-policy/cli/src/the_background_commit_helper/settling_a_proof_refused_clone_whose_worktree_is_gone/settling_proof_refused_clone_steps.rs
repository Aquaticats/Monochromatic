//! What:
//!  The list,
//!  checks,
//!  snapshot split and record removals one proof-refused settle uses.
//! Why:
//!  The list is read without opening the pool,
//!  so a repository with no settling clone costs one listing;
//!  the snapshot split decides from the pool's own creation groups
//!  whether a snapshot is the clone's own or belongs to the history it inherited;
//!  and the record removals leave the binding last.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const gone = theWorktreeIsGone(record);
//! const slots = proofRefusedSlotsWhoseWorktreeIsGone(commonDir);
//! ```

use super::settling_clone_notices::{
    end_the_notices_of_ended_settlings,
    record_settling_clone_notice,
};
use super::settling_clone_pool::ListedSnapshot;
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
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_kept_path::remove_kept_path;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_retry::remove_settle_marker;
/// Import the types that carry a path's exact bytes.
/// What:
///     `OsStr` is borrowed text as the operating system holds it,
///     the sibling of the always-UTF-8 `str`.
///     `OsStrExt` adds `from_bytes` on Unix,
///     and `as _` brings it in without a name.
/// Why:
///     A recorded path is looked at without decoding it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `fs.lstatSync(buffer)`.
/// ```
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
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
pub(crate) enum SettledCloneEnd {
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

/// What:
///     Whether the path these bytes name is known to be absent.
///     `&[u8]` is a borrowed run of raw bytes,
///     not `&str`,
///     which must be UTF-8 text.
///     `OsStr::from_bytes` views the bytes as the operating system's text without decoding them,
///     and `Path::new` views that text as a path.
/// Why:
///     The record keeps a path's exact bytes,
///     so nothing has to be decoded or guessed.
///     Only `NotFound` is absence:
///     any other error leaves the worktree not known gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onePathIsGone(bytes: Buffer): boolean
/// ```
fn one_path_is_gone(bytes: &[u8]) -> bool {
    // `symlink_metadata` asks about the name itself and follows no link there.
    // `match` takes each variant of the answer apart.
    return match std::fs::symlink_metadata(Path::new(OsStr::from_bytes(bytes))) {
        Ok(_found) => false,
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
    };
}

/// What:
///     Whether the slot folder and the Git registration are both gone.
///     `.as_deref()` views `Option<Vec<u8>>` as `Option<&[u8]>`,
///     and `.is_none_or(...)` is true for "none recorded" or when the function answers true.
/// Why:
///     A record with no registration has none left to look for;
///     a recorded one must be seen to be absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return onePathIsGone(record.slot) && (record.registration === undefined || onePathIsGone(record.registration));
/// ```
pub(super) fn the_worktree_is_gone(record: &BindingRecord) -> bool {
    return one_path_is_gone(&record.slot)
        && record.registration.as_deref().is_none_or(one_path_is_gone);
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
pub(crate) fn proof_refused_slots_whose_worktree_is_gone(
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

/// The snapshot names whose creation group is the clone's own,
/// or the refusal naming the inherited snapshot that cannot be shown to belong to it.
pub(super) fn own_snapshot_names(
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
pub(super) fn remove_the_settled_records(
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
    end_the_notices_of_ended_settlings(common_dir);
    return Ok(());
}

/// Record the one notice and answer the ending for a proof that could not be given.
pub(super) fn leave_in_settling(
    common_dir: &Path,
    slot: &str,
    record: &BindingRecord,
    why: &str,
) -> Result<SettledCloneEnd, String> {
    let sentence: String = settling_refused_words(slot, record, why);
    let _logged_missing: Result<(), String> =
        record_settling_clone_notice(common_dir, slot, record, sentence.as_str());
    return Ok(SettledCloneEnd::LeftInSettling {
        slot: String::from(slot),
        reason: sentence,
    });
}
