//! What:
//!  Controls of the pool's object-range answer turned into changed paths,
//!  and of the threshold that chooses the walk for a build folder of 100,000 objects.
//! Why:
//!  The pool gives object numbers only,
//!  so these controls pin what each range costs in requests,
//!  what no change,
//!  one changed file and a removed object come to,
//!  and that too many objects answer walk before any object is asked about.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(changesFromPool([inuse(1)], 66052, fakeFacts({ 1: file }))).toEqual({ changed: 'file' });
//! expect(changesFromPool([inuse(1, 100000)], 66052, fakeFacts({}))).toMatchObject({ kind: 'walk' });
//! ```

use super::*;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_changed_since_the_kept_list::ChangeKind;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_list_format::ObjectIdentity;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_change_records::{
    changes_from_pool_records,
    changes_from_pool_records_until,
    objects_in_ranges,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_types::{
    DDR_FREE,
    DDR_INUSE,
    PoolDifference,
};
use std::collections::HashMap;

/// Facts the test supplies as the pool's two snapshots.
struct FakeFacts {
    /// Earlier snapshot facts by object number.
    earlier: HashMap<u64, PoolObjectFacts>,
    /// Later snapshot facts by object number.
    later: HashMap<u64, PoolObjectFacts>,
    /// How many facts were asked for.
    asked: usize,
    /// How many batches of facts were asked for.
    batch_calls: usize,
}

impl ObjectsOfTwoSnapshots for FakeFacts {
    fn facts(
        &mut self,
        later: bool,
        object: u64,
    ) -> Result<Option<PoolObjectFacts>, String> {
        self.asked += 1;
        let table: &HashMap<u64, PoolObjectFacts> = if later { &self.later } else { &self.earlier };
        return Ok(table.get(&object).cloned());
    }

    fn facts_many(
        &mut self,
        asks: &[(bool, u64)],
    ) -> Vec<Result<Option<PoolObjectFacts>, String>> {
        self.batch_calls += 1;
        return asks
            .iter()
            .map(|&(later, object)| return self.facts(later, object))
            .collect();
    }

    fn next_object(
        &mut self,
        later: bool,
        after: u64,
    ) -> Result<Option<u64>, String> {
        let table: &HashMap<u64, PoolObjectFacts> = if later { &self.later } else { &self.earlier };
        let next: Option<u64> = table
            .keys()
            .filter(|object| return **object > after)
            .min()
            .copied();
        return Ok(next);
    }
}

/// One record's bytes as the pool writes them.
fn record_bytes(
    kind: u64,
    first: u64,
    last: u64,
) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::new();
    for field in [kind, first, last] {
        bytes.extend_from_slice(field.to_ne_bytes().as_slice());
    }
    return bytes;
}

/// One facts value.
fn facts(
    path: &str,
    changed_at: u64,
    identity: ObjectIdentity,
) -> PoolObjectFacts {
    return PoolObjectFacts {
        path: path.as_bytes().to_vec(),
        changed_at: [changed_at, 0],
        identity,
    };
}

/// One file identity.
fn file_identity(object: u64) -> ObjectIdentity {
    return ObjectIdentity {
        object,
        generation: 1,
        mode: 0o100_644,
    };
}

/// One folder identity.
fn folder_identity(object: u64) -> ObjectIdentity {
    return ObjectIdentity {
        object,
        generation: 1,
        mode: 0o040_755,
    };
}

/// No change reads zero bytes and asks no object.
#[test]
fn no_change_reads_nothing_and_asks_no_object() {
    let records: Vec<DiffRecord> = parse_difference_records(&[]).expect("empty answer");
    assert!(records.is_empty());
    let mut fake: FakeFacts = FakeFacts {
        earlier: HashMap::new(),
        later: HashMap::new(),
        asked: 0,
        batch_calls: 0,
    };
    let answer: PoolDifference = changes_from_pool_records(
        records.as_slice(),
        66_052,
        DifferenceWork {
            pool_requests: 1,
            bytes_read: 0,
            path_bytes_read: 0,
            objects_asked: 0,
        },
        &mut fake,
    );
    match answer {
        PoolDifference::Walk {
            ..
        } => panic!("no change should not walk"),
        PoolDifference::Changes {
            snapshot,
        } => {
            assert!(snapshot.changes.is_empty());
            assert_eq!(snapshot.work.pool_requests, 1);
            assert_eq!(snapshot.work.objects_asked, 0);
            assert_eq!(snapshot.work.bytes_read, 0);
            assert_eq!(fake.asked, 0);
        }
    }
}

/// One changed file asks about its object in both snapshots and comes out modified.
#[test]
fn one_changed_file_costs_one_diff_and_two_object_answers() {
    let bytes: Vec<u8> = record_bytes(DDR_INUSE, 5, 5);
    let records: Vec<DiffRecord> = parse_difference_records(bytes.as_slice()).expect("one record");
    let identity: ObjectIdentity = file_identity(5);
    let mut earlier: HashMap<u64, PoolObjectFacts> = HashMap::new();
    earlier.insert(5, facts("/src/file.txt", 10, identity));
    let mut later: HashMap<u64, PoolObjectFacts> = HashMap::new();
    later.insert(5, facts("/src/file.txt", 11, identity));
    let mut fake: FakeFacts = FakeFacts {
        earlier,
        later,
        asked: 0,
        batch_calls: 0,
    };
    let answer: PoolDifference = changes_from_pool_records(
        records.as_slice(),
        66_052,
        DifferenceWork {
            pool_requests: 1,
            bytes_read: 24,
            path_bytes_read: 0,
            objects_asked: 0,
        },
        &mut fake,
    );
    match answer {
        PoolDifference::Walk {
            reason,
            ..
        } => panic!("one file should not walk: {reason}"),
        PoolDifference::Changes {
            snapshot,
        } => {
            assert_eq!(snapshot.changes.len(), 1);
            assert_eq!(snapshot.changes[0].kind, ChangeKind::Modified);
            assert_eq!(snapshot.changes[0].relative, b"src/file.txt".to_vec());
            assert_eq!(snapshot.changes[0].folder, Some(false));
            assert_eq!(snapshot.work.pool_requests, 3);
            assert_eq!(snapshot.work.objects_asked, 2);
            assert_eq!(fake.asked, 2);
            assert_eq!(fake.batch_calls, 2);
        }
    }
}

/// A moved folder is named by its object number in both snapshots,
/// giving its old and new paths.
#[test]
fn a_renamed_folder_carries_its_old_path() {
    let bytes: Vec<u8> = record_bytes(DDR_INUSE, 7, 7);
    let records: Vec<DiffRecord> = parse_difference_records(bytes.as_slice()).expect("one record");
    let identity: ObjectIdentity = folder_identity(7);
    let mut earlier: HashMap<u64, PoolObjectFacts> = HashMap::new();
    earlier.insert(7, facts("/old", 10, identity));
    let mut later: HashMap<u64, PoolObjectFacts> = HashMap::new();
    later.insert(7, facts("/new", 11, identity));
    let mut fake: FakeFacts = FakeFacts {
        earlier,
        later,
        asked: 0,
        batch_calls: 0,
    };
    let records_answer: PoolDifference = changes_from_pool_records(
        records.as_slice(),
        66_052,
        DifferenceWork::default(),
        &mut fake,
    );
    match records_answer {
        PoolDifference::Walk {
            reason,
            ..
        } => panic!("one folder should not walk: {reason}"),
        PoolDifference::Changes {
            snapshot,
        } => {
            assert_eq!(snapshot.changes[0].kind, ChangeKind::Renamed);
            assert_eq!(snapshot.changes[0].relative, b"new".to_vec());
            assert_eq!(snapshot.changes[0].renamed_from, Some(b"old".to_vec()));
            assert_eq!(snapshot.changes[0].folder, Some(true));
        }
    }
}

/// A removed object's range is free;
/// the earlier snapshot names the folder that went.
#[test]
fn a_removed_folder_comes_from_its_free_range() {
    let bytes: Vec<u8> = record_bytes(DDR_FREE, 9, 9);
    let records: Vec<DiffRecord> = parse_difference_records(bytes.as_slice()).expect("one record");
    let mut earlier: HashMap<u64, PoolObjectFacts> = HashMap::new();
    earlier.insert(9, facts("/gone", 10, folder_identity(9)));
    let mut fake: FakeFacts = FakeFacts {
        earlier,
        later: HashMap::new(),
        asked: 0,
        batch_calls: 0,
    };
    let answer: PoolDifference = changes_from_pool_records(
        records.as_slice(),
        66_052,
        DifferenceWork {
            pool_requests: 1,
            bytes_read: 24,
            path_bytes_read: 0,
            objects_asked: 0,
        },
        &mut fake,
    );
    match answer {
        PoolDifference::Walk {
            reason,
            ..
        } => panic!("one folder should not walk: {reason}"),
        PoolDifference::Changes {
            snapshot,
        } => {
            assert_eq!(snapshot.changes.len(), 1);
            assert_eq!(snapshot.changes[0].kind, ChangeKind::Removed);
            assert_eq!(snapshot.changes[0].relative, b"gone".to_vec());
            assert_eq!(snapshot.changes[0].folder, Some(true));
            assert_eq!(snapshot.work.pool_requests, 4);
            assert_eq!(snapshot.work.objects_asked, 1);
        }
    }
}

/// Asking past the one-quarter share of the walk time answers walk after the diff and no object facts.
#[test]
fn asking_past_the_share_of_the_walk_time_chooses_the_walk_without_asking_one_object() {
    let bytes: Vec<u8> = record_bytes(DDR_INUSE, 1, 100_000);
    let records: Vec<DiffRecord> = parse_difference_records(bytes.as_slice()).expect("one record");
    assert_eq!(objects_in_ranges(records.as_slice()), 100_000);
    let mut fake: FakeFacts = FakeFacts {
        earlier: HashMap::new(),
        later: HashMap::new(),
        asked: 0,
        batch_calls: 0,
    };
    let mut elapsed = || return 250u64;
    let answer: PoolDifference = changes_from_pool_records_until(
        records.as_slice(),
        DifferenceWork {
            pool_requests: 1,
            bytes_read: 24,
            path_bytes_read: 0,
            objects_asked: 0,
        },
        Some(asking_budget_ms(1_000)),
        &mut elapsed,
        &mut fake,
    );
    match answer {
        PoolDifference::Changes {
            ..
        } => panic!("asking past its share must choose the walk"),
        PoolDifference::Walk {
            work,
            reason,
        } => {
            assert!(reason.contains("1/4"), "{reason}");
            assert_eq!(work.pool_requests, 1);
            assert_eq!(work.bytes_read, 24);
            assert_eq!(work.objects_asked, 0);
            assert_eq!(fake.asked, 0);
        }
    }
}

/// A malformed record is refused and an unknown kind is refused with its number.
#[test]
fn malformed_range_records_are_refused() {
    assert!(parse_difference_records(&[0u8; 7]).is_err());
    assert!(parse_difference_records(record_bytes(99, 1, 2).as_slice()).is_err());
    assert!(parse_difference_records(record_bytes(DDR_INUSE, 3, 2).as_slice()).is_err());
}
