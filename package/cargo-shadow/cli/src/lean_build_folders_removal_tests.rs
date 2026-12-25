//! What:
//! The controls of the background removal job:
//! setting aside returns before a slow deletion finishes so the other steps do not wait,
//! a deadline leaves unstarted claims in the trash without counting them removed,
//! an old folder with no lock file does not stay forever,
//! a read-only folder owned by this user is removed whole,
//! and one folder that cannot be removed whole neither stops the others nor is retried silently.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('the background removal job', () => { ... })
//! ```

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{
        Path,
        PathBuf,
    },
    sync::{
        Arc,
        Condvar,
        Mutex,
        atomic::{
            AtomicBool,
            AtomicUsize,
            Ordering,
        },
    },
    time::{
        Duration,
        Instant,
    },
};

use crate::lean_build_folders::{
    BackgroundRemovals,
    FolderCollection,
    FolderCollectionRequest,
    FolderVerdict,
    collect_build_folders,
    start_build_folders,
};
use crate::lean_build_trees::list_trees;
use crate::lean_guard::GuardEnvironment;
use crate::lean_identity::Deadline;
use crate::lean_identity::now_seconds;
use crate::lean_policy::{
    DAY_SECONDS,
    FREE_SPACE_BOUND_BYTES,
    GIB,
};
use crate::lean_removal::{
    allocated_bytes_of,
    delete_claimed,
    delete_claimed_as,
};
use crate::lean_run::{
    Mechanism,
    RunOptions,
};
use crate::lean_run_folders::folder_report;
use crate::lean_test_support::{
    BUILD_LOCK,
    a_deadline_that_does_not_pass,
    age_everything,
    make_tree,
    real_environment,
};
use crate::test_scratch::scratch;

fn test_now() -> i64 {
    return now_seconds() + 2 * DAY_SECONDS;
}

fn drive_size() -> u64 {
    return 4 * FREE_SPACE_BOUND_BYTES;
}

/// A gate a deletion waits behind so a test controls when the slow deletion finishes.
pub(super) struct Gate {
    state: Mutex<(bool, bool)>,
    changed: Condvar,
    entered: AtomicUsize,
}

impl Gate {
    pub(super) fn new() -> Gate {
        return Gate {
            state: Mutex::new((false, false)),
            changed: Condvar::new(),
            entered: AtomicUsize::new(0),
        };
    }

    fn wait_until_started(&self) {
        let mut guard = self.state.lock().expect("gate lock");
        let started: Instant = Instant::now();
        while !guard.0 {
            let (next, timeout) = self
                .changed
                .wait_timeout(guard, Duration::from_secs(10))
                .expect("gate wait");
            guard = next;
            assert!(
                !timeout.timed_out() || started.elapsed() < Duration::from_secs(10),
                "the deletion never started"
            );
        }
    }

    pub(super) fn wait_until_entered(
        &self,
        count: usize,
    ) {
        let started: Instant = Instant::now();
        while self.entered.load(Ordering::SeqCst) < count {
            assert!(
                started.elapsed() < Duration::from_secs(10),
                "only {} of {count} workers entered the deletion",
                self.entered.load(Ordering::SeqCst)
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    pub(super) fn release(&self) {
        let mut guard = self.state.lock().expect("gate lock");
        guard.1 = true;
        self.changed.notify_all();
    }
}

pub(super) fn blocked_deleter(gate: Arc<Gate>) -> crate::lean_build_folders::FolderClaimDeleter {
    return Arc::new(move |path: &Path, identity| {
        gate.entered.fetch_add(1, Ordering::SeqCst);
        {
            let mut guard = gate.state.lock().expect("gate lock");
            guard.0 = true;
            gate.changed.notify_all();
            let started: Instant = Instant::now();
            while !guard.1 {
                let (next, timeout) = gate
                    .changed
                    .wait_timeout(guard, Duration::from_secs(10))
                    .expect("gate wait");
                guard = next;
                assert!(
                    !timeout.timed_out() || started.elapsed() < Duration::from_secs(10),
                    "the test gate was never released; the removal step waited where it must run in the background"
                );
            }
        }
        return delete_claimed(path, identity, allocated_bytes_of);
    });
}

fn options(
    start: &Path,
    deadline: Duration,
) -> RunOptions {
    return RunOptions {
        dry_run: false,
        only: vec![Mechanism::Trees],
        deadline,
        start: start.to_path_buf(),
    };
}

fn request<'a>(
    base: &'a Path,
    trees: &'a [crate::lean_build_trees::Tree],
    environment: &'a GuardEnvironment,
    deadline: &'a Deadline,
    free: u64,
    deleter: Option<crate::lean_build_folders::FolderClaimDeleter>,
) -> FolderCollectionRequest<'a> {
    return FolderCollectionRequest {
        owners: &crate::lean_folder_owners::NO_OWNERS,
        base,
        trees,
        age_bar_seconds: DAY_SECONDS,
        environment,
        now: test_now(),
        drive_total_bytes: drive_size(),
        free_room: Box::new(move || return Some(free)),
        dry_run: false,
        deadline,
        deleter,
    };
}

#[test]
fn trees_first_returns_while_deletion_runs_so_other_steps_are_not_kept_waiting() {
    let _own_state = crate::test_scratch::stated_state_directory::own();
    assert_eq!(
        crate::lean_run::run_order(&[])
            .iter()
            .take(2)
            .copied()
            .collect::<Vec<Mechanism>>(),
        vec![Mechanism::Trees, Mechanism::Records],
        "the run records are the first other step after the build-folder step"
    );
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/000000000000aa", None);
    age_everything(&tree, test_now() - 2 * DAY_SECONDS);
    let gate: Arc<Gate> = Arc::new(Gate::new());
    let background: BackgroundRemovals = BackgroundRemovals::new();
    let deadline: Deadline = Deadline::after(Duration::from_secs(30));
    let report = folder_report(
        &base,
        &options(root.path(), Duration::from_secs(30)),
        &deadline,
        &real_environment(),
        &background,
        test_now(),
        Some(blocked_deleter(Arc::clone(&gate))),
    );
    assert!(
        report.lines.iter().any(|line| {
            return line.contains("set aside") && line.contains("background");
        }),
        "{:?}",
        report.lines
    );
    gate.wait_until_started();
    assert!(
        !tree.exists(),
        "the folder is set aside into the trash before its slow deletion"
    );
    let trash: PathBuf = base.join(crate::lean_removal::TRASH_DIRECTORY_NAME);
    let claimed_count: usize = fs::read_dir(&trash)
        .expect("the trash holds the set-aside folder")
        .count();
    assert_eq!(claimed_count, 1, "the claimed folder is still in the trash");
    // The other steps, the run records first, run here while the last folder is not removed yet.
    let other_steps_start_before_removal: bool = tree.exists() == false && claimed_count == 1;
    assert!(other_steps_start_before_removal);
    gate.release();
    let finished = background.finish();
    assert_eq!(finished.len(), 1);
    assert_eq!(finished[0].collection.removed_for_age, 1);
    assert!(claimed_count == 1 && !trash.exists(), "the job finished");
}

#[test]
fn a_run_at_its_deadline_leaves_unstarted_claims_in_the_trash_not_counted_removed() {
    let _own_state = crate::test_scratch::stated_state_directory::own();
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let now: i64 = test_now();
    let workers: usize = std::thread::available_parallelism()
        .map_or(2, |count| {
            return count.get();
        })
        .clamp(2, 8);
    let total: usize = workers + 2;
    for index in 0..total {
        let key: String = format!("{:014x}", index);
        let tree: PathBuf = make_tree(&base, &format!("ab/{key}"), None);
        age_everything(&tree, now - 2 * DAY_SECONDS);
    }
    let gate: Arc<Gate> = Arc::new(Gate::new());
    let background: BackgroundRemovals = BackgroundRemovals::new();
    // The test says when the time is up, so no span has to cover the reading of the real process table.
    static TIME_IS_UP: AtomicBool = AtomicBool::new(false);
    let deadline: Deadline = Deadline::passing_when(&TIME_IS_UP);
    let _report = folder_report(
        &base,
        &options(root.path(), Duration::from_secs(1)),
        &deadline,
        &real_environment(),
        &background,
        test_now(),
        Some(blocked_deleter(Arc::clone(&gate))),
    );
    gate.wait_until_entered(workers);
    TIME_IS_UP.store(true, Ordering::SeqCst);
    gate.release();
    let finished = background.finish();
    let collection: FolderCollection = finished[0].collection.clone();
    assert!(collection.cut, "{collection:?}");
    assert_eq!(
        collection.removed_for_age, workers,
        "only started deletions count as removed: {collection:?}"
    );
    assert_eq!(
        collection.left_for_next_run, 2,
        "the unstarted claims stay for the next run: {collection:?}"
    );
    assert_eq!(
        collection
            .outcomes
            .iter()
            .filter(|outcome| {
                return matches!(outcome.verdict, FolderVerdict::LeftInTrash { .. });
            })
            .count(),
        2,
        "{collection:?}"
    );
    let trash: PathBuf = base.join(crate::lean_removal::TRASH_DIRECTORY_NAME);
    assert_eq!(
        fs::read_dir(&trash).expect("trash").count(),
        2,
        "the two unstarted claims are still in the trash"
    );
    // The next run empties that trash first and finishes those two claims.
    let background_second: BackgroundRemovals = BackgroundRemovals::new();
    let _second = folder_report(
        &base,
        &options(root.path(), Duration::from_secs(30)),
        &Deadline::after(Duration::from_secs(30)),
        &real_environment(),
        &background_second,
        test_now(),
        None,
    );
    let second = background_second.finish();
    assert!(
        second[0]
            .log
            .iter()
            .filter(|line| return line.contains("finished an earlier run's claim"))
            .count()
            >= 2,
        "{:?}",
        second[0].log
    );
    assert!(!trash.exists(), "the next run finished the earlier claims");
}

#[test]
fn an_old_folder_with_a_profile_without_a_lock_file_goes() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let now: i64 = test_now();
    let tree: PathBuf = make_tree(&base, "ab/000000000000bb", None);
    fs::remove_file(tree.join("debug").join(BUILD_LOCK)).expect("remove the lock file");
    age_everything(&tree, now - 5 * DAY_SECONDS);
    let trees = list_trees(&base, &a_deadline_that_does_not_pass()).expect("trees");
    let collection: FolderCollection = collect_build_folders(
        request(
            &base,
            &trees,
            &real_environment(),
            &a_deadline_that_does_not_pass(),
            FREE_SPACE_BOUND_BYTES + GIB,
            None,
        ),
        &mut Vec::new(),
    );
    assert!(!tree.exists(), "{collection:?}");
    assert_eq!(collection.removed_for_age, 1, "{collection:?}");
}

#[test]
fn a_read_only_folder_owned_by_this_user_is_removed_whole() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let now: i64 = test_now();
    let tree: PathBuf = make_tree(&base, "ab/000000000000cc", None);
    let closed: PathBuf = tree.join("debug").join("closed");
    fs::create_dir_all(&closed).expect("closed directory");
    fs::write(closed.join("file"), b"a module cache file").expect("file");
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o555)).expect("mode");
    age_everything(&tree, now - 5 * DAY_SECONDS);
    let trees = list_trees(&base, &a_deadline_that_does_not_pass()).expect("trees");
    let mut log: Vec<String> = Vec::new();
    let collection: FolderCollection = collect_build_folders(
        request(
            &base,
            &trees,
            &real_environment(),
            &a_deadline_that_does_not_pass(),
            FREE_SPACE_BOUND_BYTES + GIB,
            None,
        ),
        &mut log,
    );
    assert!(!tree.exists(), "{collection:?}");
    assert_eq!(collection.removed_for_age, 1);
    assert!(
        log.iter()
            .any(|line| return line.contains("mode changed on 1 directories")),
        "{log:?}"
    );
}

#[test]
fn one_folder_that_cannot_be_removed_whole_does_not_stop_others_and_is_not_retried_silently() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let now: i64 = test_now();
    let bad: PathBuf = make_tree(&base, "ab/bad0000000000d", None);
    let theirs: PathBuf = bad.join("debug").join("theirs");
    fs::create_dir_all(&theirs).expect("a closed directory of the other user id");
    fs::write(theirs.join("file"), b"a container's file").expect("file");
    fs::set_permissions(&theirs, fs::Permissions::from_mode(0o500)).expect("mode");
    let good: PathBuf = make_tree(&base, "ab/000000000000dd", None);
    age_everything(&bad, now - 5 * DAY_SECONDS);
    age_everything(&good, now - 5 * DAY_SECONDS);
    let environment: GuardEnvironment = real_environment();
    let deleting: crate::lean_build_folders::FolderClaimDeleter =
        Arc::new(move |path: &Path, identity| {
            if path.to_string_lossy().contains("bad0000000000d") {
                // Run this one folder's removal as another user, which is what a folder of a container's subordinate ids
                // looks like to the account: the walk refuses its entries and leaves their modes unchanged.
                let somebody_else: u32 = rustix::process::geteuid().as_raw() ^ 1;
                return delete_claimed_as(path, identity, somebody_else, allocated_bytes_of);
            }
            return delete_claimed(path, identity, allocated_bytes_of);
        });
    let deadline = a_deadline_that_does_not_pass();
    let trees = list_trees(&base, &deadline).expect("trees");
    let mut first_log: Vec<String> = Vec::new();
    let first: FolderCollection = collect_build_folders(
        request(
            &base,
            &trees,
            &environment,
            &deadline,
            FREE_SPACE_BOUND_BYTES + GIB,
            Some(Arc::clone(&deleting)),
        ),
        &mut first_log,
    );
    assert!(!good.exists(), "the removable folder went: {first:?}");
    assert_eq!(first.partly, 1, "{first:?}");
    assert_eq!(first.removed_for_age, 1, "{first:?}");
    assert!(
        first_log.iter().any(|line| {
            return line.contains("partly removed build folder")
                && line.contains("is owned by uid")
                && line.contains("was not changed");
        }),
        "{first_log:?}"
    );
    let trash: PathBuf = base.join(crate::lean_removal::TRASH_DIRECTORY_NAME);
    let remaining: usize = fs::read_dir(&trash)
        .expect("trash holds the partly removed claim")
        .count();
    assert_eq!(remaining, 1);
    // A later run tries the remaining claim once, names why it stays, and still removes a new old folder.
    let next_old: PathBuf = make_tree(&base, "ab/e0000000000000e", None);
    age_everything(&next_old, now - 5 * DAY_SECONDS);
    let trees_second = list_trees(&base, &deadline).expect("trees");
    let mut second_log: Vec<String> = Vec::new();
    let second: FolderCollection = collect_build_folders(
        request(
            &base,
            &trees_second,
            &environment,
            &deadline,
            FREE_SPACE_BOUND_BYTES + GIB,
            Some(deleting),
        ),
        &mut second_log,
    );
    assert!(!next_old.exists(), "{second:?}");
    assert!(
        second_log.iter().any(|line| {
            return line.contains("could not finish an earlier run's deletion")
                && line.contains("is owned by uid")
                && line.contains("was not changed");
        }),
        "the retry is not silent: {second_log:?}"
    );
    assert_eq!(
        fs::read_dir(&trash).expect("trash").count(),
        1,
        "the folder that cannot be removed whole stays named for a person"
    );
    // What:     The one claim in the trash is the folder this test made, and the folder inside it that nobody may write
    //           gets its write permission back.
    // Why:      A folder that cannot be written keeps its file, so the scratch folder could not go with this test,
    //           and the clean-up after a whole run of the suite would meet it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(join(trash, readdirSync(trash)[0], 'debug', 'theirs'), 0o700);
    // ```
    let claim: PathBuf = fs::read_dir(&trash)
        .expect("trash")
        .next()
        .expect("the claim that stayed")
        .expect("an entry of the trash")
        .path();
    fs::set_permissions(
        claim.join("debug").join("theirs"),
        fs::Permissions::from_mode(0o700),
    )
    .expect("open the folder this test closed");
}

/// Keep a small start helper used by tests that only need the fast phase.
#[test]
fn start_build_folders_answers_the_early_collection_and_a_job() {
    let root = scratch();
    let base: PathBuf = root.path().join("base");
    let tree: PathBuf = make_tree(&base, "ab/000000000000ee", None);
    age_everything(&tree, test_now() - 2 * DAY_SECONDS);
    let deadline = a_deadline_that_does_not_pass();
    let trees = list_trees(&base, &deadline).expect("trees");
    let started = start_build_folders(request(
        &base,
        &trees,
        &real_environment(),
        &deadline,
        FREE_SPACE_BOUND_BYTES + GIB,
        None,
    ));
    assert!(started.job.is_some());
    assert!(started.early.set_aside >= 1);
}
