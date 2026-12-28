//! The tests of the whole-folder step:
//! old folders go,
//! young folders stay while there is room,
//! a held build lock and a running program each keep a folder at any age,
//! and 10,000 fixture folders are judged and set aside in under a minute.

use std::{
    fs,
    fs::File,
    os::unix::fs::MetadataExt,
    path::{
        Path,
        PathBuf,
    },
    process::{
        Child,
        Command,
        Stdio,
    },
    sync::Arc,
    time::{
        Duration,
        Instant,
    },
};

use rustix::fs::{
    FlockOperation,
    flock,
    major,
    minor,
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
    FileTimes,
    age_times::{
        forget_stated_times,
        state_the_times,
    },
    now_seconds,
};
use crate::lean_keyed_folder::mark_built;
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
    set_time,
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
            owners: &Default::default(),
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
    assert_eq!(
        free_room_bound(4 * FREE_SPACE_BOUND_BYTES),
        FREE_SPACE_BOUND_BYTES
    );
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
fn a_claim_a_stopped_run_left_in_the_trash_is_emptied_first() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let now: i64 = test_now();
    let tree: PathBuf = make_tree(&base, "ab/0000000000000a", None);
    let item = item_of(&tree).expect("identity of the fixture folder");
    let claimed: PathBuf = claim_into_trash(&item, &base.join(TRASH_DIRECTORY_NAME), 1)
        .expect("claim a stopped run left");
    assert!(claimed.exists());
    let generous: u64 = FREE_SPACE_BOUND_BYTES + GIB;
    let collection: FolderCollection =
        collect_with(&base, now, move || return Some(generous), false);
    assert!(!claimed.exists(), "{collection:?}");
    assert_eq!(collection.given, 0, "{collection:?}");
}

#[test]
fn a_build_that_stamps_the_ledger_after_the_walk_keeps_its_folder() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let now: i64 = test_now();
    let tree: PathBuf = make_tree(&base, "ab/00000000000016", Some(root.path()));
    age_everything(&tree, now - 5 * DAY);
    let stamped: PathBuf = tree.clone();
    super::candidate::after_the_age_walk::set(move || {
        // Times are whole seconds, so the stamp has to fall in a later one than the fixture's.
        std::thread::sleep(Duration::from_millis(1100));
        mark_built(&stamped, &[std::ffi::OsString::from("build")]);
    });
    let generous: u64 = FREE_SPACE_BOUND_BYTES + GIB;
    let collection: FolderCollection =
        collect_with(&base, now, move || return Some(generous), false);
    assert_kept(
        (verdict_of(&collection, &tree), tree.exists()),
        FolderKeepCause::ChangedSinceSurveyed,
        "stamped its ledger",
    );
}

#[test]
fn an_old_folder_held_by_a_build_lock_stays_at_any_age() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let now: i64 = test_now();
    let tree: PathBuf = make_tree(&base, "ab/00000000000006", None);
    age_everything(&tree, now - 5 * DAY);
    let lock: File = File::open(tree.join("debug").join(BUILD_LOCK)).expect("lock file");
    flock(&lock, FlockOperation::NonBlockingLockExclusive).expect("take like a build");
    let low: u64 = FREE_SPACE_BOUND_BYTES / 2;
    let collection: FolderCollection = collect_with(&base, now, move || return Some(low), false);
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
    let collection: FolderCollection = collect_with(&base, now, move || return Some(low), false);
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
    let command_line: PathBuf = PathBuf::from(format!("/proc/{}/cmdline", child.id()));
    let _holder: Sleeper = Sleeper {
        child,
    };
    // The kernel answers an empty command line for a moment after the start, and this test is about a readable one.
    crate::cgroup_test_support::wait_until("the program's command line names the path", &|| {
        return std::fs::read(command_line.as_path())
            .is_ok_and(|line| return String::from_utf8_lossy(&line).contains(named.as_str()));
    });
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
    // The control beside the measured run: a tenth of the folders judged alone, so the comparison follows this machine's speed.
    let control_base: PathBuf = root.path().join("control-base");
    let control_count: usize = count / 10;
    for index in 0..control_count {
        let shard: String = format!("{:02x}", index % 256);
        let key: String = format!("{:014x}", index);
        let profile: PathBuf = control_base.join(&shard).join(&key).join("debug");
        fs::create_dir_all(&profile).expect("control profile directory");
        fs::write(profile.join(BUILD_LOCK), b"").expect("control build lock");
    }
    let control_trees: Vec<Tree> = trees_of(&control_base);
    let control_environment: GuardEnvironment = real_environment();
    let control_generous: u64 = FREE_SPACE_BOUND_BYTES + GIB;
    let control_free_room = move || return Some(control_generous);
    let control_started: Instant = Instant::now();
    let control = start_build_folders(FolderCollectionRequest {
        owners: &Default::default(),
        base: &control_base,
        trees: &control_trees,
        age_bar_seconds: DAY_SECONDS,
        environment: &control_environment,
        now,
        drive_total_bytes: fixture_drive_size(),
        free_room: Box::new(control_free_room),
        dry_run: false,
        deadline: &deadline,
        deleter: None,
    });
    let control_elapsed: Duration = control_started.elapsed();
    let _ = control.job.expect("the control background job").finish();
    let started: Instant = Instant::now();
    let fast = start_build_folders(FolderCollectionRequest {
        owners: &Default::default(),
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
    eprintln!(
        "measured {count} fixture folders judged and set aside in {elapsed:?}, beside {control_count} in {control_elapsed:?}"
    );
    // A cost that grows with the count takes about the scaled control,
    // and one that grows with its square takes `growth` times that.
    // Half of `growth` tells the two apart,
    // while one short control run on a busy machine can be off by more than twice.
    let growth: u32 = count as u32 / control_count as u32;
    let scaled_control: Duration = control_elapsed * growth;
    let most: Duration = scaled_control * (growth / 2);
    assert!(
        elapsed < most,
        "judging and setting aside {count} folders took {elapsed:?}, over {most:?}, which is half of what a cost growing with the square of the count would take beside the control run's {control_elapsed:?} for {control_count}"
    );
    let finished = fast.job.expect("the background job").finish();
    let collection: FolderCollection = finished.collection;
    assert_eq!(collection.judged, count, "{}", collection.judged);
    assert_eq!(collection.removed_for_age, count);
    assert!(finished.log.len() >= count, "{}", finished.log.len());
}

/// A guard environment reading the given lock table and process table.
fn environment_reading(
    lock_table: PathBuf,
    proc_root: PathBuf,
) -> GuardEnvironment {
    return GuardEnvironment {
        lock_table,
        proc_root,
        own_pid: -1,
    };
}

/// One old fixture folder,
/// judged with room to spare under the given environment:
/// its verdict and whether it is still there.
fn judge_an_old_folder(
    arrange: impl FnOnce(&Path, &Path) -> GuardEnvironment
) -> (FolderVerdict, bool) {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let now: i64 = test_now();
    let tree: PathBuf = make_tree(&base, "ab/0000000000000f", None);
    age_everything(&tree, now - 5 * DAY);
    let environment: GuardEnvironment = arrange(root.path(), &tree);
    let generous: u64 = FREE_SPACE_BOUND_BYTES + GIB;
    let collection: FolderCollection = collect_with_environment(
        &base,
        now,
        move || return Some(generous),
        false,
        &environment,
    );
    return (verdict_of(&collection, &tree), tree.exists());
}

/// The verdict is a keep for this cause and the folder is still there.
fn assert_kept(
    judged: (FolderVerdict, bool),
    cause: FolderKeepCause,
    words: &str,
) {
    let (verdict, exists) = judged;
    assert!(exists, "{verdict:?}");
    assert!(
        matches!(&verdict, FolderVerdict::Keep(reason) if reason.cause == cause && reason.why.contains(words)),
        "{verdict:?}"
    );
}

/// An empty lock table below `root`.
fn empty_lock_table(root: &Path) -> PathBuf {
    let table: PathBuf = root.join("locks");
    fs::write(&table, b"").expect("empty lock table");
    return table;
}

#[test]
fn the_fixture_the_guard_controls_share_goes_when_nothing_guards_it() {
    let (verdict, exists) = judge_an_old_folder(|root, _tree| {
        return environment_reading(empty_lock_table(root), PathBuf::from("/proc"));
    });
    assert!(!exists, "{verdict:?}");
}

#[test]
fn an_old_folder_stays_while_a_build_waits_for_its_lock() {
    let judged = judge_an_old_folder(|root, tree| {
        let metadata = fs::metadata(tree.join("debug").join(BUILD_LOCK)).expect("lock file");
        let table: PathBuf = root.join("locks");
        fs::write(
            &table,
            format!(
                "1: -> FLOCK  ADVISORY  WRITE 4242 {:02x}:{:02x}:{} 0 EOF\n",
                major(metadata.dev()),
                minor(metadata.dev()),
                metadata.ino()
            ),
        )
        .expect("a lock table with a waiter");
        return environment_reading(table, PathBuf::from("/proc"));
    });
    assert_kept(
        judged,
        FolderKeepCause::BuildLockHeld,
        "a build is queued behind",
    );
}

#[test]
fn an_old_folder_stays_when_its_lock_cannot_be_opened() {
    let judged = judge_an_old_folder(|root, tree| {
        let lock: PathBuf = tree.join("debug").join(BUILD_LOCK);
        fs::remove_file(&lock).expect("remove the lock file");
        fs::create_dir(&lock).expect("a folder at the lock's name");
        return environment_reading(empty_lock_table(root), PathBuf::from("/proc"));
    });
    assert_kept(judged, FolderKeepCause::Other, "cannot be locked here");
}

#[test]
fn an_old_folder_stays_when_the_lock_table_cannot_be_read() {
    let judged = judge_an_old_folder(|root, _tree| {
        return environment_reading(root.join("no-such-table"), PathBuf::from("/proc"));
    });
    assert_kept(
        judged,
        FolderKeepCause::Other,
        "a queued build cannot be seen",
    );
}

#[test]
fn an_old_folder_stays_when_the_process_table_cannot_be_listed() {
    let judged = judge_an_old_folder(|root, _tree| {
        return environment_reading(empty_lock_table(root), root.join("no-such-proc"));
    });
    assert_kept(
        judged,
        FolderKeepCause::ProcessTableUnread,
        "the process table could not be listed",
    );
}

#[test]
fn a_folder_copied_with_its_old_modification_times_stays_by_its_status_change_time() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let now: i64 = now_seconds();
    let tree: PathBuf = make_tree(&base, "ab/00000000000010", None);
    // The modification times are a month old and the status-change times are this moment,
    // which is what a copy that keeps modification times leaves.
    age_everything(&tree, now - 30 * DAY);
    let generous: u64 = FREE_SPACE_BOUND_BYTES + GIB;
    let collection: FolderCollection =
        collect_with(&base, now, move || return Some(generous), false);
    assert!(tree.exists(), "{collection:?}");
}

/// States every time of every entry of a tree:
/// written and changed five days before `now`,
/// and read at `read` for the entries `which` picks and five days before `now` for the rest.
fn state_read_times(
    path: &Path,
    now: i64,
    read: i64,
    which: &dyn Fn(&Path) -> bool,
) {
    if path.is_dir() {
        for entry in fs::read_dir(path).expect("read the directory") {
            state_read_times(&entry.expect("entry").path(), now, read, which);
        }
    }
    let old: i64 = now - 5 * DAY;
    state_the_times(
        path,
        FileTimes {
            accessed: if which(path) { read } else { old },
            modified: old,
            changed: old,
        },
    );
}

/// Whether a folder whose picked entries were read an hour ago is still there after a pass with room to spare.
fn stays_when_read(which: &dyn Fn(&Path) -> bool) -> bool {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let now: i64 = test_now();
    let tree: PathBuf = make_tree(&base, "ab/00000000000011", None);
    fs::write(tree.join(".rustc_info.json"), b"{}").expect("the rustc cache");
    state_read_times(&tree, now, now - HOUR, which);
    let generous: u64 = FREE_SPACE_BOUND_BYTES + GIB;
    let _collection: FolderCollection =
        collect_with(&base, now, move || return Some(generous), false);
    forget_stated_times();
    return tree.exists();
}

#[test]
fn a_read_of_the_rustc_cache_keeps_a_folder_and_a_read_of_anything_else_does_not() {
    assert!(stays_when_read(
        &|path| return path.ends_with(".rustc_info.json")
    ));
    assert!(!stays_when_read(
        &|path| return !path.ends_with(".rustc_info.json")
    ));
}

/// Young folders while room is short,
/// where `while_removing_the_first` runs inside the first one's deletion on the last one,
/// which more than a batch of folders puts into a later batch.
/// Answers the last folder's verdict and whether it is still there.
fn second_folder_changed_after_the_survey(
    while_removing_the_first: impl Fn(&Path) + Send + Sync + 'static
) -> (FolderVerdict, bool) {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let now: i64 = test_now();
    let first: PathBuf = make_tree(&base, "ab/00000000000012", None);
    age_everything(&first, now - 3 * HOUR);
    // As many folders as a batch holds, between the first and the last.
    for index in 0..super::deletion_workers::worker_count(usize::MAX) {
        let between: PathBuf = make_tree(&base, &format!("cd/{index:014x}"), None);
        age_everything(&between, now - 3 * HOUR + 1);
    }
    let second: PathBuf = make_tree(&base, "ab/00000000000013", None);
    age_everything(&second, now - 2 * HOUR);
    let changed: PathBuf = second.clone();
    let deleter: FolderClaimDeleter = Arc::new(move |path: &Path, identity| {
        if path.to_string_lossy().ends_with("00000000000012") {
            while_removing_the_first(&changed);
        }
        return delete_claimed(path, identity, allocated_bytes_of);
    });
    let trees = trees_of(&base);
    let collection: FolderCollection = collect_build_folders(
        FolderCollectionRequest {
            owners: &Default::default(),
            base: &base,
            trees: &trees,
            age_bar_seconds: DAY_SECONDS,
            environment: &real_environment(),
            now,
            drive_total_bytes: fixture_drive_size(),
            free_room: Box::new(|| return Some(0)),
            dry_run: false,
            deadline: &a_deadline_that_does_not_pass(),
            deleter: Some(deleter),
        },
        &mut Vec::new(),
    );
    assert!(!first.exists(), "{collection:?}");
    return (verdict_of(&collection, &second), second.exists());
}

#[test]
fn a_folder_built_after_the_survey_is_not_removed_for_room_in_its_old_place() {
    let judged = second_folder_changed_after_the_survey(|second| {
        set_time(&second.join("debug").join("deps"), test_now() - HOUR);
    });
    assert_kept(
        judged,
        FolderKeepCause::ChangedSinceSurveyed,
        "changed after",
    );
}

#[test]
fn a_profile_that_appeared_after_the_survey_is_locked_before_its_folder_is_claimed() {
    let held: Arc<std::sync::Mutex<Vec<File>>> = Arc::new(std::sync::Mutex::new(Vec::new()));
    let keep_open: Arc<std::sync::Mutex<Vec<File>>> = Arc::clone(&held);
    let judged = second_folder_changed_after_the_survey(move |second| {
        let profile: PathBuf = second.join("release");
        fs::create_dir_all(&profile).expect("a new profile");
        let lock: File = File::create(profile.join(BUILD_LOCK)).expect("its lock file");
        flock(&lock, FlockOperation::NonBlockingLockExclusive).expect("take like a build");
        keep_open.lock().expect("held locks").push(lock);
    });
    assert_kept(judged, FolderKeepCause::BuildLockHeld, "busy");
}

#[test]
fn while_room_is_short_the_old_folder_goes_before_the_young_ones() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let now: i64 = test_now();
    let young: PathBuf = make_tree(&base, "ab/00000000000014", None);
    let old: PathBuf = make_tree(&base, "ab/00000000000015", None);
    age_everything(&young, now - HOUR);
    age_everything(&old, now - 3 * DAY);
    let order: Arc<std::sync::Mutex<Vec<String>>> = Arc::new(std::sync::Mutex::new(Vec::new()));
    let log: Arc<std::sync::Mutex<Vec<String>>> = Arc::clone(&order);
    let deleter: FolderClaimDeleter = Arc::new(move |path: &Path, identity| {
        log.lock().expect("order").push(path.display().to_string());
        return delete_claimed(path, identity, allocated_bytes_of);
    });
    let trees = trees_of(&base);
    let _collection: FolderCollection = collect_build_folders(
        FolderCollectionRequest {
            owners: &Default::default(),
            base: &base,
            trees: &trees,
            age_bar_seconds: DAY_SECONDS,
            environment: &real_environment(),
            now,
            drive_total_bytes: fixture_drive_size(),
            free_room: Box::new(|| return Some(0)),
            dry_run: false,
            deadline: &a_deadline_that_does_not_pass(),
            deleter: Some(deleter),
        },
        &mut Vec::new(),
    );
    let removed: Vec<String> = order.lock().expect("order").clone();
    assert!(
        removed[0].ends_with("00000000000015") && removed[1].ends_with("00000000000014"),
        "{removed:?}"
    );
}

#[test]
fn claims_of_earlier_runs_are_taken_in_the_order_they_were_made_not_by_process_id() {
    let root = scratch();
    let trash: PathBuf = root.path().join(TRASH_DIRECTORY_NAME);
    let first: PathBuf = root.path().join("first");
    let second: PathBuf = root.path().join("second");
    let mut claims: Vec<PathBuf> = Vec::new();
    for (folder, process) in [(&first, "9999999"), (&second, "1111111")] {
        fs::create_dir_all(folder).expect("a folder");
        let claimed: PathBuf =
            claim_into_trash(&item_of(folder).expect("identity"), &trash, 1).expect("claim");
        // The name's process id is replaced,
        // so sorting by name puts the later claim first.
        let name: String = claimed
            .file_name()
            .expect("a name")
            .to_string_lossy()
            .to_string();
        let mut parts: Vec<&str> = name.split('-').collect();
        parts[1] = process;
        let renamed: PathBuf = trash.join(parts.join("-"));
        fs::rename(&claimed, &renamed).expect("rename the claim");
        claims.push(renamed);
    }
    let (known, left) = super::preparation::scan_trash(&trash);
    assert!(left.is_empty(), "{left:?}");
    let found: Vec<PathBuf> = known.into_iter().map(|entry| return entry.path).collect();
    assert_eq!(found, claims);
}
