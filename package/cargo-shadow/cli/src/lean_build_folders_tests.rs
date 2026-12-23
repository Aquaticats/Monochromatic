//! The tests of the whole-folder step:
//! old folders go,
//! young folders stay while there is room,
//! too little room removes the oldest first and stops once room is restored,
//! a held build lock and a running program each keep a folder at any age,
//! and 10,000 fixture folders are judged and set aside in under a minute.

use std::{
    fs,
    fs::File,
    path::{
        Path,
        PathBuf,
    },
    process::{
        Child,
        Command,
        Stdio,
    },
    sync::{
        Arc,
        atomic::{
            AtomicUsize,
            Ordering,
        },
    },
    time::{
        Duration,
        Instant,
    },
};

use rustix::fs::{
    FlockOperation,
    flock,
};

use crate::lean_build_folders::{
    FOLDER_KEEP_CAUSES,
    FolderClaimDeleter,
    FolderCollection,
    FolderCollectionRequest,
    FolderKeepCause,
    FolderVerdict,
    RemovalReason,
    collect_build_folders,
    free_room_bound,
    start_build_folders,
};
use crate::lean_build_trees::{
    Tree,
    list_trees,
};
use crate::lean_guard::GuardEnvironment;
use crate::lean_identity::{
    Deadline,
    now_seconds,
};
use crate::lean_policy::{
    DAY_SECONDS,
    FREE_SPACE_BOUND_BYTES,
    GIB,
};
use crate::lean_removal::{
    TRASH_DIRECTORY_NAME,
    allocated_bytes_of,
    claim_into_trash,
    delete_claimed,
    item_of,
};
use crate::lean_test_support::{
    BUILD_LOCK,
    DAY,
    HOUR,
    a_deadline_that_does_not_pass,
    age_everything,
    make_tree,
    real_environment,
};
use crate::test_scratch::scratch;

/// A clock two days ahead of the real one:
/// a fresh fixture's status-change time is two days before this clock,
/// so an old fixture is old whichever of its times the reader takes.
fn test_now() -> i64 {
    return now_seconds() + 2 * DAY;
}

/// The drive size of these fixture tests:
/// four times the owner bound,
/// so the bound is the 344 GiB constant.
fn fixture_drive_size() -> u64 {
    return 4 * FREE_SPACE_BOUND_BYTES;
}

/// Every tree of a fixture base.
fn trees_of(base: &Path) -> Vec<Tree> {
    return list_trees(base, &a_deadline_that_does_not_pass())
        .expect("a fixture base is listed whole");
}

/// Runs the step with the given free-room reader,
/// clock and guard environment.
fn collect_with_environment(
    base: &Path,
    now: i64,
    free_room: impl FnMut() -> Option<u64> + Send + 'static,
    dry_run: bool,
    environment: &GuardEnvironment,
) -> FolderCollection {
    let trees: Vec<Tree> = trees_of(base);
    let mut log: Vec<String> = Vec::new();
    return collect_build_folders(
        FolderCollectionRequest {
            base,
            trees: &trees,
            age_bar_seconds: DAY_SECONDS,
            environment,
            now,
            drive_total_bytes: fixture_drive_size(),
            free_room: Box::new(free_room),
            dry_run,
            deadline: &Deadline::after(Duration::from_secs(120)),
            deleter: None,
        },
        &mut log,
    );
}

/// Runs the step with the real guard environment.
fn collect_with(
    base: &Path,
    now: i64,
    free_room: impl FnMut() -> Option<u64> + Send + 'static,
    dry_run: bool,
) -> FolderCollection {
    let environment: GuardEnvironment = real_environment();
    return collect_with_environment(base, now, free_room, dry_run, &environment);
}

/// The verdict one fixture folder got.
fn verdict_of(
    collection: &FolderCollection,
    folder: &Path,
) -> FolderVerdict {
    for outcome in &collection.outcomes {
        if outcome.folder == folder {
            return outcome.verdict.clone();
        }
    }
    panic!("no outcome for {}", folder.display());
}

/// A child that is stopped when the guard drops.
struct Sleeper {
    /// The child.
    child: Child,
}

impl Drop for Sleeper {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[test]
fn the_free_room_bound_is_344_gib_or_a_quarter_of_a_small_drive() {
    assert_eq!(free_room_bound(4 * FREE_SPACE_BOUND_BYTES), FREE_SPACE_BOUND_BYTES);
    let smaller: u64 = 4 * FREE_SPACE_BOUND_BYTES - GIB;
    assert_eq!(free_room_bound(smaller), smaller / 4);
}

#[test]
fn a_folder_not_built_for_a_day_goes_whatever_is_known_about_its_workspace() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let now: i64 = test_now();
    let alive: PathBuf = root.path().join("alive-workspace");
    fs::create_dir_all(&alive).expect("workspace");
    let tree: PathBuf = make_tree(&base, "ab/00000000000001", Some(&alive));
    age_everything(&tree, now - 2 * DAY);
    let generous: u64 = FREE_SPACE_BOUND_BYTES + GIB;
    let collection: FolderCollection =
        collect_with(&base, now, move || return Some(generous), false);
    assert!(!tree.exists(), "{collection:?}");
    assert_eq!(collection.removed_for_age, 1);
    assert!(
        matches!(
            verdict_of(&collection, &tree),
            FolderVerdict::Removed {
                reason: RemovalReason::OlderThanADay,
                bytes,
            } if bytes > 0
        ),
        "{collection:?}"
    );
    assert_eq!(collection.removed_for_room, 0);
    assert!(!base.join(TRASH_DIRECTORY_NAME).exists());
}

#[test]
fn a_younger_folder_stays_while_there_is_room() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let now: i64 = test_now();
    let tree: PathBuf = make_tree(&base, "ab/00000000000002", None);
    age_everything(&tree, now - HOUR);
    let generous: u64 = FREE_SPACE_BOUND_BYTES + GIB;
    let collection: FolderCollection =
        collect_with(&base, now, move || return Some(generous), false);
    assert!(tree.exists(), "{collection:?}");
    assert!(
        matches!(
            verdict_of(&collection, &tree),
            FolderVerdict::Keep(reason) if reason.cause == FolderKeepCause::WithinADay
        ),
        "{collection:?}"
    );
    assert_eq!(collection.removed_for_age + collection.removed_for_room, 0);
}

#[test]
fn too_little_room_removes_the_oldest_young_folder_first_and_stops_once_room_exists() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let now: i64 = test_now();
    let oldest: PathBuf = make_tree(&base, "ab/00000000000009", None);
    let middle: PathBuf = make_tree(&base, "ab/00000000000003", None);
    let newest: PathBuf = make_tree(&base, "ab/00000000000005", None);
    age_everything(&oldest, now - 3 * HOUR);
    age_everything(&middle, now - 2 * HOUR);
    age_everything(&newest, now - HOUR);
    let bound: u64 = FREE_SPACE_BOUND_BYTES;
    let removed: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let order: Arc<std::sync::Mutex<Vec<String>>> =
        Arc::new(std::sync::Mutex::new(Vec::new()));
    let removed_flag: Arc<AtomicUsize> = Arc::clone(&removed);
    let order_log: Arc<std::sync::Mutex<Vec<String>>> = Arc::clone(&order);
    let deleter: FolderClaimDeleter = Arc::new(move |path: &Path, identity| {
        let result = delete_claimed(path, identity, allocated_bytes_of);
        if result.is_ok() {
            let name: String = path
                .file_name()
                .map(|found| return found.to_string_lossy().to_string())
                .unwrap_or_default();
            order_log.lock().expect("order lock").push(name);
            removed_flag.fetch_add(1, Ordering::SeqCst);
        }
        return result;
    });
    let removed_for_room: Arc<AtomicUsize> = Arc::clone(&removed);
    let free_room = move || {
        if removed_for_room.load(Ordering::SeqCst) >= 2 {
            return Some(bound);
        }
        return Some(bound / 2);
    };
    let deadline = a_deadline_that_does_not_pass();
    let trees = trees_of(&base);
    let collection: FolderCollection = collect_build_folders(
        FolderCollectionRequest {
            base: &base,
            trees: &trees,
            age_bar_seconds: DAY_SECONDS,
            environment: &real_environment(),
            now,
            drive_total_bytes: fixture_drive_size(),
            free_room: Box::new(free_room),
            dry_run: false,
            deadline: &deadline,
            deleter: Some(deleter),
        },
        &mut Vec::new(),
    );
    assert_eq!(removed.load(Ordering::SeqCst), 2, "two folders restore the room");
    let deleted: Vec<String> = order.lock().expect("order lock").clone();
    assert!(
        deleted[0].ends_with("00000000000009")
            && deleted[1].ends_with("00000000000003"),
        "the oldest build is removed first, then the next oldest: {deleted:?}"
    );
    assert!(!oldest.exists(), "{collection:?}");
    assert!(!middle.exists(), "{collection:?}");
    assert!(newest.exists(), "the youngest stays once room is restored: {collection:?}");
    assert_eq!(collection.removed_for_room, 2);
    assert_eq!(collection.removed_for_age, 0);
    assert!(
        matches!(
            verdict_of(&collection, &oldest),
            FolderVerdict::Removed {
                reason: RemovalReason::RoomBelowBound,
                ..
            }
        ),
        "{collection:?}"
    );
}

#[test]
fn a_claim_a_stopped_run_left_in_the_trash_is_emptied_first() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let now: i64 = test_now();
    let tree: PathBuf = make_tree(&base, "ab/0000000000000a", None);
    let item = item_of(&tree).expect("identity of the fixture folder");
    let claimed: PathBuf = claim_into_trash(
        &item,
        &base.join(TRASH_DIRECTORY_NAME),
        1,
    )
    .expect("claim a stopped run left");
    assert!(claimed.exists());
    let generous: u64 = FREE_SPACE_BOUND_BYTES + GIB;
    let collection: FolderCollection =
        collect_with(&base, now, move || return Some(generous), false);
    assert!(!claimed.exists(), "{collection:?}");
    assert_eq!(collection.given, 0, "{collection:?}");
}

#[test]
fn an_old_folder_held_by_a_build_lock_stays_at_any_age() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let now: i64 = test_now();
    let tree: PathBuf = make_tree(&base, "ab/00000000000006", None);
    age_everything(&tree, now - 5 * DAY);
    let lock: File =
        File::open(tree.join("debug").join(BUILD_LOCK)).expect("lock file");
    flock(&lock, FlockOperation::NonBlockingLockExclusive).expect("take like a build");
    let low: u64 = FREE_SPACE_BOUND_BYTES / 2;
    let collection: FolderCollection =
        collect_with(&base, now, move || return Some(low), false);
    assert!(tree.exists(), "{collection:?}");
    assert!(
        matches!(
            verdict_of(&collection, &tree),
            FolderVerdict::Keep(reason) if reason.cause == FolderKeepCause::BuildLockHeld
        ),
        "{collection:?}"
    );
    assert_eq!(collection.removed_for_age + collection.removed_for_room, 0);
}

#[test]
fn an_old_folder_a_running_program_uses_stays_at_any_age() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let now: i64 = test_now();
    let tree: PathBuf = make_tree(&base, "ab/00000000000007", None);
    age_everything(&tree, now - 5 * DAY);
    let child: Child = Command::new("sleep")
        .arg("120")
        .current_dir(tree.join("debug").join("build"))
        .spawn()
        .expect("start sleep");
    let _holder: Sleeper = Sleeper {
        child,
    };
    let low: u64 = FREE_SPACE_BOUND_BYTES / 2;
    let collection: FolderCollection =
        collect_with(&base, now, move || return Some(low), false);
    assert!(tree.exists(), "{collection:?}");
    assert!(
        matches!(
            verdict_of(&collection, &tree),
            FolderVerdict::Keep(reason) if reason.cause == FolderKeepCause::RunningProgram
        ),
        "{collection:?}"
    );
    assert_eq!(collection.removed_for_age + collection.removed_for_room, 0);
}

#[test]
fn a_process_that_hides_what_it_runs_keeps_nothing() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let now: i64 = test_now();
    let tree: PathBuf = make_tree(&base, "ab/00000000000008", None);
    age_everything(&tree, now - 5 * DAY);
    let proc_root: PathBuf = root.path().join("proc");
    let hidden: PathBuf = proc_root.join("424242");
    fs::create_dir_all(&hidden).expect("fake process entry");
    let uid: u32 = rustix::process::geteuid().as_raw();
    fs::write(
        hidden.join("status"),
        format!("Name:\tfixture\nState:\tS (sleeping)\nUid:\t{uid}\t{uid}\t{uid}\t{uid}\n"),
    )
    .expect("status");
    let lock_table: PathBuf = root.path().join("locks");
    fs::write(&lock_table, b"").expect("empty lock table");
    let environment: GuardEnvironment = GuardEnvironment {
        lock_table,
        proc_root,
        own_pid: -1,
    };
    let generous: u64 = FREE_SPACE_BOUND_BYTES + GIB;
    let collection: FolderCollection = collect_with_environment(
        &base,
        now,
        move || return Some(generous),
        false,
        &environment,
    );
    assert!(!tree.exists(), "{collection:?}");
    assert_eq!(collection.removed_for_age, 1);
}

#[test]
fn a_readable_command_line_that_names_a_path_in_the_folder_keeps_it() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let now: i64 = test_now();
    let tree: PathBuf = make_tree(&base, "ab/00000000000009", None);
    age_everything(&tree, now - 5 * DAY);
    let named: String = tree.join("debug").join(BUILD_LOCK).display().to_string();
    let child: Child = Command::new("sh")
        .arg("-c")
        .arg("read line")
        .arg("sh")
        .arg(&named)
        .stdin(Stdio::piped())
        .spawn()
        .expect("start a process whose command line names the path");
    let _holder: Sleeper = Sleeper {
        child,
    };
    let generous: u64 = FREE_SPACE_BOUND_BYTES + GIB;
    let collection: FolderCollection =
        collect_with(&base, now, move || return Some(generous), false);
    assert!(tree.exists(), "{collection:?}");
    assert!(
        matches!(
            verdict_of(&collection, &tree),
            FolderVerdict::Keep(reason) if reason.cause == FolderKeepCause::RunningProgram
        ),
        "{collection:?}"
    );
}

#[test]
fn the_keep_causes_table_names_every_cause_once() {
    let mut seen: Vec<FolderKeepCause> = Vec::new();
    for cause in FOLDER_KEEP_CAUSES {
        assert!(!seen.contains(&cause), "{cause:?}");
        seen.push(cause);
    }
    assert_eq!(seen.len(), FOLDER_KEEP_CAUSES.len());
}

#[test]
fn ten_thousand_fixture_folders_are_judged_and_set_aside_in_under_a_minute() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let now: i64 = test_now();
    let count: usize = 10_000;
    for index in 0..count {
        let shard: String = format!("{:02x}", index % 256);
        let key: String = format!("{:014x}", index);
        let profile: PathBuf = base.join(&shard).join(&key).join("debug");
        fs::create_dir_all(&profile).expect("profile directory");
        fs::write(profile.join(BUILD_LOCK), b"").expect("build lock");
    }
    let trees: Vec<Tree> = trees_of(&base);
    assert_eq!(trees.len(), count);
    let environment: GuardEnvironment = real_environment();
    let generous: u64 = FREE_SPACE_BOUND_BYTES + GIB;
    let free_room = move || return Some(generous);
    let deadline = Deadline::after(Duration::from_secs(120));
    let started: Instant = Instant::now();
    let fast = start_build_folders(FolderCollectionRequest {
        base: &base,
        trees: &trees,
        age_bar_seconds: DAY_SECONDS,
        environment: &environment,
        now,
        drive_total_bytes: fixture_drive_size(),
        free_room: Box::new(free_room),
        dry_run: false,
        deadline: &deadline,
        deleter: None,
    });
    let elapsed: Duration = started.elapsed();
    eprintln!("measured {count} fixture folders judged and set aside in {elapsed:?}");
    assert!(
        elapsed < Duration::from_secs(60),
        "judging and setting aside {count} folders took {elapsed:?}"
    );
    let finished = fast.job.expect("the background job").finish();
    let collection: FolderCollection = finished.collection;
    assert_eq!(collection.judged, count, "{}", collection.judged);
    assert_eq!(collection.removed_for_age, count);
    assert!(finished.log.len() >= count, "{}", finished.log.len());
}
