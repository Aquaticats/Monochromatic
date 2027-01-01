//! Controls of the finished records' sweep:
//! the bounded slice and its counts,
//! the clock a record is aged by,
//! two sweeps at once,
//! and a sweep killed in the middle.

use super::*;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::fs::File;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// A record of one kind whose worktree is `repository`.
fn item_of(
    kind: WorkKind,
    repository: &Path,
    number: usize,
) -> WorkItem {
    return WorkItem {
        kind,
        repository: repository.to_path_buf(),
        git_dir: PathBuf::from("/fixture/common"),
        branch_ref: String::from("refs/heads/main"),
        oid: format!("{number:040x}"),
        parent: String::from("p"),
        created: String::from("2026-12-25T00:00:00.000Z"),
        tries: 0,
        transport: false,
    };
}

/// One kind's share of the real checkout's finished records on 2026-12-25.
/// Why:
///   The first pass after an installation meets the whole folder at once,
///   and this control counts what that pass costs without timing it.
const REAL_SHARES: &[(WorkKind, usize)] = &[
    (WorkKind::Push, 14_383),
    (WorkKind::Maintenance, 10_343),
    (WorkKind::Review, 10_180),
    (WorkKind::Relink, 7_831),
    (WorkKind::Prewarm, 5_310),
    (WorkKind::SubvolumeDelete, 3_789),
    (WorkKind::LandedSweep, 2_625),
    (WorkKind::Trash, 2_416),
];

/// A slice of the real folder's size.
const REAL_SLICE: usize = 4_096;

/// The moment `seconds` after the epoch.
fn at(seconds: u64) -> SystemTime {
    return UNIX_EPOCH + Duration::from_secs(seconds);
}

/// Write one finished record into the work directory's `done` folder,
/// with its file time set to `modified`.
fn write_done(
    work: &Path,
    item: &WorkItem,
    text: &str,
    modified: SystemTime,
) {
    let folder: PathBuf = state_directory(work, DONE);
    std::fs::create_dir_all(folder.as_path()).expect("the done folder");
    let path: PathBuf = folder.join(item.id());
    std::fs::write(path.as_path(), text).expect("the record");
    let file: File = File::options()
        .write(true)
        .open(path.as_path())
        .expect("the record opens");
    file.set_modified(modified).expect("the record's time");
}

/// A reading of the clocks on boot `boot`,
/// `monotonic` milliseconds in,
/// at wall second `wall`.
fn reading(
    boot: &str,
    monotonic_millis: u64,
    wall: u64,
) -> ClaimTime {
    return ClaimTime::from_parts(
        boot,
        Duration::from_millis(monotonic_millis),
        Duration::from_secs(wall),
    );
}

/// The boot every reading of these controls belongs to,
/// thirty-two hexadecimal digits as a recorded boot ID is.
fn this_boot() -> String {
    return String::from("a").repeat(32);
}

#[test]
fn a_slice_reads_only_its_bounded_batch_and_counts_its_work() {
    let root: PathBuf = fixture("finished-sweep-slices");
    let git_dir: PathBuf = root.join("git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let repository: PathBuf = root.join("worktrees/gone");
    let planted: usize = 12;
    let old: SystemTime = at(500_000);
    for number in 0..planted {
        let item: WorkItem = item_of(WorkKind::Relink, repository.as_path(), number);
        write_done(work.as_path(), &item, item.encode().as_str(), old);
    }
    let mut sweep: FinishedRecordsSweep =
        FinishedRecordsSweep::begin(work.as_path()).expect("a done folder to sweep");
    let now: ClaimTime = reading(this_boot().as_str(), 1_000, 1_000_000);
    let wall_now: SystemTime = at(1_000_000);
    let first: FinishedSlice = sweep.slice(5, &now, wall_now);
    assert_eq!(
        (
            first.entries,
            first.opens,
            first.stats,
            first.removals,
            first.ended
        ),
        (5, 5, 5, 5, false),
        "the first slice handles only its five records"
    );
    let second: FinishedSlice = sweep.slice(5, &now, wall_now);
    assert_eq!(
        (
            second.entries,
            second.opens,
            second.stats,
            second.removals,
            second.ended
        ),
        (5, 5, 5, 5, false),
        "the second slice handles only the next five records"
    );
    let last: FinishedSlice = sweep.slice(5, &now, wall_now);
    assert_eq!(
        (
            last.entries,
            last.opens,
            last.stats,
            last.removals,
            last.ended
        ),
        (2, 2, 2, 2, true),
        "the last slice handles the two records left"
    );
    assert_eq!(
        first.entries + second.entries + last.entries,
        planted,
        "the slices read every record once"
    );
    assert!(
        std::fs::read_dir(state_directory(work.as_path(), DONE))
            .expect("the done folder")
            .next()
            .is_none(),
        "every old record went"
    );
    remove(root.as_path());
}

#[test]
fn a_young_record_a_living_command_waits_for_stays_without_an_open() {
    let root: PathBuf = fixture("finished-sweep-young");
    let git_dir: PathBuf = root.join("git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let item: WorkItem = item_of(WorkKind::Push, root.as_path(), 0);
    write_done(work.as_path(), &item, item.encode().as_str(), at(1_000_000));
    let now: ClaimTime = reading(this_boot().as_str(), 1_000, 1_000_000);
    let removed: Vec<String> = sweep_finished_records(work.as_path(), &now, at(1_000_000));
    assert!(removed.is_empty(), "a young record stays");
    assert!(
        state_directory(work.as_path(), DONE)
            .join(item.id())
            .is_file(),
        "the record of work a command still waits for is there"
    );
    remove(root.as_path());
}

#[test]
fn a_wall_clock_that_steps_forward_removes_nothing_of_this_boot() {
    let root: PathBuf = fixture("finished-sweep-clock-forward");
    let git_dir: PathBuf = root.join("git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let item: WorkItem = item_of(WorkKind::Push, root.as_path(), 0);
    let settled: ClaimTime = reading(this_boot().as_str(), 1_000, 1_000_000);
    let stamped: String = WorkItem::with_settled_reading(item.encode().as_str(), &settled);
    write_done(work.as_path(), &item, stamped.as_str(), at(500_000));
    let jumped: ClaimTime = reading(this_boot().as_str(), 1_010, 1_000_000 + 864_000);
    let wall_jumped: SystemTime = at(1_000_000 + 864_000);
    let mut sweep: FinishedRecordsSweep =
        FinishedRecordsSweep::begin(work.as_path()).expect("a done folder to sweep");
    let slice: FinishedSlice = sweep.slice(10, &jumped, wall_jumped);
    assert_eq!(
        (slice.opens, slice.removals),
        (1, 0),
        "the wall clock's jump does not remove a record settled seconds ago"
    );
    assert!(
        state_directory(work.as_path(), DONE)
            .join(item.id())
            .is_file(),
        "the record stays"
    );
    let later: ClaimTime = ClaimTime::from_parts(
        this_boot().as_str(),
        Duration::from_millis(1_010 + A_FINISHED_PUSH_RECORD_IS_KEPT.as_millis() as u64 + 1_000),
        Duration::from_secs(1_000_000 + 864_000),
    );
    let removed: Vec<String> = sweep_finished_records(work.as_path(), &later, wall_jumped);
    assert_eq!(
        removed,
        vec![item.id()],
        "once the monotonic clock passes the age the record goes"
    );
    remove(root.as_path());
}

#[test]
fn a_wall_clock_that_steps_back_removes_nothing_and_opens_nothing() {
    let root: PathBuf = fixture("finished-sweep-clock-back");
    let git_dir: PathBuf = root.join("git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let item: WorkItem = item_of(WorkKind::Review, root.as_path(), 0);
    write_done(work.as_path(), &item, item.encode().as_str(), at(1_000_000));
    let stepped_back: ClaimTime = reading(this_boot().as_str(), 1_000, 400_000);
    let mut sweep: FinishedRecordsSweep =
        FinishedRecordsSweep::begin(work.as_path()).expect("a done folder to sweep");
    let slice: FinishedSlice = sweep.slice(10, &stepped_back, at(400_000));
    assert_eq!(
        (slice.opens, slice.removals),
        (0, 0),
        "a clock that stepped back removes no record"
    );
    assert!(
        state_directory(work.as_path(), DONE)
            .join(item.id())
            .is_file(),
        "the record stays"
    );
    remove(root.as_path());
}

#[test]
fn two_services_sweeping_at_once_remove_every_old_record_once() {
    let root: PathBuf = fixture("finished-sweep-two");
    let git_dir: PathBuf = root.join("git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let planted: usize = 12;
    for number in 0..planted {
        let item: WorkItem = item_of(WorkKind::Maintenance, root.as_path(), number);
        write_done(work.as_path(), &item, item.encode().as_str(), at(500_000));
    }
    let now: ClaimTime = reading(this_boot().as_str(), 1_000, 1_000_000);
    let mut first: FinishedRecordsSweep =
        FinishedRecordsSweep::begin(work.as_path()).expect("a done folder to sweep");
    let mut second: FinishedRecordsSweep =
        FinishedRecordsSweep::begin(work.as_path()).expect("a done folder to sweep");
    let mut removed: Vec<String> = Vec::new();
    loop {
        let a: FinishedSlice = first.slice(3, &now, at(1_000_000));
        let b: FinishedSlice = second.slice(3, &now, at(1_000_000));
        removed.extend(a.removed);
        removed.extend(b.removed);
        if a.ended && b.ended {
            break;
        }
    }
    assert_eq!(
        removed.len(),
        planted,
        "every old record was removed exactly once between the two"
    );
    assert!(
        std::fs::read_dir(state_directory(work.as_path(), DONE))
            .expect("the done folder")
            .next()
            .is_none(),
        "the folder is empty"
    );
    remove(root.as_path());
}

#[test]
fn a_sweep_dropped_in_the_middle_is_finished_by_the_next_pass() {
    let root: PathBuf = fixture("finished-sweep-kill");
    let git_dir: PathBuf = root.join("git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let planted: usize = 10;
    for number in 0..planted {
        let item: WorkItem = item_of(WorkKind::Trash, root.as_path(), number);
        write_done(work.as_path(), &item, item.encode().as_str(), at(500_000));
    }
    let now: ClaimTime = reading(this_boot().as_str(), 1_000, 1_000_000);
    let mut killed: FinishedRecordsSweep =
        FinishedRecordsSweep::begin(work.as_path()).expect("a done folder to sweep");
    let part: FinishedSlice = killed.slice(4, &now, at(1_000_000));
    assert_eq!(part.removals, 4, "the killed pass removed four records");
    drop(killed);
    let rest: Vec<String> = sweep_finished_records(work.as_path(), &now, at(1_000_000));
    assert_eq!(
        rest.len(),
        planted - part.removals,
        "the next pass removes what the killed pass left"
    );
    assert!(
        std::fs::read_dir(state_directory(work.as_path(), DONE))
            .expect("the done folder")
            .next()
            .is_none(),
        "the folder is empty"
    );
    remove(root.as_path());
}

#[test]
fn a_record_settled_through_a_claim_carries_the_reading_it_was_settled_by() {
    let root: PathBuf = fixture("finished-sweep-settled-stamp");
    let git_dir: PathBuf = root.join("git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let item: WorkItem = item_of(WorkKind::Push, root.as_path(), 0);
    let claimed: PathBuf = state_directory(work.as_path(), crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::CLAIMED);
    std::fs::create_dir_all(claimed.as_path()).expect("the claimed folder");
    std::fs::create_dir_all(state_directory(work.as_path(), DONE)).expect("the done folder");
    let claim_name: String = format!(
        "{}~abc~{}",
        item.id(),
        reading(this_boot().as_str(), 900, 900_000).encode()
    );
    std::fs::write(claimed.join(claim_name.as_str()).as_path(), item.encode())
        .expect("the claimed record");
    crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_settling::settle_named(work.as_path(), claim_name.as_str(), DONE)
        .expect("the settlement");
    let text: String =
        std::fs::read_to_string(state_directory(work.as_path(), DONE).join(item.id()))
            .expect("the done record");
    assert!(
        WorkItem::settled_at_of(text.as_str()).is_some(),
        "a record settled through a claim carries its settlement reading"
    );
    remove(root.as_path());
}

#[test]
fn the_first_pass_over_the_real_folders_size_counts_its_slices_opens_stats_and_removals() {
    let root: PathBuf = fixture("finished-sweep-real-size");
    let git_dir: PathBuf = root.join("git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let repository: PathBuf = root.join("worktrees/gone");
    let old: SystemTime = at(500_000);
    let mut planted: usize = 0;
    for (kind, count) in REAL_SHARES {
        for number in 0..*count {
            let item: WorkItem = item_of(*kind, repository.as_path(), planted + number);
            write_done(work.as_path(), &item, item.encode().as_str(), old);
        }
        planted += *count;
    }
    let now: ClaimTime = reading(this_boot().as_str(), 1_000, 1_000_000);
    let wall_now: SystemTime = at(1_000_000);
    let mut sweep: FinishedRecordsSweep =
        FinishedRecordsSweep::begin(work.as_path()).expect("a done folder to sweep");
    let mut slices: usize = 0;
    let mut entries: usize = 0;
    let mut opens: usize = 0;
    let mut stats: usize = 0;
    let mut removals: usize = 0;
    loop {
        let slice: FinishedSlice = sweep.slice(REAL_SLICE, &now, wall_now);
        slices += 1;
        assert!(slice.entries <= REAL_SLICE, "a slice is bounded");
        entries += slice.entries;
        opens += slice.opens;
        stats += slice.stats;
        removals += slice.removals;
        if slice.ended {
            break;
        }
        assert_eq!(
            slice.entries, REAL_SLICE,
            "every slice but the last is full"
        );
    }
    assert_eq!(entries, planted, "the pass meets every record once");
    assert_eq!(opens, planted, "the pass opens each old record once");
    assert_eq!(stats, planted, "the pass states each record once");
    assert_eq!(removals, planted, "the pass removes every old record once");
    assert_eq!(
        slices,
        planted.div_ceil(REAL_SLICE),
        "the pass takes the fewest bounded slices"
    );
    remove(root.as_path());
}

#[test]
fn every_kind_names_its_own_age() {
    for kind in [
        WorkKind::Review,
        WorkKind::Push,
        WorkKind::Maintenance,
        WorkKind::Trash,
        WorkKind::Prewarm,
        WorkKind::Relink,
        WorkKind::SubvolumeDelete,
        WorkKind::SnapshotAhead,
        WorkKind::LandedSweep,
    ] {
        assert_eq!(
            age_of_finished_record(kind),
            A_FINISHED_RECORD_IS_READ,
            "kind {} is kept for its longest reader's wait",
            kind.name()
        );
    }
}
