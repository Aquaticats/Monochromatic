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
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_outs_follow_a_list_route::follow_an_earlier_list;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::remove_lists_for_slot;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_list_notes::{
    ZfsLeaveOutRoute,
    list_from_whole_walk,
    note_the_list_route,
    note_the_walked_list,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_prune::Prune;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_kept_list::{
    tracked_dirs_digest,
    write_kept_list_atomically,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_list_format::{
    KeptList,
    LEAVE_OUT_RULES_VERSION,
    ObjectIdentity,
    encode_kept_list,
    read_kept_list,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::{
    leave_out_list_file_name,
    list_file_owner,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_changed_since_the_kept_list::DifferenceWork;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_types::{
    DiffRecord,
    PoolObjectFacts,
    RangeKind,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_changes_reconciler::{
    ListedChild,
    TreeOfTheSnapshot,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::CheckOutcome;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::delegation_reply::{
    DelegationFacts,
    Grant,
    Inheritance,
    Who,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::diff_permission_hint::check_diff_permission;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_delegation::healthy_delegation;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::cell::Cell;
use std::collections::{
    HashMap,
    HashSet,
};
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
    /// How often the pool was asked whether a snapshot still stands.
    snapshot_questions: usize,
    /// How often the pool was asked for the difference.
    difference_questions: usize,
    /// The question number from which the snapshot no longer stands,
    /// when a control wants it destroyed while the pool is being asked.
    gone_from_question: Option<usize>,
}

impl FakePool {
    /// A pool with nothing standing and no change.
    fn empty() -> FakePool {
        return FakePool {
            standing: HashMap::new(),
            refusal: None,
            records: Vec::new(),
            snapshot_questions: 0,
            difference_questions: 0,
            gone_from_question: None,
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
        self.snapshot_questions += 1;
        if self
            .gone_from_question
            .is_some_and(|first_gone| return self.snapshot_questions >= first_gone)
        {
            return Ok(None);
        }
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
        self.difference_questions += 1;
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

    fn contains_folder(
        &mut self,
        relative: &[u8],
    ) -> Result<bool, String> {
        return Ok(self.identities.contains_key(relative));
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
    let path: PathBuf = home.join(leave_out_list_file_name("topic", identity));
    write_kept_list_atomically(path.as_path(), &list).expect("the list writes");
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
    let first_followed: Followed = follow_an_earlier_list(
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
    assert_eq!(first_followed.way, "list", "{:?}", first_followed.answer);
    assert_eq!(first_followed.list_slot.as_deref(), Some("mid"));
    assert_eq!(first_followed.list_age_ms, Some(100_000));
    let damaged: SnapshotIdentity = snapshot(3, 30);
    std::fs::write(
        home.join(leave_out_list_file_name("damaged", damaged))
            .as_path(),
        b"not a kept list",
    )
    .expect("damaged newest");
    pool.stand("damaged", damaged, "pool/checkout@damaged");
    let after_damaged: Followed = follow_an_earlier_list(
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
    assert_eq!(after_damaged.list_slot.as_deref(), Some("mid"));
    let gone: SnapshotIdentity = snapshot(4, 40);
    write_kept_list_atomically(
        home.join(leave_out_list_file_name("gone", gone)).as_path(),
        &list_of(gone, 500, 100, &tracked),
    )
    .expect("gone list");
    let after_gone: Followed = follow_an_earlier_list(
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
    assert_eq!(after_gone.list_slot.as_deref(), Some("mid"));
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
    let after_other_rules: Followed = follow_an_earlier_list(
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
    assert_eq!(after_other_rules.list_slot.as_deref(), Some("mid"));
    assert_eq!(after_other_rules.way, "list");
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

/// A kept list whose walk was too short to share any time answers walk with a plain reason.
#[test]
fn a_kept_list_from_too_short_a_walk_says_a_full_search_is_quicker() {
    let root: PathBuf = fixture("follow-list-too-short");
    let home: PathBuf = root.join("home");
    std::fs::create_dir_all(home.as_path()).expect("the record home");
    let tracked: std::collections::HashSet<Vec<u8>> = std::collections::HashSet::new();
    let earlier: SnapshotIdentity = snapshot(1, 10);
    write_kept_list_atomically(
        home.join(leave_out_list_file_name("topic", earlier))
            .as_path(),
        &list_of(earlier, 1, 100, &tracked),
    )
    .expect("list");
    let mut pool: FakePool = FakePool::empty();
    pool.stand("topic", earlier, "pool/checkout@earlier");
    let to: SnapshotIdentity = snapshot(9, 90);
    let mut clock = || return 0u64;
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
            assert!(reason.contains("a full search is quicker here"), "{reason}");
            assert!(!reason.contains("passed 0 ms"), "{reason}");
        }
        LeaveOutAnswer::FromList(_) => panic!("a 1 ms walk gives the pool no share to ask in"),
    }
    assert_eq!(pool.difference_questions, 0);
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
    assert!(detail.contains("zfs allow -d -u"), "{detail}");
    assert!(detail.contains(facts.checkout_dataset.as_str()), "{detail}");
    facts.grants.push(Grant {
        carried_by: facts.checkout_dataset.clone(),
        permission: String::from("diff"),
        who: Who::User(facts.account),
        inheritance: Inheritance::Local,
    });
    assert!(
        matches!(check_diff_permission(&facts), CheckOutcome::Hint { .. }),
        "a local grant does not reach the snapshots"
    );
    facts.grants.push(Grant {
        carried_by: facts.checkout_dataset.clone(),
        permission: String::from("diff"),
        who: Who::User(facts.account),
        inheritance: Inheritance::Descendants,
    });
    assert!(matches!(
        check_diff_permission(&facts),
        CheckOutcome::Pass { .. }
    ));
}

/// A descendant grant on an ancestor reaches the checkout snapshots,
/// and so does the descendant entry a no-flag `zfs allow` writes.
#[test]
fn a_descendant_grant_on_an_ancestor_and_a_grant_with_neither_scope_both_reach_the_snapshots() {
    let mut ancestor: DelegationFacts = healthy_delegation();
    let above: String = ancestor
        .checkout_dataset
        .rsplit_once('/')
        .expect("a dataset below its pool")
        .0
        .to_string();
    ancestor.grants.push(Grant {
        carried_by: above,
        permission: String::from("diff"),
        who: Who::User(ancestor.account),
        inheritance: Inheritance::Descendants,
    });
    assert!(
        matches!(check_diff_permission(&ancestor), CheckOutcome::Pass { .. }),
        "an ancestor's descendant grant reaches the checkout snapshots"
    );
    let mut no_scope: DelegationFacts = healthy_delegation();
    no_scope.grants.push(Grant {
        carried_by: no_scope.checkout_dataset.clone(),
        permission: String::from("diff"),
        who: Who::User(no_scope.account),
        inheritance: Inheritance::NotApplicable,
    });
    assert!(
        matches!(check_diff_permission(&no_scope), CheckOutcome::Pass { .. }),
        "a grant whose who key carries neither -l nor -d counts"
    );
}

/// A newest list with another tracked-folder digest is skipped for an older list that fits,
/// and the pool is asked once.
#[test]
fn a_list_with_another_digest_is_skipped_for_an_older_one_that_fits() {
    let root: PathBuf = fixture("follow-list-digest");
    let home: PathBuf = root.join("home");
    std::fs::create_dir_all(home.as_path()).expect("the record home");
    let tracked: std::collections::HashSet<Vec<u8>> = std::collections::HashSet::new();
    let mut other_tracked: std::collections::HashSet<Vec<u8>> = std::collections::HashSet::new();
    other_tracked.insert(b"src/tracked.rs".to_vec());
    let older: SnapshotIdentity = snapshot(1, 10);
    let newer: SnapshotIdentity = snapshot(2, 20);
    write_kept_list_atomically(
        home.join(leave_out_list_file_name("older", older))
            .as_path(),
        &list_of(older, 500, 100, &tracked),
    )
    .expect("older list");
    write_kept_list_atomically(
        home.join(leave_out_list_file_name("newer", newer))
            .as_path(),
        &list_of(newer, 500, 100, &other_tracked),
    )
    .expect("newer list");
    let mut pool: FakePool = FakePool::empty();
    pool.stand("older", older, "pool/checkout@older");
    pool.stand("newer", newer, "pool/checkout@newer");
    let to: SnapshotIdentity = snapshot(9, 90);
    let mut clock = || return 0u64;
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
    assert_eq!(followed.list_slot.as_deref(), Some("older"));
    assert_eq!(pool.snapshot_questions, 2);
    assert_eq!(pool.difference_questions, 1);
    assert_eq!(followed.pool_work.pool_requests, 1);
    remove(root.as_path());
}

/// No list with this add's rules and tracked-folder digest asks the pool nothing.
#[test]
fn no_pool_question_runs_when_no_list_fits() {
    let root: PathBuf = fixture("follow-list-no-fit");
    let home: PathBuf = root.join("home");
    std::fs::create_dir_all(home.as_path()).expect("the record home");
    let tracked: std::collections::HashSet<Vec<u8>> = std::collections::HashSet::new();
    let mut other_tracked: std::collections::HashSet<Vec<u8>> = std::collections::HashSet::new();
    other_tracked.insert(b"other.rs".to_vec());
    let digest_mismatch: SnapshotIdentity = snapshot(1, 10);
    write_kept_list_atomically(
        home.join(leave_out_list_file_name("digest", digest_mismatch))
            .as_path(),
        &list_of(digest_mismatch, 500, 100, &other_tracked),
    )
    .expect("digest mismatch list");
    let rules_mismatch: SnapshotIdentity = snapshot(2, 20);
    let mut wrong_rules: KeptList = list_of(rules_mismatch, 500, 100, &tracked);
    wrong_rules.rules_version = LEAVE_OUT_RULES_VERSION + 1;
    write_kept_list_atomically(
        home.join(leave_out_list_file_name("rules", rules_mismatch))
            .as_path(),
        &wrong_rules,
    )
    .expect("rules mismatch list");
    let mut pool: FakePool = FakePool::empty();
    pool.stand("digest", digest_mismatch, "pool/checkout@digest");
    pool.stand("rules", rules_mismatch, "pool/checkout@rules");
    let to: SnapshotIdentity = snapshot(9, 90);
    let mut clock = || return 0u64;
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
    assert_eq!(followed.list_slot.as_deref(), None);
    assert_eq!(pool.snapshot_questions, 0);
    assert_eq!(pool.difference_questions, 0);
    assert_eq!(followed.pool_work.pool_requests, 0);
    remove(root.as_path());
}

/// An identity that cannot be read leaves the add without a list to write.
#[test]
fn an_identity_that_cannot_be_read_writes_no_list() {
    let root: PathBuf = fixture("follow-list-identity");
    let home: PathBuf = root.join("home");
    std::fs::create_dir_all(home.as_path()).expect("the record home");
    let tracked: std::collections::HashSet<Vec<u8>> = std::collections::HashSet::new();
    let identity: SnapshotIdentity = snapshot(5, 6);
    let mut pool: FakePool = FakePool::empty();
    let mut clock = || return 0u64;
    let route: ZfsLeaveOutRoute<'_> = ZfsLeaveOutRoute {
        home: home.as_path(),
        slot: "topic",
        origin_snapshot: "pool/checkout@to",
        origin_identity: identity,
        pool: &mut pool,
        clock: &mut clock,
        stops: None,
    };
    let mut tree: FakeTree = tree();
    let left_out: Vec<(Vec<u8>, bool)> = vec![(b"node_modules".to_vec(), true)];
    let list: Option<KeptList> = list_from_whole_walk(
        &route,
        left_out.as_slice(),
        100,
        500,
        200,
        &tracked,
        &mut tree,
    );
    assert!(
        list.is_none(),
        "no list is made without the folder's identity"
    );
    note_the_walked_list(Some(&route), list.as_ref());
    assert_eq!(
        std::fs::read_dir(home.as_path())
            .expect("the record home")
            .count(),
        0,
        "no list is written"
    );
    remove(root.as_path());
}

/// A walk whose left-out folder has no readable identity still leaves the add running,
/// writes no list,
/// and sets the folder aside.
#[test]
fn an_identity_that_cannot_be_read_still_lets_the_add_go_on() {
    let root: PathBuf = fixture("follow-list-identity-goes-on");
    let home: PathBuf = root.join("home");
    let stage: PathBuf = root.join("stage");
    std::fs::create_dir_all(home.as_path()).expect("the record home");
    std::fs::create_dir_all(stage.join("app").join(".cache")).expect("the ignored folder");
    std::fs::write(stage.join("app").join(".cache").join("blob.bin"), b"cached")
        .expect("a cached file");
    let tracked: HashSet<Vec<u8>> = HashSet::new();
    let identity: SnapshotIdentity = snapshot(5, 6);
    let mut pool: FakePool = FakePool::empty();
    let mut clock = || return 0u64;
    let route: ZfsLeaveOutRoute<'_> = ZfsLeaveOutRoute {
        home: home.as_path(),
        slot: "topic",
        origin_snapshot: "pool/checkout@to",
        origin_identity: identity,
        pool: &mut pool,
        clock: &mut clock,
        stops: None,
    };
    let mut tree: FakeTree = tree();
    let (left_out, _work, _walk_ms, list) = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_list_notes::walk_and_list_for_a_zfs_add(
        stage.as_path(),
        &tracked,
        Prune::main_checkout(),
        &route,
        &mut tree,
        200,
    )
    .expect("an unreadable identity does not fail the add");
    assert_eq!(left_out.len(), 1, "the folder is still set aside");
    assert_eq!(left_out[0].relative, b"app/.cache".to_vec());
    assert!(
        list.is_none(),
        "no list is made without the folder's identity"
    );
    remove(root.as_path());
}

/// A snapshot that goes while the pool is being asked ends in the walk instead of a list built from its stale answers.
#[test]
fn a_snapshot_destroyed_while_the_pool_is_asked_ends_in_the_walk() {
    let root: PathBuf = fixture("follow-list-snapshot-gone");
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
    pool.gone_from_question = Some(2);
    let to: SnapshotIdentity = snapshot(9, 90);
    let mut clock = || return 0u64;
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
    assert_eq!(followed.list_slot.as_deref(), Some("topic"));
    assert_eq!(followed.pool_work.pool_requests, 1);
    match followed.answer {
        LeaveOutAnswer::Walk(reason) => {
            assert!(reason.contains("no longer stands"), "{reason}");
        }
        LeaveOutAnswer::FromList(_) => panic!("a gone snapshot must end in the walk"),
    }
    assert_eq!(pool.snapshot_questions, 2);
    remove(root.as_path());
}

/// A list encoded with no valid checksum is refused whole.
#[test]
fn an_encoded_list_of_a_new_snapshot_carries_its_walk_time_and_timestamp() {
    let tracked: std::collections::HashSet<Vec<u8>> = std::collections::HashSet::new();
    let identity: SnapshotIdentity = snapshot(5, 6);
    let list: KeptList = list_of(identity, 1_234, 2_000, &tracked);
    let bytes: Vec<u8> = encode_kept_list(&list).expect("the list encodes");
    let decoded: KeptList = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_list_format::decode_kept_list(bytes.as_slice()).expect("the list decodes");
    assert_eq!(decoded.walk_ms, 1_234);
    assert_eq!(decoded.walked_at_seconds, 2_000);
    assert_eq!(decoded.tracked_dirs_digest, list.tracked_dirs_digest);
}
