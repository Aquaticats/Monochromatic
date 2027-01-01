//! What:
//!  The record the held keys spell,
//!  with each line's kind checked and the state's own lines required or forbidden.
//! Why:
//!  The parse reads the bytes and the lines,
//!  and this file turns the key-value pairs they gave into the record's value.

use super::origin_cleanup_record::{
    CleanupBlock,
    OriginCleanupRecord,
};
use super::origin_cleanup_parse_hexadecimal::hexadecimal;
use super::origin_cleanup_refusal::{
    CleanupRefusal,
    CleanupRefusalCause,
    not_canonical,
};
use super::origin_cleanup_words::{
    BlockReason,
    CleanupState,
    ORIGIN_CLEANUP_KEYS_IN_ORDER,
    ORIGIN_SNAPSHOT_PREFIX,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::path_from_bytes;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::spelling_the_numbers_and_the_start_time_a_removal_plan_writes::started_moment::is_seconds_with_offset;

/// The keys whose presence the record's state decides,
/// and so the ones a reader must see absent or present as the state says.
const STATE_KEYS: &[&str] = &[
    "attemptedAt",
    "blockedReason",
    "blockedErrno",
    "numClones",
    "userRefs",
];

/// What:
///  The keys a record was read with,
///  checked for order,
///  repetition and a key the grammar does not hold.
/// Why:
///  One walk in the grammar's order refuses all three at once:
///  a key the reader does not expect next is either out of place or one the grammar lacks.
fn ordered(held: &[(&str, &str)]) -> Result<(), CleanupRefusal> {
    let mut place: usize = 0;
    for (index, (key, _)) in held.iter().enumerate() {
        let mut repeated: bool = false;
        for pair in &held[..index] {
            if pair.0 == *key {
                repeated = true;
                break;
            }
        }
        if repeated {
            return Err(CleanupRefusal::at(
                CleanupRefusalCause::RepeatedKey,
                key,
                String::from("written twice"),
            ));
        }
        let mut found: Option<usize> = None;
        if let Some(rest) = ORIGIN_CLEANUP_KEYS_IN_ORDER.get(place..) {
            for (offset, named) in rest.iter().enumerate() {
                if named == key {
                    found = Some(offset);
                    break;
                }
            }
        }
        let Some(found_offset) = found else {
            if ORIGIN_CLEANUP_KEYS_IN_ORDER.contains(key) {
                return Err(CleanupRefusal::at(
                    CleanupRefusalCause::OutOfOrder,
                    key,
                    String::from("the grammar writes it earlier"),
                ));
            }
            return Err(CleanupRefusal::at(
                CleanupRefusalCause::UnknownKey,
                key,
                String::from("the grammar holds no such key"),
            ));
        };
        place += found_offset + 1;
    }
    return Ok(());
}

/// One key's value,
/// or nothing when the record does not carry it.
fn value_of<'a>(
    held: &'a [(&str, &'a str)],
    key: &str,
) -> Option<&'a str> {
    for (named, value) in held {
        if *named == key {
            return Some(value);
        }
    }
    return None;
}

/// What:
///  The record the held keys spell,
///  with each line's kind checked and the state's own lines required or forbidden.
/// Why:
///  The state paragraph is the record's whole consistency rule:
///  a blocked record without its counts is one a person cannot act on,
///  and an owed one with them would say an attempt ran that did not.
pub(super) fn the_record(held: &[(&str, &str)]) -> Result<OriginCleanupRecord, CleanupRefusal> {
    ordered(held)?;
    let state_word: &str = required(held, "state")?;
    let state: CleanupState = match CleanupState::parse(state_word) {
        Some(state) => state,
        None => return Err(not_canonical("state", state_word)),
    };
    let started_at: String = String::from(required(held, "startedAt")?);
    if !is_seconds_with_offset(started_at.as_str()) {
        return Err(not_canonical("startedAt", started_at.as_str()));
    }
    let blocked: bool = state == CleanupState::Blocked;
    let attempted_at: Option<String> = optional(held, "attemptedAt");
    for &key in STATE_KEYS {
        let present: bool = value_of(held, key).is_some();
        if present != blocked && key != "attemptedAt" {
            return Err(CleanupRefusal::at(
                CleanupRefusalCause::UnexpectedKey,
                key,
                format!("`{}` holds it as {present}", state.word()),
            ));
        }
    }
    if attempted_at.is_some() != blocked {
        return Err(CleanupRefusal::at(
            CleanupRefusalCause::UnexpectedKey,
            "attemptedAt",
            format!("`{}` holds it as {}", state.word(), attempted_at.is_some()),
        ));
    }
    if let Some(when) = &attempted_at
        && !is_seconds_with_offset(when.as_str())
    {
        return Err(not_canonical("attemptedAt", when.as_str()));
    }
    let block: Option<CleanupBlock> = if blocked {
        let reason_word: &str = required(held, "blockedReason")?;
        let reason: BlockReason = match BlockReason::parse(reason_word) {
            Some(reason) => reason,
            None => return Err(not_canonical("blockedReason", reason_word)),
        };
        Some(CleanupBlock {
            reason,
            errno: small_number(held, "blockedErrno")?,
            clones: number(held, "numClones")?,
            holds: number(held, "userRefs")?,
        })
    } else {
        None
    };
    let origin_dataset: String = String::from(required(held, "originDataset")?);
    let origin_dataset_guid: DatasetGuid = guid(held, "originDatasetGuid")?;
    let origin_snapshot: String = String::from(required(held, "originSnapshot")?);
    if origin_snapshot.len() != ORIGIN_SNAPSHOT_PREFIX.len() + 32
        || !origin_snapshot.starts_with(ORIGIN_SNAPSHOT_PREFIX)
    {
        return Err(not_canonical("originSnapshot", origin_snapshot.as_str()));
    }
    let origin_snapshot_guid: DatasetGuid = guid(held, "originSnapshotGuid")?;
    let origin_snapshot_createtxg: u64 = number(held, "originSnapshotCreatetxg")?;
    let clone_dataset: String = String::from(required(held, "cloneDataset")?);
    let clone_guid: Option<DatasetGuid> = match value_of(held, "cloneGuid") {
        Some(_) => Some(guid(held, "cloneGuid")?),
        None => None,
    };
    let Some(slot_path) = path_from_bytes(hexadecimal(required(held, "slotPath")?)?.as_slice())
    else {
        return Err(not_canonical("slotPath", required(held, "slotPath")?));
    };
    return Ok(OriginCleanupRecord {
        state,
        started_at,
        attempted_at,
        block,
        origin_dataset,
        origin_dataset_guid,
        origin_snapshot,
        origin_snapshot_guid,
        origin_snapshot_createtxg,
        clone_dataset,
        clone_guid,
        slot_path,
    });
}

/// One key the record must carry.
fn required<'a>(
    held: &'a [(&str, &'a str)],
    key: &str,
) -> Result<&'a str, CleanupRefusal> {
    return match value_of(held, key) {
        Some(value) => Ok(value),
        None => Err(CleanupRefusal::at(
            CleanupRefusalCause::MissingKey,
            key,
            String::from("the record does not carry it"),
        )),
    };
}

/// One key the record may carry.
fn optional(
    held: &[(&str, &str)],
    key: &str,
) -> Option<String> {
    return value_of(held, key).map(String::from);
}

/// One canonical `u64` value.
fn number(
    held: &[(&str, &str)],
    key: &str,
) -> Result<u64, CleanupRefusal> {
    let text: &str = required(held, key)?;
    if !crate::removing_a_worktree_clone_and_settling_what_it_leaves::spelling_the_numbers_and_the_start_time_a_removal_plan_writes::canonical_decimal::is_canonical_decimal(
        text,
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_bounds::NUMBER_MAXIMUM_DIGITS,
    ) {
        return Err(not_canonical(key, text));
    }
    return match text.parse::<u64>() {
        Ok(value) => Ok(value),
        Err(_) => Err(not_canonical(key, text)),
    };
}

/// One canonical number that fits an errno.
fn small_number(
    held: &[(&str, &str)],
    key: &str,
) -> Result<u32, CleanupRefusal> {
    let held_number: u64 = number(held, key)?;
    return match u32::try_from(held_number) {
        Ok(number) => Ok(number),
        Err(_) => Err(not_canonical(key, required(held, key).unwrap_or_default())),
    };
}

/// One canonical GUID value.
fn guid(
    held: &[(&str, &str)],
    key: &str,
) -> Result<DatasetGuid, CleanupRefusal> {
    let text: &str = required(held, key)?;
    return match DatasetGuid::parse(text) {
        Ok(guid) => Ok(guid),
        Err(_) => Err(not_canonical(key, text)),
    };
}
