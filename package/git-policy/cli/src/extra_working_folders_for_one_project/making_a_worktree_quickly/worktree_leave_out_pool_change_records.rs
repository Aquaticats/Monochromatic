//! What:
//!  Turning the pool's difference range records into changed paths,
//!  and the point where their object count says the walk is cheaper.
//! Why:
//!  Each in-use object costs one or two pool requests,
//!  so the ranges are counted before any object is asked,
//!  and an asking time past its budget answers the walk.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = changesFromPoolRecordsUntil(records, work, allowedMs, elapsed, facts);
//! ```

use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_changed_since_the_kept_list::{
    ChangeKind,
    ChangedPath,
    DifferenceWork,
    SnapshotChanges,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_changes::POOL_ASK_WORKERS;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_types::{
    ASKING_SHARE_DENOMINATOR,
    ASKING_SHARE_NUMERATOR,
    AskingClock,
    DDR_FREE,
    DDR_INUSE,
    DiffRecord,
    ObjectsOfTwoSnapshots,
    PoolDifference,
    PoolObjectFacts,
    RECORD_BYTES,
    RangeKind,
    SinceAskingBegan,
};

/// The number of objects a range names.
fn range_length(record: &DiffRecord) -> u64 {
    if record.last < record.first {
        return 0;
    }
    return record.last - record.first + 1;
}

/// The number of object numbers all records name,
/// in-use and free together.
pub fn objects_in_ranges(records: &[DiffRecord]) -> u64 {
    let mut total: u64 = 0;
    for record in records {
        total = total.saturating_add(range_length(record));
    }
    return total;
}

/// Parse the bytes the pool wrote into the caller's answer file.
///
/// # Errors
/// The bytes are not a whole number of records or name a kind that is neither in use nor free.
pub fn parse_difference_records(bytes: &[u8]) -> Result<Vec<DiffRecord>, String> {
    if !bytes.len().is_multiple_of(RECORD_BYTES) {
        return Err(format!(
            "the pool's answer of {} bytes is no whole number of records",
            bytes.len()
        ));
    }
    let mut records: Vec<DiffRecord> = Vec::new();
    for record in bytes.as_chunks::<RECORD_BYTES>().0 {
        let mut fields: [u64; 3] = [0; 3];
        for (field, eight) in fields.iter_mut().zip(record.as_chunks::<8>().0) {
            *field = u64::from_ne_bytes(*eight);
        }
        let kind: RangeKind = match fields[0] {
            DDR_INUSE => RangeKind::InUse,
            DDR_FREE => RangeKind::Free,
            other => return Err(format!("the pool wrote a range of unknown kind {other}")),
        };
        if fields[2] < fields[1] {
            return Err(format!(
                "the pool wrote a range whose last object {} is before its first {}",
                fields[2], fields[1]
            ));
        }
        records.push(DiffRecord {
            kind,
            first: fields[1],
            last: fields[2],
        });
    }
    return Ok(records);
}

/// Answer the walk when the asking time passed its budget.
fn over_budget(
    allowed_ms: Option<u64>,
    current_work: DifferenceWork,
    elapsed_now: &mut dyn AskingClock,
) -> Option<PoolDifference> {
    let limit: u64 = allowed_ms?;
    if elapsed_now.millis() >= limit {
        return Some(PoolDifference::Walk {
            work: current_work,
            reason: format!(
                "the time spent asking the pool passed {limit} ms, the {ASKING_SHARE_NUMERATOR}/{ASKING_SHARE_DENOMINATOR} share of the walk's time allowed before walking"
            ),
        });
    }
    return None;
}

/// Turn the pool's records into changed paths,
/// or say walk when there are more objects than folders.
/// Why:
///  The count is checked before any object facts are asked,
///  so a new or removed build folder of 100,000 files costs one diff request and its records only.
pub fn changes_from_pool_records(
    records: &[DiffRecord],
    folders_walked: u64,
    work_before_objects: DifferenceWork,
    facts: &mut dyn ObjectsOfTwoSnapshots,
) -> PoolDifference {
    let _ = folders_walked;
    let mut elapsed: SinceAskingBegan = SinceAskingBegan(std::time::Instant::now());
    return changes_from_pool_records_until(
        records,
        work_before_objects,
        None,
        &mut elapsed,
        facts,
    );
}

/// Turn the pool's records into changed paths until the asking time passes its budget.
///
/// # Errors
/// None:
/// a pool error or an overrun answers `PoolDifference::Walk`.
pub(crate) fn changes_from_pool_records_until(
    records: &[DiffRecord],
    work_before_objects: DifferenceWork,
    allowed_ms: Option<u64>,
    elapsed_ms: &mut dyn AskingClock,
    facts: &mut dyn ObjectsOfTwoSnapshots,
) -> PoolDifference {
    let mut work: DifferenceWork = work_before_objects;
    let mut changes: Vec<ChangedPath> = Vec::new();
    let mut in_use_ranges: Vec<DiffRecord> = Vec::new();
    for record in records {
        if record.kind != RangeKind::InUse {
            continue;
        }
        if record.first == 0 && record.last == u64::MAX {
            continue;
        }
        in_use_ranges.push(*record);
    }
    let mut objects: Vec<u64> = Vec::new();
    for record in &in_use_ranges {
        objects.extend(record.first..=record.last);
    }
    let mut at: usize = 0;
    while at < objects.len() {
        if let Some(answer) = over_budget(allowed_ms, work, elapsed_ms) {
            return answer;
        }
        let end: usize = (at + POOL_ASK_WORKERS).min(objects.len());
        let batch: &[u64] = &objects[at..end];
        at = end;
        let asks_later: Vec<(bool, u64)> =
            batch.iter().map(|&object| return (true, object)).collect();
        work.pool_requests += asks_later.len();
        work.objects_asked += asks_later.len();
        let later_answers = facts.facts_many(asks_later.as_slice());
        let mut later_facts_of: Vec<Option<PoolObjectFacts>> = Vec::with_capacity(batch.len());
        for answer in later_answers {
            let later: Option<PoolObjectFacts> = match answer {
                Ok(found) => found,
                Err(reason) => {
                    return PoolDifference::Walk {
                        work,
                        reason,
                    };
                }
            };
            if let Some(found) = later.as_ref() {
                work.path_bytes_read += found.path.len();
            }
            later_facts_of.push(later);
        }
        let present: Vec<usize> = later_facts_of
            .iter()
            .enumerate()
            .filter(|(_index, later)| return later.is_some())
            .map(|(index, _later)| return index)
            .collect();
        if present.is_empty() {
            continue;
        }
        if let Some(answer) = over_budget(allowed_ms, work, elapsed_ms) {
            return answer;
        }
        let asks_earlier: Vec<(bool, u64)> = present
            .iter()
            .map(|&index| return (false, batch[index]))
            .collect();
        work.pool_requests += asks_earlier.len();
        work.objects_asked += asks_earlier.len();
        let earlier_answers = facts.facts_many(asks_earlier.as_slice());
        let mut earlier_of: Vec<Option<PoolObjectFacts>> = Vec::with_capacity(present.len());
        for answer in earlier_answers {
            let earlier: Option<PoolObjectFacts> = match answer {
                Ok(found) => found,
                Err(reason) => {
                    return PoolDifference::Walk {
                        work,
                        reason,
                    };
                }
            };
            if let Some(found) = earlier.as_ref() {
                work.path_bytes_read += found.path.len();
            }
            earlier_of.push(earlier);
        }
        for (position, &index) in present.iter().enumerate() {
            let Some(later_facts) = later_facts_of[index].as_ref() else {
                continue;
            };
            let earlier: Option<&PoolObjectFacts> = earlier_of[position].as_ref();
            if let Some(earlier_facts) = earlier
                && earlier_facts.path == later_facts.path
                && earlier_facts.changed_at == later_facts.changed_at
                && earlier_facts.identity == later_facts.identity
            {
                continue;
            }
            let path: Vec<u8> = match later_facts.path.strip_prefix(b"/") {
                Some(stripped) => stripped.to_vec(),
                None => later_facts.path.clone(),
            };
            if path.is_empty() {
                // The dataset root itself changes when a child enters or leaves it;
                // a repository path is below the root and the child's own record names that change.
                continue;
            }
            let kind_and_from: (ChangeKind, Option<Vec<u8>>) = match earlier {
                None => (ChangeKind::Created, None),
                Some(earlier_facts) => {
                    let old: Vec<u8> = match earlier_facts.path.strip_prefix(b"/") {
                        Some(stripped) => stripped.to_vec(),
                        None => earlier_facts.path.clone(),
                    };
                    if old != path {
                        (ChangeKind::Renamed, Some(old))
                    } else {
                        (ChangeKind::Modified, None)
                    }
                }
            };
            changes.push(ChangedPath::with_mode(
                path,
                kind_and_from.0,
                kind_and_from.1,
                later_facts.identity.object,
                later_facts.identity.generation,
                later_facts.identity.mode,
            ));
        }
    }
    for record in records {
        if record.kind != RangeKind::Free {
            continue;
        }
        if record.first == 0 && record.last == u64::MAX {
            // OpenZFS 2.4 writes this bogus full-space range for a top-level meta-dnode hole (issue 19895);
            // openzfs's own zfs diff skips it by an unsigned underflow, and no object is free here.
            continue;
        }
        let mut cursor: u64 = record.first.saturating_sub(1);
        loop {
            if let Some(answer) = over_budget(allowed_ms, work, elapsed_ms) {
                return answer;
            }
            work.pool_requests += 1;
            let next: Option<u64> = match facts.next_object(false, cursor) {
                Ok(found) => found,
                Err(reason) => {
                    return PoolDifference::Walk {
                        work,
                        reason,
                    };
                }
            };
            let Some(object) = next else {
                break;
            };
            if object > record.last {
                break;
            }
            cursor = object;
            if let Some(answer) = over_budget(allowed_ms, work, elapsed_ms) {
                return answer;
            }
            work.pool_requests += 1;
            work.objects_asked += 1;
            let earlier: Option<PoolObjectFacts> = match facts.facts(false, object) {
                Ok(found) => found,
                Err(reason) => {
                    return PoolDifference::Walk {
                        work,
                        reason,
                    };
                }
            };
            let Some(earlier_facts) = earlier else {
                continue;
            };
            work.path_bytes_read += earlier_facts.path.len();
            let path: Vec<u8> = match earlier_facts.path.strip_prefix(b"/") {
                Some(stripped) => stripped.to_vec(),
                None => earlier_facts.path.clone(),
            };
            if path.is_empty() {
                continue;
            }
            changes.push(ChangedPath::with_mode(
                path,
                ChangeKind::Removed,
                None,
                earlier_facts.identity.object,
                earlier_facts.identity.generation,
                earlier_facts.identity.mode,
            ));
        }
    }
    return PoolDifference::Changes {
        snapshot: SnapshotChanges {
            changes,
            work,
        },
    };
}
