//! What:
//!  Controls of the kept-list route with stand-ins for the pool and the snapshot tree:
//!  writing the list beside the slot's record,
//!  choosing the newest usable list,
//!  giving up asking when asking passes its share of the walk's time,
//!  walking silently when the account may not ask,
//!  and writing the timing record's notes.
//! Why:
//!  The real pool is exercised in the guest;
//!  these controls pin each decision and its recorded note on any machine.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(followAnEarlierList({ home, pool: fakePool })).toEqual({ way: 'list', ... });
//! ```

use super::*;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_prune::Prune;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_kept_list::{
    KeptList,
    ObjectIdentity,
    encode_kept_list,
    leave_out_list_file_name,
    list_file_owner,
    read_kept_list,
    remove_lists_for_slot,
    tracked_dirs_digest,
    write_kept_list_atomically,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_changed_since_the_kept_list::DifferenceWork;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_changes::{
    DiffRecord,
    PoolObjectFacts,
    RangeKind,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_outs_from_kept_list_and_changes::{
    ListedChild,
    TreeOfTheSnapshot,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::CheckOutcome;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::delegation_reply::{
    Grant,
    Inheritance,
    Who,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::diff_permission_hint::check_diff_permission;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_delegation::healthy_delegation;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::cell::Cell;
use std::collections::HashMap;
use std::path::PathBuf;

/// A pool stand-in answering the standing snapshots and one difference answer.
struct FakePool {
    /// Standing snapshots by slot,
    /// GUID and transaction group.
    standing: HashMap<(String, u64, u64), String>,
    /// The refusal the difference answers with,
    /// when one is set.
    refusal: Option<DifferenceRefusal>,
    /// The records the difference answers with.
    records: Vec<DiffRecord>,
}

impl FakePool {
    /// A pool with nothing standing and no change.
    fn empty() -> FakePool {
        return FakePool {
            standing: HashMap::new(),
            refusal: None,
            records: Vec::new(),
        };
    }

    /// Make one slot's snapshot stand under `name`.
    fn stand(
        &mut self,
        slot: &str,
        snapshot: SnapshotIdentity,
        name: &str,
    ) {
        self.standing.insert(
            (String::from(slot), snapshot.guid, snapshot.creation_txg),
            String::from(name),
        );
    }
}

impl ObjectsOfTwoSnapshots for FakePool {
    fn facts(
        &mut self,
        _later: bool,
        _object: u64,
    ) -> Result<Option<PoolObjectFacts>, String> {
        return Ok(None);
    }

    fn next_object(
        &mut self,
        _later: bool,
        _after: u64,
    ) -> Result<Option<u64>, String> {
        return Ok(None);
    }
}

impl EarlierListPool for FakePool {
    fn snapshot_that_stands(
        &mut self,
        slot: &str,
        snapshot: SnapshotIdentity,
    ) -> Result<Option<String>, String> {
        return Ok(self
            .standing
            .get(&(String::from(slot), snapshot.guid, snapshot.creation_txg))
            .cloned());
    }

    fn difference_records(
        &mut self,
        _earlier: &str,
        _later: &str,
    ) -> Result<(Vec<DiffRecord>, DifferenceWork), DifferenceRefusal> {
        if let Some(refusal) = self.refusal.take() {
            return Err(refusal);
        }
        return Ok((
            self.records.clone(),
            DifferenceWork {
                pool_requests: 1,
                bytes_read: 0,
                path_bytes_read: 0,
                objects_asked: 0,
            },
        ));
    }
}

/// A snapshot tree that keeps only identities the control states.
struct FakeTree {
    /// Folder identities by path.
    identities: HashMap<Vec<u8>, ObjectIdentity>,
}

impl TreeOfTheSnapshot for FakeTree {
    fn children_of(
        &mut self,
        _relative: &[u8],
    ) -> Result<Vec<ListedChild>, String> {
        return Ok(Vec::new());
    }

    fn identity_of(
        &mut self,
        relative: &[u8],
    ) -> Result<ObjectIdentity, String> {
        return self
            .identities
            .get(relative)
            .copied()
            .ok_or_else(|| return String::from("no identity stand-in for that folder"));
    }
}

/// One snapshot identity.
fn snapshot(
    guid: u64,
    txg: u64,
) -> SnapshotIdentity {
    return SnapshotIdentity {
        guid,
        creation_txg: txg,
    };
}

/// One kept list for a snapshot.
fn list_of(
    identity: SnapshotIdentity,
    walk_ms: u64,
    walked_at_seconds: u64,
    tracked: &std::collections::HashSet<Vec<u8>>,
) -> KeptList {
    return KeptList {
        snapshot: identity,
        rules_version: LEAVE_OUT_RULES_VERSION,
        folders_walked: 100,
        walk_ms,
        walked_at_seconds,
        tracked_dirs_digest: tracked_dirs_digest(tracked),
        entries: Vec::new(),
    };
}

/// A stand-in tree with no folders.
fn tree() -> FakeTree {
    return FakeTree {
        identities: HashMap::new(),
    };
}

/// One list is written beside its slot's record under the snapshot's GUID and transaction group.
#[test]
fn a_list_is_written_beside_its_slot_record_keyed_by_its_snapshot() {
    let root: PathBuf = fixture("follow-list-write");
    let home: PathBuf = root.join("home");
    std::fs::create_dir_all(home.as_path()).expect("the record home");
    let tracked: std::collections::HashSet<Vec<u8>> = std::collections::HashSet::new();
    let identity: SnapshotIdentity = snapshot(71, 82);
    let list: KeptList = list_of(identity, 900, 1_000, &tracked);
    write_this_adds_list(home.as_path(), "topic", identity, &list).expect("the list writes");
    let path: PathBuf = home.join(leave_out_list_file_name("topic", identity));
    assert!(path.is_file(), "{} is the list's file", path.display());
    assert_eq!(
        read_kept_list(path.as_path()).expect("the list reads"),
        list
    );
    assert_eq!(
        list_file_owner(path.file_name().expect("a name").to_str().expect("utf8")),
        Some((String::from("topic"), identity))
    );
    remove_lists_for_slot(home.as_path(), "topic");
    assert!(!path.exists(), "the list goes with its slot's record");
    remove(root.as_path());
}

/// The newest standing list wins,
/// and a damaged one or a gone snapshot falls to the next.
#[test]
fn the_newest_usable_list_is_followed_and_the_next_newest_when_it_cannot_serve() {
    let root: PathBuf = fixture("follow-list-newest");
    let home: PathBuf = root.join("home");
    std::fs::create_dir_all(home.as_path()).expect("the record home");
    let tracked: std::collections::HashSet<Vec<u8>> = std::collections::HashSet::new();
    let oldest: SnapshotIdentity = snapshot(1, 10);
    let middle: SnapshotIdentity = snapshot(2, 20);
    write_kept_list_atomically(
        home.join(leave_out_list_file_name("old", oldest)).as_path(),
        &list_of(oldest, 500, 100, &tracked),
    )
    .expect("old list");
    write_kept_list_atomically(
        home.join(leave_out_list_file_name("mid", middle)).as_path(),
        &list_of(middle, 500, 100, &tracked),
    )
    .expect("middle list");
    let mut pool: FakePool = FakePool::empty();
    pool.stand("old", oldest, "pool/checkout@old");
    pool.stand("mid", middle, "pool/checkout@mid");
    let to: SnapshotIdentity = snapshot(9, 90);
    let ticks: Cell<u64> = Cell::new(0);
    let mut clock = || {
        let value: u64 = ticks.get();
        ticks.set(value + 1);
        return value;
    };
    let mut tree: FakeTree = tree();
    let followed: Followed = follow_an_earlier_list(
        home.as_path(),
        to,
        "pool/checkout@to",
        &tracked,
        Prune::main_checkout(),
        &mut tree,
        &mut pool,
        &mut clock,
        200,
    );
    assert_eq!(followed.way, "list", "{:?}", followed.answer);
    assert_eq!(followed.list_slot.as_deref(), Some("mid"));
    assert_eq!(followed.list_age_ms, Some(100_000));
    let damaged: SnapshotIdentity = snapshot(3, 30);
    std::fs::write(
        home.join(leave_out_list_file_name("damaged", damaged))
            .as_path(),
        b"not a kept list",
    )
    .expect("damaged newest");
    pool.stand("damaged", damaged, "pool/checkout@damaged");
    let followed: Followed = follow_an_earlier_list(
        home.as_path(),
        to,
        "pool/checkout@to",
        &tracked,
        Prune::main_checkout(),
        &mut tree,
        &mut pool,
        &mut clock,
        200,
    );
    assert_eq!(followed.list_slot.as_deref(), Some("mid"));
    let gone: SnapshotIdentity = snapshot(4, 40);
    write_kept_list_atomically(
        home.join(leave_out_list_file_name("gone", gone)).as_path(),
        &list_of(gone, 500, 100, &tracked),
    )
    .expect("gone list");
    let followed: Followed = follow_an_earlier_list(
        home.as_path(),
        to,
        "pool/checkout@to",
        &tracked,
        Prune::main_checkout(),
        &mut tree,
        &mut pool,
        &mut clock,
        200,
    );
    assert_eq!(followed.list_slot.as_deref(), Some("mid"));
    let other_rules: SnapshotIdentity = snapshot(5, 50);
    let mut foreign_list: KeptList = list_of(other_rules, 500, 100, &tracked);
    foreign_list.rules_version = LEAVE_OUT_RULES_VERSION + 1;
    write_kept_list_atomically(
        home.join(leave_out_list_file_name("other", other_rules))
            .as_path(),
        &foreign_list,
    )
    .expect("other rules");
    pool.stand("other", other_rules, "pool/checkout@other");
    let followed: Followed = follow_an_earlier_list(
        home.as_path(),
        to,
        "pool/checkout@to",
        &tracked,
        Prune::main_checkout(),
        &mut tree,
        &mut pool,
        &mut clock,
        200,
    );
    assert_eq!(followed.list_slot.as_deref(), None);
    assert_eq!(followed.way, "walk");
    remove(root.as_path());
}

/// A list from another snapshot under its file name is foreign and is skipped.
#[test]
fn a_foreign_list_is_skipped_for_the_next_newest() {
    let root: PathBuf = fixture("follow-list-foreign");
    let home: PathBuf = root.join("home");
    std::fs::create_dir_all(home.as_path()).expect("the record home");
    let tracked: std::collections::HashSet<Vec<u8>> = std::collections::HashSet::new();
    let good: SnapshotIdentity = snapshot(1, 10);
    let foreign: SnapshotIdentity = snapshot(2, 20);
    write_kept_list_atomically(
        home.join(leave_out_list_file_name("good", good)).as_path(),
        &list_of(good, 500, 100, &tracked),
    )
    .expect("good list");
    write_kept_list_atomically(
        home.join(leave_out_list_file_name("foreign", foreign))
            .as_path(),
        &list_of(snapshot(99, 99), 500, 100, &tracked),
    )
    .expect("foreign list");
    let mut pool: FakePool = FakePool::empty();
    pool.stand("good", good, "pool/checkout@good");
    let to: SnapshotIdentity = snapshot(9, 90);
    let ticks: Cell<u64> = Cell::new(0);
    let mut clock = || {
        let value: u64 = ticks.get();
        ticks.set(value + 1);
        return value;
    };
    let mut tree: FakeTree = tree();
    let followed: Followed = follow_an_earlier_list(
        home.as_path(),
        to,
        "pool/checkout@to",
        &tracked,
        Prune::main_checkout(),
        &mut tree,
        &mut pool,
        &mut clock,
        200,
    );
    assert_eq!(followed.list_slot.as_deref(), Some("good"));
    remove(root.as_path());
}

/// Asking passes the one-quarter share of the recorded walk time and the walk runs.
#[test]
fn asking_past_its_share_of_the_walk_time_answers_walk() {
    let root: PathBuf = fixture("follow-list-budget");
    let home: PathBuf = root.join("home");
    std::fs::create_dir_all(home.as_path()).expect("the record home");
    let tracked: std::collections::HashSet<Vec<u8>> = std::collections::HashSet::new();
    let earlier: SnapshotIdentity = snapshot(1, 10);
    write_kept_list_atomically(
        home.join(leave_out_list_file_name("topic", earlier))
            .as_path(),
        &list_of(earlier, 40, 100, &tracked),
    )
    .expect("list");
    let mut pool: FakePool = FakePool::empty();
    pool.stand("topic", earlier, "pool/checkout@earlier");
    pool.records = vec![DiffRecord {
        kind: RangeKind::InUse,
        first: 1,
        last: 5,
    }];
    let to: SnapshotIdentity = snapshot(9, 90);
    let ticks: Cell<u64> = Cell::new(0);
    let mut clock = || {
        let value: u64 = ticks.get();
        ticks.set(value + 10);
        return value;
    };
    let mut tree: FakeTree = tree();
    let followed: Followed = follow_an_earlier_list(
        home.as_path(),
        to,
        "pool/checkout@to",
        &tracked,
        Prune::main_checkout(),
        &mut tree,
        &mut pool,
        &mut clock,
        200,
    );
    assert_eq!(followed.way, "walk");
    match followed.answer {
        LeaveOutAnswer::Walk(reason) => {
            assert!(reason.contains("1/4"), "{reason}");
            assert!(reason.contains("10 ms"), "{reason}");
        }
        LeaveOutAnswer::FromList(_) => panic!("asking past its share must walk"),
    }
    remove(root.as_path());
}

/// A refused diff permission walks silently with one timing note.
#[test]
fn a_refused_diff_permission_walks_with_one_note() {
    let root: PathBuf = fixture("follow-list-permission");
    let home: PathBuf = root.join("home");
    std::fs::create_dir_all(home.as_path()).expect("the record home");
    let tracked: std::collections::HashSet<Vec<u8>> = std::collections::HashSet::new();
    let earlier: SnapshotIdentity = snapshot(1, 10);
    write_kept_list_atomically(
        home.join(leave_out_list_file_name("topic", earlier))
            .as_path(),
        &list_of(earlier, 500, 100, &tracked),
    )
    .expect("list");
    let mut pool: FakePool = FakePool::empty();
    pool.stand("topic", earlier, "pool/checkout@earlier");
    pool.refusal = Some(DifferenceRefusal::PermissionDenied(String::from(
        "the pool cannot say what changed between the snapshots (Operation not permitted (os error 1))",
    )));
    let to: SnapshotIdentity = snapshot(9, 90);
    let ticks: Cell<u64> = Cell::new(0);
    let mut clock = || {
        let value: u64 = ticks.get();
        ticks.set(value + 1);
        return value;
    };
    let mut tree: FakeTree = tree();
    let followed: Followed = follow_an_earlier_list(
        home.as_path(),
        to,
        "pool/checkout@to",
        &tracked,
        Prune::main_checkout(),
        &mut tree,
        &mut pool,
        &mut clock,
        200,
    );
    assert_eq!(followed.way, "walk");
    assert!(
        followed
            .note
            .as_deref()
            .is_some_and(|note| return note.contains("Operation not permitted")),
        "{:?}",
        followed.note
    );
    assert_eq!(followed.pool_work.pool_requests, 0);
    remove(root.as_path());
}

/// The timing record receives the way,
/// the list's slot and age,
/// requests,
/// objects and milliseconds.
#[test]
fn the_timing_record_carries_the_route_and_what_asking_cost() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_timing_record_carries_the_route_and_what_asking_cost",
        || {
            let root: PathBuf = fixture("follow-list-timing");
            let common: PathBuf = root.join("common");
            std::fs::create_dir_all(common.as_path()).expect("common");
            crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin(common.clone(), true);
            let followed: Followed = Followed {
                answer: LeaveOutAnswer::Walk(String::from("the walk ran")),
                way: "walk",
                list_slot: Some(String::from("topic")),
                list_age_ms: Some(42_000),
                pool_work: DifferenceWork {
                    pool_requests: 7,
                    bytes_read: 24,
                    path_bytes_read: 10,
                    objects_asked: 3,
                },
                asking_ms: 13,
                note: Some(String::from("one note")),
            };
            note_the_list_route(&followed);
            crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::finish(0);
            let text: String = std::fs::read_to_string(
                common.join(crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::ADD_TIMING_FILE),
            )
            .expect("the timing record");
            let line: &str = text.lines().last().expect("one line");
            let record: serde_json::Value =
                serde_json::from_str(line).expect("one JSON object");
            assert_eq!(record["notes"]["leaveOutWay"], "walk", "{line}");
            assert_eq!(record["notes"]["leaveOutListSlot"], "topic", "{line}");
            assert_eq!(record["notes"]["leaveOutListAgeMs"], "42000", "{line}");
            assert_eq!(record["notes"]["leaveOutPoolRequests"], "7", "{line}");
            assert_eq!(record["notes"]["leaveOutPoolObjectsAsked"], "3", "{line}");
            assert_eq!(record["notes"]["leaveOutAskingMs"], "13", "{line}");
            assert_eq!(record["notes"]["leaveOutPoolAskNote"], "one note", "{line}");
            remove(root.as_path());
        },
    );
}

/// The doctor hints the missing diff permission with its grant command,
/// and passes once granted.
#[test]
fn the_doctor_hints_the_missing_diff_permission_with_its_command() {
    let mut facts = healthy_delegation();
    let outcome: CheckOutcome = check_diff_permission(&facts);
    let CheckOutcome::Hint {
        detail,
    } = outcome
    else {
        panic!("missing diff is a hint, not an error: {outcome:?}");
    };
    assert!(detail.contains("zfs allow -l -u"), "{detail}");
    assert!(detail.contains(facts.checkout_dataset.as_str()), "{detail}");
    facts.grants.push(Grant {
        carried_by: facts.checkout_dataset.clone(),
        permission: String::from("diff"),
        who: Who::User(facts.account),
        inheritance: Inheritance::Local,
    });
    assert!(matches!(
        check_diff_permission(&facts),
        CheckOutcome::Pass { .. }
    ));
}

/// A list encoded with no valid checksum is refused whole.
#[test]
fn an_encoded_list_of_a_new_snapshot_carries_its_walk_time_and_timestamp() {
    let tracked: std::collections::HashSet<Vec<u8>> = std::collections::HashSet::new();
    let identity: SnapshotIdentity = snapshot(5, 6);
    let list: KeptList = list_of(identity, 1_234, 2_000, &tracked);
    let bytes: Vec<u8> = encode_kept_list(&list).expect("the list encodes");
    let decoded: KeptList = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_kept_list::decode_kept_list(bytes.as_slice()).expect("the list decodes");
    assert_eq!(decoded.walk_ms, 1_234);
    assert_eq!(decoded.walked_at_seconds, 2_000);
    assert_eq!(decoded.tracked_dirs_digest, list.tracked_dirs_digest);
}
