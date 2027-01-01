//! The rewrite of every index of a checkout side by side:
//! the rewrites overlap,
//! the report keeps the order of the checkout's index first and then each linked worktree's,
//! one index that cannot be rewritten leaves the others rewritten,
//! and the host budget bounds the overlap.

use super::*;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::{
    BudgetRequest,
    HostResources,
    worker_budget,
};
use crate::converting_the_main_checkout::subvolume_error::MigrateError;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_options::IndexLock;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_options::RefreshOptions;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_options::RefreshReport;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_options::RefreshStatus;
use crate::converting_the_main_checkout::subvolume_index_refresh_of_every_worktree::{
    AllIndexes,
    RewriteOne,
    refresh_all_indexes_awaiting,
    refresh_all_indexes_with,
};
use crate::converting_the_main_checkout::subvolume_test_support_fixtures::backdate;
use crate::converting_the_main_checkout::subvolume_test_support_fixtures::make_checkout;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::{
    PATIENCE,
    Rendezvous,
    hold_the_only_place,
    room_for,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
use std::time::Duration;

/// How many linked worktrees the checkout of these controls has;
/// the checkout's own index makes one more.
const LINKED: usize = 3;

/// The files the fixture checkout commits:
/// the readme,
/// the program,
/// the leaf,
/// the empty file,
/// the script,
/// the link and the ignore list.
/// Every index of the checkout and of its linked worktrees records them.
const TRACKED_FILES_IN_THE_FIXTURE_CHECKOUT: usize = 7;

/// The entries of the fixture checkout's own index that a refresh rewrites,
/// measured on this fixture:
/// `make_checkout` backdates its files a quarter of an hour before it stages them,
/// so every entry is provably older than the index and only the empty file is left out.
/// A legitimate change to the fixture or to the rewrite breaks the control that names this on purpose.
const CHECKOUT_ENTRIES_REFRESHED: usize = TRACKED_FILES_IN_THE_FIXTURE_CHECKOUT - 1;

/// The entries of a linked worktree's index that a refresh rewrites,
/// measured on this fixture:
/// the fixture writes that index a quarter of an hour after the files it checks out
/// (`settle_every_index`),
/// so every entry is provably older than the index and only the empty file is left out,
/// as in the checkout's own index.
/// A legitimate change to the fixture or to the rewrite breaks the control that names this on purpose.
const LINKED_ENTRIES_REFRESHED: usize = TRACKED_FILES_IN_THE_FIXTURE_CHECKOUT - 1;

/// A host large enough that neither the CPUs nor the memory bound a run over `LINKED + 1` indexes.
const LARGE_HOST: HostResources = HostResources {
    parallelism: (LINKED + 1) * 8,
    memory_available: None,
};

/// Where a planted boundary writes a linked worktree's files and index,
/// in seconds since the epoch:
/// a quarter of an hour before the clock,
/// as `backdate` writes the checkout's own files.
/// Why:
///  A quarter of an hour is far wider than any run's own work,
///  so no machine's speed can move a second of it.
const PLANTED_SECONDS_BEFORE_THE_CLOCK: i64 = 900;

/// How many of a worktree's countable files fall in the earlier second of a planted crossing:
/// the count a whole library run met once in a `w2` index that reported `3 of 7`,
/// where the boundary is `ThreeFilesInTheEarlierSecond`.
const PLANTED_FILES_IN_THE_EARLIER_SECOND: usize = 3;

/// Where the second boundary fell while `git worktree add` wrote a linked worktree's files and its index.
/// Why:
///  `git worktree add` writes a worktree's index in the same act as the files it checks out,
///  so a second boundary between the two writings leaves entries that a refresh counts,
///  because Git counts an entry only when it is strictly older than the index;
///  a whole library run met this control red with `3 of 7` and with `6 of 7` that way,
///  and each arm here writes what a loaded machine's clock left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheSecondBoundary = 'every countable file in the earlier second' | 'three files in the earlier second';
/// ```
enum TheSecondBoundary {
    /// The boundary fell after every countable file of a worktree had been written,
    /// and before its index.
    EveryCountableFileInTheEarlierSecond,
    /// The boundary fell after three of a worktree's countable files had been written,
    /// and before its index.
    ThreeFilesInTheEarlierSecond,
}

/// What:
///  Set the modification time of `path` to `seconds` since the epoch,
///  and of the file it names only when the path is a link itself.
/// Why:
///  A planted boundary is written by a file's own second,
///  and `AT_SYMLINK_NOFOLLOW` keeps the fixture's one link the link Git recorded,
///  rather than the file it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setSecond(path: string, seconds: number): void;
/// ```
fn set_second(
    path: &Path,
    seconds: i64,
) {
    let times: [libc::timespec; 2] = [
        libc::timespec {
            tv_sec: seconds,
            tv_nsec: 0,
        },
        libc::timespec {
            tv_sec: seconds,
            tv_nsec: 0,
        },
    ];
    // The path as the NUL-terminated bytes `utimensat` reads.
    let name: std::ffi::CString =
        std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).expect("path text");
    // SAFETY: `name` is NUL-terminated and `times` holds its two values; both outlive the call.
    let result: libc::c_int = unsafe {
        libc::utimensat(
            libc::AT_FDCWD,
            name.as_ptr(),
            times.as_ptr(),
            libc::AT_SYMLINK_NOFOLLOW,
        )
    };
    assert_eq!(result, 0, "set the second of {}", path.display());
}

/// What:
///  The tracked paths of `worktree` whose index entry a refresh counts:
///  its regular files and links,
///  without the empty file.
/// Why:
///  A planted boundary must name the entries a report's count is made of,
///  and the empty file is one no rewrite of this crate counts.
/// Gotcha:
///  Whether an entry is counted is the index's stored size,
///  and a size of zero is the one thing that rules an entry out before the racy test;
///  the file's own length is the same number here,
///  because the index was written from those files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countablePaths(worktree: string): string[];   // tracked, regular or a link, length > 0
/// ```
fn countable_paths(worktree: &Path) -> Vec<PathBuf> {
    let staged: String =
        String::from_utf8(git(worktree, &["ls-files", "--stage"]).stdout).expect("UTF-8");
    let mut counted: Vec<PathBuf> = Vec::new();
    for line in staged.lines() {
        // The stage line of one path: its mode, a hash and a stage, a tab, and the path.
        let Some((fields, path)) = line.split_once('\t') else {
            continue;
        };
        let Some(written) = fields.split(' ').next() else {
            continue;
        };
        let Ok(mode) = u32::from_str_radix(written, 8) else {
            continue;
        };
        if !matches!(mode & 0o170_000, 0o100_000 | 0o120_000) {
            continue;
        }
        let named: PathBuf = PathBuf::from(path);
        let size: u64 = std::fs::symlink_metadata(worktree.join(named.as_path()))
            .expect("the tracked file")
            .len();
        if size == 0 {
            continue;
        }
        counted.push(named);
    }
    counted.sort();
    return counted;
}

/// The index file of the linked worktree `root/w<index>`.
fn linked_index(
    root: &Path,
    index: usize,
) -> PathBuf {
    return root.join(format!(".git/worktrees/w{index}")).join("index");
}

/// What:
///  Write the boundary `boundary` into the linked worktrees of `root`,
///  the way a wall-clock second fell inside `git worktree add` in a whole run,
///  and answer how many entries of each worktree's index it leaves for a refresh to count.
/// Why:
///  The fixture decides the stat state of every index,
///  so a control that must show what the clock used to decide writes that state itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function plantTheBoundary(root: string, boundary: TheSecondBoundary): number;
/// ```
fn plant_the_boundary(
    root: &Path,
    boundary: TheSecondBoundary,
) -> usize {
    let clock: i64 = i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_secs(),
    )
    .expect("seconds");
    let earlier: i64 = clock - PLANTED_SECONDS_BEFORE_THE_CLOCK;
    let later: i64 = earlier + 1;
    let mut counted: usize = 0;
    for index in 0..LINKED {
        let worktree: PathBuf = root.join(format!("w{index}"));
        let paths: Vec<PathBuf> = countable_paths(worktree.as_path());
        let in_the_earlier_second: usize = match boundary {
            TheSecondBoundary::EveryCountableFileInTheEarlierSecond => paths.len(),
            TheSecondBoundary::ThreeFilesInTheEarlierSecond => PLANTED_FILES_IN_THE_EARLIER_SECOND,
        };
        assert!(
            in_the_earlier_second > 0 && in_the_earlier_second <= paths.len(),
            "the boundary needs countable files on both sides of the second: {in_the_earlier_second} of {}",
            paths.len()
        );
        for (position, path) in paths.iter().enumerate() {
            let second: i64 = if position < in_the_earlier_second {
                earlier
            } else {
                later
            };
            set_second(worktree.join(path).as_path(), second);
        }
        // The index records the seconds the files now hold, and then its own second is the later one.
        git(worktree.as_path(), &["update-index", "--refresh"]);
        set_second(linked_index(root, index).as_path(), later);
        counted = in_the_earlier_second;
    }
    return counted;
}

/// What:
///  Write every linked worktree's index a quarter of an hour after the files it checked out,
///  so every entry is provably older than its index and a refresh counts it.
/// Why:
///  This is what decides the stat state of the indexes instead of where a clock's second fell:
///  `git worktree add` writes a worktree's index in the same act as its files,
///  so a second boundary between the two writings leaves entries a refresh counts,
///  which is why this control's report moved between whole runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settleEveryIndex(root: string): void;   // backdate the worktree's files, then write its index
/// ```
fn settle_every_index(root: &Path) {
    for index in 0..LINKED {
        let worktree: PathBuf = root.join(format!("w{index}"));
        // The files a quarter of an hour old, as the checkout's own files are when the fixture stages them.
        backdate(worktree.as_path());
        // The index written now, so every entry it records is provably older than the index.
        git(worktree.as_path(), &["update-index", "--refresh"]);
    }
}

/// A checkout with `LINKED` linked worktrees `w0`,
/// `w1`,
/// ... inside it,
/// each with an index,
/// just as `git worktree add` left them.
fn checkout_with_linked_just_as_the_add_left_it(name: &str) -> (PathBuf, PathBuf) {
    let parent: PathBuf = fixture(name);
    let root: PathBuf = make_checkout(parent.as_path(), "checkout");
    for index in 0..LINKED {
        git(
            root.as_path(),
            &[
                "worktree",
                "add",
                "--quiet",
                "--detach",
                format!("w{index}").as_str(),
            ],
        );
    }
    return (parent, root);
}

/// A checkout with `LINKED` linked worktrees `w0`,
/// `w1`,
/// ... inside it,
/// each with an index the fixture itself wrote.
fn checkout_with_linked(name: &str) -> (PathBuf, PathBuf) {
    let (parent, root) = checkout_with_linked_just_as_the_add_left_it(name);
    settle_every_index(root.as_path());
    return (parent, root);
}

/// Rewrite every index of `root` with `rewrite` on `host` and return the count and the lines.
fn refresh_with(
    root: &Path,
    host: &HostResources,
    rewrite: &Arc<RewriteOne>,
    flushes_to_disk: bool,
) -> (usize, Vec<String>) {
    let mut lines: Vec<String> = Vec::new();
    let request: AllIndexes = AllIndexes {
        root: root.to_path_buf(),
        lock: IndexLock::Acquire,
        references: Vec::new(),
        host: *host,
        flushes_to_disk,
        rewrite: Arc::clone(rewrite),
    };
    let count: usize = refresh_all_indexes_with(&request, &mut |text: &str| {
        lines.push(text.to_string());
    })
    .expect("the indexes were refreshed");
    return (count, lines);
}

/// The rewrites of all the indexes start before any has finished:
/// a point that needs all of them at once is passed only by parallel work.
#[test]
fn the_indexes_are_rewritten_side_by_side() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_indexes_are_rewritten_side_by_side",
        || {
            let _room: usize = room_for("the_indexes_are_rewritten_side_by_side", LINKED + 1);
            let (parent, root) = checkout_with_linked("index-parallel-overlap");
            let point: Arc<Rendezvous> = Arc::new(Rendezvous::new(LINKED + 1));
            let met: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
            let (at_the_point, met_it) = (Arc::clone(&point), Arc::clone(&met));
            let rewrite: Arc<RewriteOne> = Arc::new(
                move |index: &Path, tree: &Path, options: &RefreshOptions<'_>| {
                    if at_the_point.arrive() {
                        met_it.fetch_add(1, Ordering::SeqCst);
                    }
                    return refresh_index_file_with(index, tree, options);
                },
            );
            let (count, lines) = refresh_with(root.as_path(), &LARGE_HOST, &rewrite, false);
            assert_eq!(count, LINKED + 1);
            assert_eq!(met.load(Ordering::SeqCst), LINKED + 1, "{lines:#?}");
            remove(parent.as_path());
        },
    );
}

/// How long the whole refresh of the order control may take.
/// Why:
///  The checkout's job waits for the three worktrees' rewrites,
/// which cost what this fixture and this host make them cost;
/// a clock over that work fails a busy host while the pipeline is fine,
/// so the wait takes no clock and this bound covers the whole run,
/// and a job that never arrives is a named failure rather than a hang.
const ORDERING_RUN_ALLOWED: Duration = Duration::from_secs(150);

/// The checkout's index is reported first and then each worktree's by path,
/// though the checkout's index finishes last.
#[test]
fn the_report_keeps_the_order_of_the_checkout_then_its_worktrees() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_report_keeps_the_order_of_the_checkout_then_its_worktrees",
        || {
            // The checkout's own rewrite holds one place and waits for the others, so one more must be able to run; with room for
            //  all of them the wait below cannot depend on the CPUs this machine has.
            // The checkout's own rewrite waits inside its job for the others, so it holds a place while it waits: the room is one
            //  place more than the indexes, and a run whose waiting item took the last place its peers need cannot happen.
            let _room: usize = room_for(
                "the_report_keeps_the_order_of_the_checkout_then_its_worktrees",
                LINKED + 2,
            );
            let (parent, root) = checkout_with_linked("index-parallel-order");
            let others_done: Arc<Rendezvous> = Arc::new(Rendezvous::new(LINKED));
            let main_index: PathBuf = root.join(".git").join("index");
            let (mine, others) = (main_index.clone(), Arc::clone(&others_done));
            let rewrite: Arc<RewriteOne> = Arc::new(
                move |index: &Path, tree: &Path, options: &RefreshOptions<'_>| {
                    if index == mine.as_path() {
                        // The peers arrive only after their own rewrites, so this waits for their work; a clock here would fail a host
                        // whose work is slower than the clock, and `ORDERING_RUN_ALLOWED` bounds the run instead.
                        others.wait_for_target_without_a_clock();
                    }
                    let line: String = refresh_index_file_with(index, tree, options);
                    if index != mine.as_path() {
                        others.arrive_without_waiting();
                    }
                    return line;
                },
            );
            let refreshed = {
                let compared_root: PathBuf = root.clone();
                let held_rewrite: Arc<RewriteOne> = Arc::clone(&rewrite);
                // `false` is the stand-in's flush policy, as in every other control of this file but the one that states it.
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::finished_within_at(
                    ORDERING_RUN_ALLOWED,
                    move || {
                        return refresh_with(
                            compared_root.as_path(),
                            &LARGE_HOST,
                            &held_rewrite,
                            false,
                        );
                    },
                )
            };
            let Some((_count, lines)) = refreshed else {
                panic!(
                    "the checkout's index kept waiting for the worktrees' rewrites for longer than {ORDERING_RUN_ALLOWED:?}, so the report never finished; nothing here says the ordering is wrong, only that the run did not end"
                )
            };
            assert_eq!(lines.len(), LINKED + 1, "{lines:#?}");
            assert!(
                lines[0].starts_with(format!("index {}:", main_index.display()).as_str()),
                "{lines:#?}"
            );
            for index in 0..LINKED {
                assert!(
                    lines[index + 1].starts_with(
                        format!("index {}:", linked_index(root.as_path(), index).display())
                            .as_str()
                    ),
                    "{lines:#?}"
                );
            }
            remove(parent.as_path());
        },
    );
}

/// An index whose lock a Git command holds is skipped and said so;
/// every other index is rewritten.
#[test]
fn an_index_that_cannot_be_rewritten_leaves_the_others_rewritten() {
    let (parent, root) = checkout_with_linked("index-parallel-skip");
    std::fs::write(
        root.join(".git/worktrees/w0/index.lock"),
        whole_index_bytes(),
    )
    .expect("lock");
    let (count, lines) = refresh_with(
        root.as_path(),
        &LARGE_HOST,
        &(Arc::new(refresh_index_file_with) as Arc<RewriteOne>),
        false,
    );
    assert_eq!(count, LINKED + 1);
    assert_eq!(
        lines
            .iter()
            .filter(|line: &&String| {
                return line.contains("skipped (index.lock exists");
            })
            .count(),
        1,
        "{lines:#?}"
    );
    assert_eq!(
        lines
            .iter()
            .filter(|line: &&String| {
                return line.ends_with("entries refreshed");
            })
            .count(),
        LINKED,
        "{lines:#?}"
    );
    remove(parent.as_path());
}

/// The host's budget bounds the overlap:
/// on a host that may run few threads the overlap reaches that many and no more.
#[test]
fn the_budget_of_the_host_bounds_the_overlap() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_budget_of_the_host_bounds_the_overlap",
        || {
            let (parent, root) = checkout_with_linked("index-parallel-budget");
            let host: HostResources = HostResources {
                parallelism: 3,
                memory_available: None,
            };
            let allowed: usize = worker_budget(&BudgetRequest {
                items: LINKED + 1,
                per_item_memory: 1,
                ceiling: None,
                cap: None,
                host: &host,
            });
            assert!(
                allowed > 1 && allowed < LINKED + 1,
                "the control needs a bound between one and the indexes: {allowed}"
            );
            // The rewrites reach that bound only when the process itself allows as many at once.
            let _room: usize = room_for("the_budget_of_the_host_bounds_the_overlap", allowed);
            let running: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
            let busiest: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
            // The patience bounds only how long a run that never reaches the bound waits before it fails.
            let point: Arc<Rendezvous> = Arc::new(Rendezvous::impatient(allowed, PATIENCE));
            let (live, most, at_the_point) = (
                Arc::clone(&running),
                Arc::clone(&busiest),
                Arc::clone(&point),
            );
            let rewrite: Arc<RewriteOne> = Arc::new(
                move |index: &Path, tree: &Path, options: &RefreshOptions<'_>| {
                    let now: usize = live.fetch_add(1, Ordering::SeqCst) + 1;
                    most.fetch_max(now, Ordering::SeqCst);
                    at_the_point.arrive_at_the_bound(allowed);
                    let line: String = refresh_index_file_with(index, tree, options);
                    live.fetch_sub(1, Ordering::SeqCst);
                    return line;
                },
            );
            let (_count, lines) = refresh_with(root.as_path(), &host, &rewrite, false);
            assert_eq!(busiest.load(Ordering::SeqCst), allowed, "{lines:#?}");
            remove(parent.as_path());
        },
    );
}

/// What:
///  The lines the report of a run over `root` must hold:
///  the checkout's own index first and then each linked worktree's by path.
/// Why:
///  Two controls ask the same report of a fixture,
///  so the lines are built once here,
///  and one count a legitimate change to the fixture or to the rewrite breaks the controls that name it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordedLines(root: string): string[];
/// ```
fn recorded_lines(root: &Path) -> Vec<String> {
    let of_the_checkout: String = format!(
        "{CHECKOUT_ENTRIES_REFRESHED} of {TRACKED_FILES_IN_THE_FIXTURE_CHECKOUT} entries refreshed"
    );
    let of_a_worktree: String = format!(
        "{LINKED_ENTRIES_REFRESHED} of {TRACKED_FILES_IN_THE_FIXTURE_CHECKOUT} entries refreshed"
    );
    let mut expected: Vec<String> = vec![format!(
        "index {}: {of_the_checkout}",
        root.join(".git").join("index").display()
    )];
    for index in 0..LINKED {
        expected.push(format!(
            "index {}: {of_a_worktree}",
            linked_index(root, index).display()
        ));
    }
    return expected;
}

/// What a person reads is the report the code gave before this step,
/// line for line and in the order of the checkout's index first and then each worktree's by path.
#[test]
fn the_lines_of_a_run_are_the_ones_recorded_before_the_step() {
    let (parent, root) = checkout_with_linked("index-parallel-lines");
    let (count, lines) = refresh_with(
        root.as_path(),
        &LARGE_HOST,
        &(Arc::new(refresh_index_file_with) as Arc<RewriteOne>),
        false,
    );
    assert_eq!(count, LINKED + 1);
    assert_eq!(
        lines,
        recorded_lines(root.as_path()),
        "the report of a run is no longer the one recorded before this step"
    );
    remove(parent.as_path());
}

/// What:
///  Ask a run over a fixture,
///  whose linked worktree indexes the clock crossed a second inside,
///  for its report,
///  and assert that it is the recorded one.
/// Why:
///  Two controls ask this of the two boundaries a whole library run met,
///  so the making,
///  the planting and the assertion are written once here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertTheRecordedLinesAfterABoundary(name: string, boundary: TheSecondBoundary): void;
/// ```
fn assert_the_recorded_lines_after_a_boundary(
    name: &str,
    boundary: TheSecondBoundary,
) {
    let (parent, root) = checkout_with_linked_just_as_the_add_left_it(name);
    // The boundary the clock made, written by the fixture itself.
    let _planted: usize = plant_the_boundary(root.as_path(), boundary);
    // What the fixture now does about it: every index written a quarter of an hour after its entries.
    settle_every_index(root.as_path());
    let (count, lines) = refresh_with(
        root.as_path(),
        &LARGE_HOST,
        &(Arc::new(refresh_index_file_with) as Arc<RewriteOne>),
        false,
    );
    assert_eq!(count, LINKED + 1);
    assert_eq!(
        lines,
        recorded_lines(root.as_path()),
        "the report of a run is no longer the one recorded before this step: a second boundary inside git worktree add moved it"
    );
    remove(parent.as_path());
}

/// What:
///  The report of a run is the one recorded before the step when the clock crossed a second after every
///  countable file of each worktree had been written and before its index,
///  which is the `6 of 7` a whole library run met.
/// Why:
///  `git worktree add` wrote a worktree's index in the same act as the files it checks out,
///  so a second boundary between the two writings leaves entries a refresh counts;
///  this control plants that boundary inside the fixture's own making,
///  so a run meets what a loaded machine made the clock do on purpose,
///  and then asks what the fixture's own settling makes of it.
/// The log of this control before the settling existed,
///  red at its own assertion,
/// is `doc/a-linked-worktrees-index-second-no-longer-decides-the-report-of-a-run-2026-12-08-evidence/the-two-planted-controls-red-before-the-fixture-settled-every-index.txt`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assertTheRecordedLinesAfterABoundary(name, 'every countable file in the earlier second');
/// ```
#[test]
fn the_lines_of_a_run_are_the_ones_recorded_after_the_whole_add_crossed_a_second() {
    assert_the_recorded_lines_after_a_boundary(
        "index-parallel-lines-after-the-whole-add-crossed",
        TheSecondBoundary::EveryCountableFileInTheEarlierSecond,
    );
}

/// What:
///  The report of a run is the one recorded before the step when the clock crossed a second after three of a
///  worktree's countable files had been written and before its index,
///  which is the `3 of 7` another whole library run met.
/// Why:
///  A boundary that leaves only some files in the earlier second is the state a loaded machine made often,
///  and it is the one no settled fixture can share by accident.
/// The log of this control before the settling existed,
///  red at its own assertion,
/// is `doc/a-linked-worktrees-index-second-no-longer-decides-the-report-of-a-run-2026-12-08-evidence/the-two-planted-controls-red-before-the-fixture-settled-every-index.txt`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assertTheRecordedLinesAfterABoundary(name, 'three files in the earlier second');
/// ```
#[test]
fn the_lines_of_a_run_are_the_ones_recorded_after_three_files_fell_in_the_earlier_second() {
    assert_the_recorded_lines_after_a_boundary(
        "index-parallel-lines-after-three-files-crossed",
        TheSecondBoundary::ThreeFilesInTheEarlierSecond,
    );
}

/// What:
///  A planted boundary of three files with the fixture's settling taken out moves the report,
///  so the controls beside this one are shown able to notice such a boundary.
/// Why:
///  `AGENTS.md` rule `QPC`:
///  a reading that finds no difference counts only from a probe proven able to show one,
///  and this is that proof.
///  The other boundary this round plants leaves every countable file in the earlier second,
///  whose report is `6 of 7`,
///  which is the count the settled fixture reports too;
///  no report can tell that boundary from the settled one,
///  so this control asks the boundary that a report can tell apart.
/// The log of this control with the boundary's own plant taken out of it for one run,
/// red at its own assertion,
/// is `doc/a-linked-worktrees-index-second-no-longer-decides-the-report-of-a-run-2026-12-08-evidence/the-positive-control-red-with-the-plant-taken-out.txt`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { parent, root } = checkoutJustAsTheAddLeftIt(name);
/// const planted = plantTheBoundary(root, 'three files in the earlier second');
/// const lines = report(root);   // no settling
/// assert(lines.slice(1).every((line) => line.endsWith(`${planted} of 7 entries refreshed`)));
/// assert(lines differs from recordedLines(root));
/// ```
#[test]
fn a_boundary_with_no_settling_moves_the_report() {
    let (parent, root) =
        checkout_with_linked_just_as_the_add_left_it("index-parallel-lines-with-no-settling");
    let planted: usize = plant_the_boundary(
        root.as_path(),
        TheSecondBoundary::ThreeFilesInTheEarlierSecond,
    );
    let (count, lines) = refresh_with(
        root.as_path(),
        &LARGE_HOST,
        &(Arc::new(refresh_index_file_with) as Arc<RewriteOne>),
        false,
    );
    assert_eq!(count, LINKED + 1, "{lines:#?}");
    let of_a_worktree: String =
        format!("{planted} of {TRACKED_FILES_IN_THE_FIXTURE_CHECKOUT} entries refreshed");
    for index in 0..LINKED {
        assert!(
            lines[index + 1].ends_with(of_a_worktree.as_str()),
            "a worktree's line carries the count the planted boundary leaves: {lines:#?}"
        );
    }
    assert_ne!(
        lines,
        recorded_lines(root.as_path()),
        "a planted boundary with the settling taken out moves the report, so the controls beside this one can notice one"
    );
    remove(parent.as_path());
}

/// What:
///  Every rewrite runs inside the process's runtime,
/// as a job of its blocking pool,
/// and not on a thread of its own.
/// Why:
///   This is the whole of the conversion:
/// the rewrites used to run on scoped threads,
/// where the process's runtime is not entered at all,
///  and the runtime is what the owner asked every wait to sit on.
#[test]
fn the_rewrites_run_on_the_processs_runtime() {
    let (parent, root) = checkout_with_linked("index-parallel-runtime");
    let probe: Arc<std::sync::Mutex<Vec<bool>>> = Arc::new(std::sync::Mutex::new(Vec::new()));
    let inside = Arc::clone(&probe);
    let rewrite: Arc<RewriteOne> = Arc::new(
        move |index: &Path, tree: &Path, options: &RefreshOptions<'_>| {
            inside
                .lock()
                .expect("lock")
                .push(tokio::runtime::Handle::try_current().is_ok());
            return refresh_index_file_with(index, tree, options);
        },
    );
    let (_count, lines) = refresh_with(root.as_path(), &LARGE_HOST, &rewrite, false);
    let seen: Vec<bool> = probe.lock().expect("lock").clone();
    assert_eq!(
        seen,
        vec![true; LINKED + 1],
        "a rewrite ran outside the process's runtime: {lines:#?}"
    );
    remove(parent.as_path());
}

/// A rewrite waits for the one place the process's blocking pool has:
/// only a job of the pool takes one,
/// and work that ran on a worker of the runtime instead would start at once.
/// The bound and the count of the jobs waiting for a place belong to the whole process,
/// so the control runs its body in a child of its own (`process_wide_state_child_test_support.rs`),
/// as the debt ledger's item 3a asks (issue 6496).
#[test]
fn the_rewrites_take_places_of_the_processs_bound_on_blocking_jobs() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_rewrites_take_places_of_the_processs_bound_on_blocking_jobs",
        || {
            let (parent, root) = checkout_with_linked("index-parallel-a-place-of-the-bound");
            let (given_back, finished) = hold_the_only_place();
            let started_after: Arc<std::sync::Mutex<Vec<bool>>> =
                Arc::new(std::sync::Mutex::new(Vec::new()));
            let (began, given) = (Arc::clone(&started_after), Arc::clone(&given_back));
            let rewrite: Arc<RewriteOne> = Arc::new(
                move |index: &Path, tree: &Path, options: &RefreshOptions<'_>| {
                    began
                        .lock()
                        .expect("lock")
                        .push(given.load(Ordering::SeqCst));
                    return refresh_index_file_with(index, tree, options);
                },
            );
            let (count, lines) = refresh_with(root.as_path(), &LARGE_HOST, &rewrite, false);
            assert_eq!(count, LINKED + 1, "{lines:#?}");
            let seen: Vec<bool> = started_after.lock().expect("lock").clone();
            assert_eq!(
                seen,
                vec![true; LINKED + 1],
                "a rewrite started while another job held the only place of the process's bound, so it did not take one: {lines:#?}"
            );
            // The holder gives its place back when a job of this work asks for one, so this is the proof that the work
            //  reached the process's bound instead of starting at once.
            assert!(
                finished
                    .recv_timeout(PATIENCE)
                    .expect("the job that holds the place never returned"),
                "no job of the work under test asked for a place of the process's bound, so it did not take one"
            );
            remove(parent.as_path());
        },
    );
}

/// What:
///  An index whose rewrite installed the file and then ended without a result is not reported as one nobody touched.
/// Why:
///  "The indexes stay as they were" is a promise about the person's data;
///  a step that ended without a result after it installed its index breaks it,
///  so the report must keep that uncertainty.
#[test]
fn an_index_whose_rewrite_ended_without_a_result_is_not_promised_to_be_as_it_was() {
    let (parent, root) = checkout_with_linked("index-ends-without-a-result");
    let main_index: PathBuf = root.join(".git").join("index");
    let installed: Arc<std::sync::atomic::AtomicBool> =
        Arc::new(std::sync::atomic::AtomicBool::new(false));
    let (panicking, did_install) = (main_index.clone(), Arc::clone(&installed));
    let rewrite: Arc<RewriteOne> = Arc::new(
        move |index: &Path, tree: &Path, options: &RefreshOptions<'_>| {
            let report: RefreshReport = refresh_index_file_report(index, tree, options);
            if index == panicking.as_path() {
                // The index is installed and then the step ends without a result, as a defect inside it would.
                assert_eq!(
                    report.status,
                    RefreshStatus::Refreshed,
                    "the control needs an index this run installs before it ends"
                );
                did_install.store(true, Ordering::SeqCst);
                panic!("the rewrite installed its index and then panicked");
            }
            return report.line;
        },
    );
    let mut lines: Vec<String> = Vec::new();
    let request: AllIndexes = AllIndexes {
        root: root.clone(),
        lock: IndexLock::Acquire,
        references: Vec::new(),
        host: LARGE_HOST,
        flushes_to_disk: false,
        rewrite,
    };
    let outcome: Result<usize, MigrateError> =
        refresh_all_indexes_with(&request, &mut |text: &str| {
            lines.push(text.to_string());
        });
    assert!(
        installed.load(Ordering::SeqCst),
        "the rewrite of the checkout's index installed it before it ended, so a claim that it stays as it was is false"
    );
    let refused: MigrateError =
        outcome.expect_err("a rewrite that ended without a result fails the call");
    let text: String = refused.to_string();
    assert!(
        !text.contains("stay as they were"),
        "the report promised an unchanged index although the rewrite had installed one: {text}"
    );
    assert!(
        text.contains("not known"),
        "the report must keep the uncertainty about an index it cannot vouch for: {text}"
    );
    assert!(
        lines.iter().any(|line: &String| {
            return line.contains("without a known result");
        }),
        "the line of that index says its rewrite ended without a known result: {lines:#?}"
    );
    remove(parent.as_path());
}

/// What:
///  A report whose first job could not be started names no index,
/// leaves every index untouched,
///  and says the refused step will not run.
///  With the preparation itself a job of the blocking pool (`prepare_the_run`),
/// a process with no thread to start now fails at the preparation,
///  so the rewrites are never even queued:
/// no rewrite runs after the report,
/// before or after the pool runs what it queued.
/// Why:
///  A report that never reached an index must not say anything about one,
/// and "the indexes stay as they were" must hold however the run ended.
///  `BlockingJobError::NoThreadToStart` is the one end that promises the step will not run:
/// the process's bound on blocking jobs takes one claim on the closure it queues,
/// before that closure's first effect,
///  and takes the same claim when it answers that no thread could start it,
/// so the report that reads that answer may promise the indexes are as they were.
///  The control lets the pool run what it queued before it asserts that no rewrite ran afterwards:
///  the job it asks for after the queued one runs after it,
/// because the pool's queue is one queue whose back is pushed to and whose front is popped,
///  and `TOKIO_UNSTABLE_SHARDED_BLOCKING_QUEUE`,
/// read by `sharded_blocking_queue_default` in `tokio-1.54.1/src/runtime/builder.rs`,
/// is the only thing that would make it shards,
///  which this crate never sets.
///  The promise about a queued rewrite belongs to the control beside this one in
/// `subvolume_index_refresh_of_every_worktree_tests.rs`,
/// which runs one item and so reaches a queued rewrite;
///  this whole-report face cannot,
/// because its first job is the preparation.
/// The control runs in a child whose process limit is one,
/// because only a refused thread start ends a run this way.
#[test]
fn a_report_that_says_an_index_could_not_be_started_leaves_no_job_that_can_rewrite_it() {
    // The body refuses every thread of the process it runs in, so it belongs to the child alone (issue 6496),
    // which this helper starts and never runs in this process.
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::no_threads_child_test_support::run_the_body_where_no_thread_can_start(
        module_path!(),
        "a_report_that_says_an_index_could_not_be_started_leaves_no_job_that_can_rewrite_it",
        || {
            // A runtime with workers of its own, and a fixture made by a Git that is allowed to start.
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::no_threads_child_test_support::let_threads_start_again()
                .expect("the process limit rises");
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async {}).expect("the runtime");
            let (parent, root) = checkout_with_linked("index-could-not-be-started");
            // Every thread this process starts is refused now, so the run's first job, the preparation, is queued and
            //  cannot start, and no rewrite is ever asked for.
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::no_threads_child_test_support::refuse_threads_again()
                .expect("the process limit falls");
            let ran: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
            let counter: Arc<AtomicUsize> = Arc::clone(&ran);
            let rewrite: Arc<RewriteOne> = Arc::new(
                move |index: &Path, tree: &Path, options: &RefreshOptions<'_>| {
                    counter.fetch_add(1, Ordering::SeqCst);
                    return refresh_index_file_with(index, tree, options);
                },
            );
            let mut lines: Vec<String> = Vec::new();
            let request: AllIndexes = AllIndexes {
                root: root.clone(),
                lock: IndexLock::Acquire,
                references: Vec::new(),
                host: LARGE_HOST,
                flushes_to_disk: false,
                rewrite,
            };
            let refused: MigrateError = refresh_all_indexes_with(&request, &mut |text: &str| {
                lines.push(text.to_string());
            })
            .expect_err("a thread is refused for the preparation, so the run fails");
            assert_eq!(
                ran.load(Ordering::SeqCst),
                0,
                "no rewrite ran before a thread was free"
            );
            // What:     the report's own words, and the lines it said about indexes.
            // Why:      a run that ended before it reached an index has nothing to say about one, and must say the
            //           refused step will not run rather than that its result is not known.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const said = refused.toString();
            // assert(lines.length === 0);
            // ```
            let said: String = refused.to_string();
            assert!(
                lines.is_empty(),
                "the run ended before it reached an index, so it said nothing about one: {lines:#?}"
            );
            assert!(
                said.contains("will not run"),
                "the report must say the refused step will not run and changed nothing: {said}"
            );
            assert!(
                !said.contains("given up on before it could start"),
                "the report must not say an index was given up on, because the run ended before any rewrite was queued: {said}"
            );
            // What:     a thread may start again, and the pool's first new thread runs what it queued.
            // Why:      the job awaited here is queued after the preparation's job and one queue is run front first,
            //           so this job's own run proves the queued closure had its turn and can no longer write an index.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const afterTheQueue = await runOnRuntime(() => runBlockingJobWithinTheBudget(() => {}));
            // ```
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::no_threads_child_test_support::let_threads_start_again()
                .expect("the process limit rises again");
            let after_the_queue: Result<
                Result<(), monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::BlockingJobError>,
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::what_a_built_runtime_is::RuntimeError,
            > = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async {
                return monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_blocking_job_within_the_budget(
                    || (),
                )
                .await;
            });
            assert!(
                matches!(after_the_queue, Ok(Ok(()))),
                "the job that starts the pool's first thread and runs behind the queued preparation ran: {after_the_queue:?}"
            );
            let ran_afterwards: usize = ran.load(Ordering::SeqCst);
            assert_eq!(
                ran_afterwards, 0,
                "the pool ran what its refusal queued, and {ran_afterwards} rewrite(s) ran afterwards, so the indexes are not as they were: {said}"
            );
            remove(parent.as_path());
        },
    );
}

/// How long the control of the preparation waits for the refresh to give up on its own.
/// The refresh's own timeout is `REFRESH_STOP_BY`,
/// far below this,
/// so only a runtime blocked before the first await can make this wait run out.
const PREPARATION_STOP_BY: Duration = Duration::from_secs(5);

/// The timeout the control puts around the refresh itself:
/// a preparation read that hangs must not outlast it.
const REFRESH_STOP_BY: Duration = Duration::from_millis(200);

/// What:
///  A refresh whose preparation read hangs gives up in bounded time,
///  because that read is a job of the blocking pool and never runs on the thread that polls the runtime.
/// Why:
///  The first thing `refresh_all_indexes_awaiting` reads is the repository's configuration,
/// with a synchronous `std::fs::read` (`subvolume_index_files::repository_hash_length`).
/// Opening a named pipe with no writer blocks until one comes,
///  so on the runtime's own thread the future never reaches an await,
/// no timeout can expire,
/// and every other task of that runtime stops with it ("nothing should ever wait forever").
#[test]
fn a_preparation_read_that_hangs_leaves_the_runtime_free_and_its_timeout_expires() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_preparation_read_that_hangs_leaves_the_runtime_free_and_its_timeout_expires",
        || {
            let (parent, root) = checkout_with_linked("index-preparation-hangs");
            let config: PathBuf = root.join(".git").join("config");
            let kept: PathBuf = root.join(".git").join("config.kept");
            std::fs::rename(&config, &kept).expect("the configuration is kept");
            let named = std::ffi::CString::new(config.to_str().expect("UTF-8")).expect("no NUL");
            // SAFETY: `mkfifo` takes a NUL-terminated path and a mode, and touches no memory.
            assert_eq!(
                unsafe { libc::mkfifo(named.as_ptr(), 0o600) },
                0,
                "the named pipe at the configuration"
            );
            let request: AllIndexes = AllIndexes {
                root: root.clone(),
                lock: IndexLock::Acquire,
                references: Vec::new(),
                host: LARGE_HOST,
                flushes_to_disk: false,
                rewrite: Arc::new(refresh_index_file_with),
            };
            // The process's only place is held by another job, so the preparation this run sends to the pool never starts and no
            //  reader ever opens the pipe: the state a reviewer of this control found the cleanup hanging in.
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::hold_the_blocking_jobs_to(
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::ONE_PLACE,
            );
            let (holding, held) = std::sync::mpsc::channel::<()>();
            let (release, waiting) = std::sync::mpsc::channel::<()>();
            let busy = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::spawn_on_runtime(async move {
                let _outcome =
                    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_blocking_job_within_the_budget(
                        move || {
                            let _told = holding.send(());
                            let _ = waiting.recv();
                        },
                    )
                    .await;
            });
            assert!(
                busy.is_some(),
                "the runtime has a worker, so a place of the blocking pool can be held"
            );
            assert!(
                held.recv_timeout(PATIENCE).is_ok(),
                "the job that holds the only place never started"
            );
            let (told, heard) = std::sync::mpsc::channel::<&'static str>();
            let refresh = std::thread::spawn(move || {
                // A runtime of its own, so a thread this control hangs cannot take the suite with it.
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .expect("a current-thread runtime");
                let ended = runtime.block_on(async move {
                    let mut sink: Vec<String> = Vec::new();
                    let outcome = tokio::time::timeout(
                        REFRESH_STOP_BY,
                        refresh_all_indexes_awaiting(&request, &mut sink),
                    )
                    .await;
                    return match outcome {
                        Ok(Ok(_count)) => "the refresh finished",
                        Ok(Err(_refused)) => "the refresh failed",
                        Err(_elapsed) => "the refresh gave up",
                    };
                });
                let _told = told.send(ended);
                // The runtime keeps its blocking pool until it is dropped, and one job may still be opening the pipe.
                std::mem::forget(runtime);
            });
            let answered: Result<&'static str, std::sync::mpsc::RecvTimeoutError> =
                heard.recv_timeout(PREPARATION_STOP_BY);
            // The place goes back, so the job the pool queued is not left waiting in this process.
            let _let_go = release.send(());
            // The cleanup runs on a thread and is waited for with a bound, because it must not hang where no reader can come.
            let (cleaned, cleaning) = std::sync::mpsc::channel::<bool>();
            let pipe: PathBuf = config.clone();
            let tidy = std::thread::spawn(move || {
                // A writer, if a reader is blocked, gives it an empty file and closes; with no reader the open fails and this
                //  control says so instead of waiting for a writer's partner that cannot come.
                let opened = std::fs::OpenOptions::new()
                    .write(true)
                    .custom_flags(libc::O_NONBLOCK)
                    .open(&pipe);
                let met_a_reader: bool = opened.is_ok();
                drop(opened);
                let joined: bool = refresh.join().is_ok();
                let _told = cleaned.send(met_a_reader && joined);
            });
            let cleanup_ended = cleaning.recv_timeout(PREPARATION_STOP_BY);
            // The thread is joined only once it has answered, because a thread blocked in the open cannot be joined at all.
            assert!(
                cleanup_ended.is_ok(),
                "the control's cleanup did not end within {} ms: opening the named pipe for a reader that can never come waits for ever",
                PREPARATION_STOP_BY.as_millis()
            );
            let met_a_reader: bool = cleanup_ended.expect("the cleanup answered");
            let _ended = tidy.join();
            assert!(
                !met_a_reader,
                "nothing opened the named pipe, so the cleanup's writer found no reader"
            );
            std::fs::remove_file(&config).expect("the named pipe goes");
            std::fs::rename(&kept, &config).expect("the configuration comes back");
            remove(parent.as_path());
            let said: &'static str =
                answered.expect("the refresh answered within the control's wait");
            assert_eq!(
                said, "the refresh gave up",
                "a preparation read that hangs must be a job of the blocking pool, so the runtime stays free and the refresh's own timeout expires"
            );
        },
    );
}

/// What:
///  The syncs a run of the rewrites made and skipped,
///  read from the shared write step's own count.
/// Why:
///   A rewrite installs its index on a job of the blocking pool,
/// which is not the calling thread,
/// so whether the run's answer about the disk reached it shows only in that count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// syncCounts.take(); refreshWith(root, host, flushes); return syncCounts.take();
/// ```
/// The counts are the whole process's,
/// because the rewrite jobs made them on threads of the pool,
/// so a control that reads them runs its body in a child of its own
/// and never takes another control's syncs (`process_wide_state_child_test_support.rs`).
fn syncs_of(
    work: impl FnOnce()
) -> crate::converting_the_main_checkout::subvolume_file_write_steps::sync_counts::SyncCounts {
    let _taken = crate::converting_the_main_checkout::subvolume_file_write_steps::sync_counts::take_sync_counts();
    work();
    return crate::converting_the_main_checkout::subvolume_file_write_steps::sync_counts::take_sync_counts();
}

/// A run told that its writes stay in memory installs its indexes through the shared step and flushes nothing,
/// though it runs its rewrites on threads of the pool,
/// which are not the calling thread's.
#[test]
fn a_run_kept_in_memory_flushes_no_index_though_its_rewrites_run_elsewhere() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_run_kept_in_memory_flushes_no_index_though_its_rewrites_run_elsewhere",
        || {
            let (parent, root) = checkout_with_linked("index-kept-in-memory");
            let counts = syncs_of(|| {
                let (count, _lines) = refresh_with(
                    root.as_path(),
                    &LARGE_HOST,
                    &(Arc::new(refresh_index_file_with) as Arc<RewriteOne>),
                    false,
                );
                assert_eq!(count, LINKED + 1);
            });
            assert_eq!(counts.made, 0, "no flush reached the kernel: {counts:?}");
            assert!(
                counts.skipped >= LINKED + 1,
                "every index's install asked the shared step on its own thread: {counts:?}"
            );
            remove(parent.as_path());
        },
    );
}

/// The same run told that its writes reach the disk makes them,
/// so the count above is a measurement and not a constant.
#[test]
fn a_run_that_flushes_reaches_the_disk_for_every_index() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_run_that_flushes_reaches_the_disk_for_every_index",
        || {
            let (parent, root) = checkout_with_linked("index-flushing");
            let counts = syncs_of(|| {
                let (count, _lines) = refresh_with(
                    root.as_path(),
                    &LARGE_HOST,
                    &(Arc::new(refresh_index_file_with) as Arc<RewriteOne>),
                    true,
                );
                assert_eq!(count, LINKED + 1);
            });
            assert!(
                counts.made >= LINKED + 1,
                "every index's install reached the disk on its own thread: {counts:?}"
            );
            assert_eq!(
                counts.skipped, 0,
                "nothing was skipped where the run flushes: {counts:?}"
            );
            remove(parent.as_path());
        },
    );
}

fn whole_index_bytes() -> Vec<u8> {
    let mut bytes: Vec<u8> = b"DIRC\0\0\0\x02\0\0\0\0".to_vec();
    let checksum: [u8; 20] =
        crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha1(
            bytes.as_slice(),
        );
    bytes.extend_from_slice(&checksum);
    return bytes;
}
