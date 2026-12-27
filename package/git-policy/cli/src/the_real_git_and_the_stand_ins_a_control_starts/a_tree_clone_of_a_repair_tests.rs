//! The tree clone:
//! contents,
//! modes,
//! times,
//! links kept verbatim,
//! an existing destination refused,
//! parallel and serial agree.

use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_tree_clone::clone_tree;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_tree_clone::clone_tree_awaiting;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_tree_clone_placing::place_one_file_for_a_control;
use std::path::Path;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_tree_clone_entries_and_places::Cloned;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_tree_clone_entries_and_places::PARALLEL_MIN_ENTRIES;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::os::unix::fs::{
    MetadataExt,
    PermissionsExt,
    symlink,
};
use std::path::PathBuf;
use std::time::Duration;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::descriptor_limit_child_test_support::{
    child_directory,
    leave_free,
    open_descriptors,
    restore_limit,
    set_soft_limit,
    started_this_test_in_a_child,
};

/// More files than any single worker slice,
/// so the parallel path really splits the work.
const MANY_FILES: usize = 64;

/// The copy of one file this program hands the tree placing,
/// which is the program's own exclusive copy:
/// a clone of this program's that made a destination an overwritable one would prove nothing of the repair.
fn the_programs_copy() -> monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_tree_clone_placing::CopyFileExclusively{
    return crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_file_copying::copy_file_exclusive;
}

/// A source with nested directories,
/// an executable,
/// a link with a relative target,
/// and an old modification time.
fn build_source(root: &Path) -> PathBuf {
    let source: PathBuf = root.join("source");
    std::fs::create_dir_all(source.join("deps/nested")).expect("directories");
    std::fs::write(source.join("deps/nested/lib.rlib"), b"library bytes").expect("file");
    std::fs::write(source.join("tool"), b"binary bytes").expect("tool");
    std::fs::set_permissions(source.join("tool"), std::fs::Permissions::from_mode(0o750))
        .expect("mode");
    symlink("../outside/target", source.join("deps/link")).expect("link");
    for index in 0..MANY_FILES {
        std::fs::write(
            source.join(format!("deps/file-{index}")),
            format!("{index}"),
        )
        .expect("many");
    }
    let old: std::time::SystemTime =
        std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
    let file: std::fs::File = std::fs::File::options()
        .write(true)
        .open(source.join("deps/nested/lib.rlib"))
        .expect("open for times");
    file.set_modified(old).expect("set modified");
    return source;
}

/// Contents,
/// modes and modification times are the source's;
/// a link keeps its exact target text.
#[test]
fn clones_contents_modes_times_and_links() {
    let root: PathBuf = fixture("tree-clone-faithful");
    let source: PathBuf = build_source(&root);
    let destination: PathBuf = root.join("destination");
    let made: usize = clone_tree(&source, &destination, 1, the_programs_copy())
        .expect("clone")
        .made;
    assert!(made > MANY_FILES, "made {made}");
    assert_eq!(
        std::fs::read(destination.join("deps/nested/lib.rlib")).expect("lib"),
        b"library bytes"
    );
    let tool = std::fs::metadata(destination.join("tool")).expect("tool metadata");
    assert_eq!(tool.permissions().mode() & 0o777, 0o750);
    let before = std::fs::metadata(source.join("deps/nested/lib.rlib")).expect("source");
    let after = std::fs::metadata(destination.join("deps/nested/lib.rlib")).expect("destination");
    assert_eq!(
        (after.mtime(), after.mtime_nsec()),
        (before.mtime(), before.mtime_nsec())
    );
    assert_eq!(
        std::fs::read_link(destination.join("deps/link")).expect("link"),
        PathBuf::from("../outside/target")
    );
    remove(&root);
}

/// The clone shares no hard link with the source:
/// changing the clone leaves the source alone.
#[test]
fn a_changed_clone_leaves_the_source_alone() {
    let root: PathBuf = fixture("tree-clone-independent");
    let source: PathBuf = build_source(&root);
    let destination: PathBuf = root.join("destination");
    clone_tree(&source, &destination, 1, the_programs_copy()).expect("clone");
    std::fs::write(destination.join("tool"), b"changed in the clone").expect("write clone");
    assert_eq!(
        std::fs::read(source.join("tool")).expect("source tool"),
        b"binary bytes"
    );
    remove(&root);
}

/// An existing destination is refused and left as it was.
#[test]
fn refuses_an_existing_destination() {
    let root: PathBuf = fixture("tree-clone-existing");
    let source: PathBuf = build_source(&root);
    let destination: PathBuf = root.join("destination");
    std::fs::create_dir_all(&destination).expect("destination");
    std::fs::write(destination.join("keep"), b"kept").expect("keep");
    assert!(clone_tree(&source, &destination, 1, the_programs_copy()).is_err());
    assert_eq!(
        std::fs::read(destination.join("keep")).expect("kept"),
        b"kept"
    );
    assert!(!destination.join("tool").exists());
    remove(&root);
}

/// Several workers make the same tree as one worker.
#[test]
fn parallel_and_serial_clones_agree() {
    let root: PathBuf = fixture("tree-clone-parallel");
    let source: PathBuf = build_source(&root);
    let serial: PathBuf = root.join("serial");
    let parallel: PathBuf = root.join("parallel");
    let one: usize = clone_tree(&source, &serial, 1, the_programs_copy())
        .expect("serial")
        .made;
    let several: usize = clone_tree(&source, &parallel, 4, the_programs_copy())
        .expect("parallel")
        .made;
    assert_eq!(one, several);
    for index in 0..MANY_FILES {
        let name: String = format!("deps/file-{index}");
        assert_eq!(
            std::fs::read(parallel.join(&name)).expect("parallel file"),
            format!("{index}").into_bytes()
        );
    }
    remove(&root);
}

/// A missing source is an error naming it.
#[test]
fn a_missing_source_is_an_error() {
    let root: PathBuf = fixture("tree-clone-missing");
    let error: String = clone_tree(
        root.join("absent").as_path(),
        root.join("destination").as_path(),
        1,
        the_programs_copy(),
    )
    .expect_err("missing source");
    assert!(error.contains("absent"), "{error}");
    remove(&root);
}

/// Every entry of a tree as its path below `root`,
/// its mode and,
/// for a readable file,
/// its bytes;
/// the source must come out of a clone exactly as it went in.
fn describe(root: &Path) -> Vec<(PathBuf, u32, Option<Vec<u8>>)> {
    let mut found: Vec<(PathBuf, u32, Option<Vec<u8>>)> = Vec::new();
    let mut pending: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        let Ok(listing) = std::fs::read_dir(&directory) else {
            continue;
        };
        for item in listing.flatten() {
            let metadata = std::fs::symlink_metadata(item.path()).expect("metadata");
            if metadata.is_dir() {
                pending.push(item.path());
            }
            found.push((
                item.path().strip_prefix(root).expect("below").to_path_buf(),
                metadata.permissions().mode(),
                if metadata.is_file() {
                    std::fs::read(item.path()).ok()
                } else {
                    None
                },
            ));
        }
    }
    found.sort();
    return found;
}

/// A file a test left with no read permission stops nothing:
/// every other file is cloned,
/// the unreadable one is named as left out and is not in the destination,
/// and the source is exactly as it was.
#[test]
fn an_unreadable_file_is_left_out_and_everything_else_is_cloned() {
    let root: PathBuf = fixture("tree-clone-unreadable-file");
    let source: PathBuf = build_source(&root);
    std::fs::create_dir_all(source.join("scratch/deep")).expect("scratch");
    std::fs::write(source.join("scratch/deep/cmdline"), b"private").expect("unreadable file");
    std::fs::set_permissions(
        source.join("scratch/deep/cmdline"),
        std::fs::Permissions::from_mode(0o000),
    )
    .expect("no access");
    std::fs::write(source.join("scratch/deep/after"), b"readable").expect("neighbour");
    let before = describe(&source);
    let destination: PathBuf = root.join("destination");
    let cloned: Cloned = clone_tree(&source, &destination, 1, the_programs_copy())
        .expect("the clone finishes past the unreadable file");
    assert_eq!(cloned.left_out, vec![PathBuf::from("scratch/deep/cmdline")]);
    assert!(
        !destination.join("scratch/deep/cmdline").exists(),
        "no placeholder and no partial file"
    );
    assert_eq!(
        std::fs::read(destination.join("scratch/deep/after")).expect("neighbour"),
        b"readable"
    );
    assert_eq!(
        std::fs::read(destination.join("deps/nested/lib.rlib")).expect("library"),
        b"library bytes"
    );
    assert_eq!(describe(&source), before, "the source is untouched");
    std::fs::set_permissions(
        source.join("scratch/deep/cmdline"),
        std::fs::Permissions::from_mode(0o600),
    )
    .expect("give access back");
    remove(&root);
}

/// A directory with no read permission is made empty with its own mode and named as left out;
/// its siblings are cloned.
#[test]
fn an_unreadable_directory_is_made_empty_and_left_out() {
    let root: PathBuf = fixture("tree-clone-unreadable-directory");
    let source: PathBuf = build_source(&root);
    std::fs::create_dir_all(source.join("scratch/locked")).expect("locked");
    std::fs::write(source.join("scratch/locked/inside"), b"hidden").expect("inside");
    std::fs::set_permissions(
        source.join("scratch/locked"),
        std::fs::Permissions::from_mode(0o000),
    )
    .expect("no access");
    let destination: PathBuf = root.join("destination");
    let cloned: Cloned = clone_tree(&source, &destination, 1, the_programs_copy())
        .expect("the clone finishes past the unreadable directory");
    assert_eq!(cloned.left_out, vec![PathBuf::from("scratch/locked")]);
    let made = std::fs::metadata(destination.join("scratch/locked")).expect("the directory exists");
    assert_eq!(made.permissions().mode() & 0o777, 0o000);
    assert_eq!(
        std::fs::read(destination.join("tool")).expect("sibling"),
        b"binary bytes"
    );
    std::fs::set_permissions(
        source.join("scratch/locked"),
        std::fs::Permissions::from_mode(0o700),
    )
    .expect("give access back");
    std::fs::set_permissions(
        destination.join("scratch/locked"),
        std::fs::Permissions::from_mode(0o700),
    )
    .expect("give access back");
    remove(&root);
}

/// What:
///  A clone that cannot read one source file never removes a file another command put where that entry goes.
/// Why:
///  The cleanup branch removed the destination whenever the copy failed,
///  and a create that found another command's file fails before this clone made anything:
///  the wrong result is loss of that command's file,
///  which issue 6426's state F27 names with a review that reproduced it.
///  The interleaving that state needs is placed here rather than timed:
///  the listing holds the entry,
///  the destination already holds another command's file,
///  and the source file cannot be read.
#[test]
fn a_clone_never_removes_a_file_another_command_put_at_the_entrys_place() {
    let root: PathBuf = fixture("tree-clone-another-commands-file");
    let source: PathBuf = root.join("source");
    let destination: PathBuf = root.join("destination");
    std::fs::create_dir_all(source.as_path()).expect("source");
    std::fs::create_dir_all(destination.as_path()).expect("the destination the clone already made");
    std::fs::write(source.join("victim"), b"source").expect("source file");
    std::fs::set_permissions(
        source.join("victim"),
        std::fs::Permissions::from_mode(0o000),
    )
    .expect("no access to the source file");
    // Another command won the race and put its own file where this entry goes.
    let anothers: PathBuf = destination.join("victim");
    std::fs::write(anothers.as_path(), b"another command's data")
        .expect("the other command's file");
    let placed: Result<Option<PathBuf>, String> = place_one_file_for_a_control(
        source.as_path(),
        destination.as_path(),
        Path::new("victim"),
        the_programs_copy(),
    );
    assert_eq!(
        placed.expect("an unreadable source file is left out and named"),
        Some(PathBuf::from("victim")),
    );
    let kept: Option<Vec<u8>> = std::fs::read(anothers.as_path()).ok();
    assert_eq!(
        kept,
        Some(b"another command's data".to_vec()),
        "the clone removed a file it never made",
    );
    std::fs::set_permissions(
        source.join("victim"),
        std::fs::Permissions::from_mode(0o600),
    )
    .expect("give the source its access back");
    remove(root.as_path());
}

/// A tree with nothing unreadable leaves nothing out (the control that the new field is not always filled).
#[test]
fn a_readable_tree_leaves_nothing_out() {
    let root: PathBuf = fixture("tree-clone-readable");
    let source: PathBuf = build_source(&root);
    assert_eq!(
        clone_tree(&source, &root.join("destination"), 1, the_programs_copy())
            .expect("clone")
            .left_out,
        Vec::<PathBuf>::new()
    );
    remove(&root);
}

/// A clone goes parallel from the measured break-even number of leaves and not before.
#[test]
fn the_clone_threshold_is_the_measured_break_even() {
    assert_eq!(
        PARALLEL_MIN_ENTRIES,
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::PARALLEL_BREAK_EVEN_ENTRIES
    );
}

/// Where the system starts no thread the clone is made by the calling thread and equals the serial one.
/// The body runs in a child that is refused every thread.
#[test]
fn a_parallel_clone_where_no_thread_can_start_is_made_in_turn() {
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::no_threads_child_test_support::run_the_body_where_no_thread_can_start(
        module_path!(),
        "a_parallel_clone_where_no_thread_can_start_is_made_in_turn",
        || {
            parallel_and_serial_clones_agree();
        },
    );
}

/// How long the control holds the places slow work may take,
/// several times the moment the clone is given to answer in.
const HELD_SLOW: Duration = Duration::from_millis(500);

/// How long a clone that takes the places slow work may take is given to answer while no slow place is free:
/// a moment,
/// which a clone of a few dozen files finishes in many times over when it is given a place at once.
const A_MOMENT: Duration = Duration::from_millis(100);

/// What:
///  The clone of a build directory takes the places slow work may take,
///  so one place of the process's bound stays free of it for the steps that serve a person.
/// Why:
///   The clone is the heaviest step of a new worktree's prewarm
/// (111 s of one add's 160 s repair phase,
/// `doc/planning/cli-git-worktree-add-package-repair.md`),
/// and the prewarm is slow work nobody waits for.
/// Prewarm waves run four wide and the service's pool has four places,
/// so a wave that took general places held every one of them
/// and the round's own storage steps waited for the whole clone:
/// a person's pending push was claimed only when the wave ended.
/// The slow kinds and the snapshot ahead already ask for a slow place;
/// the clone is the one step of them that did not.
#[test]
fn a_clone_takes_the_places_slow_work_may_take_and_leaves_one_free_for_a_person() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_clone_takes_the_places_slow_work_may_take_and_leaves_one_free_for_a_person",
        || {
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::hold_the_blocking_jobs_to(2);
            assert_eq!(
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::budgeted_blocking_jobs(),
                2,
                "this control is the first to ask for the process's places, so the bound is the two it states"
            );
            let root: PathBuf = fixture("tree-clone-slow-places");
            let source: PathBuf = build_source(&root);
            let destination: PathBuf = root.join("destination");
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("a runtime of this thread");
            runtime.block_on(async move {
        let (holding, held) = tokio::sync::oneshot::channel::<()>();
        let holder = tokio::spawn(async move {
            let _outcome = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_a_slow_job_within_the_budget(move || {
                let _told = holding.send(());
                std::thread::sleep(HELD_SLOW);
            })
            .await;
        });
        held.await.expect("the job that holds the place slow work may take started");
        let mut cloning = tokio::spawn(async move { return clone_tree_awaiting(source.as_path(), destination.as_path(), 1, the_programs_copy(), None).await; });
        // The only place slow work may take is held, so a clone that takes slow places cannot answer yet.
        assert!(
            tokio::time::timeout(A_MOMENT, &mut cloning).await.is_err(),
            "the clone waits for a place slow work may take instead of taking one the steps that serve a person need"
        );
        // The place kept free of slow work is still free while the clone waits.
        assert!(
            matches!(tokio::time::timeout(A_MOMENT, monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_blocking_job_within_the_budget(|| ())).await, Ok(Ok(()))),
            "a place of the process's bound stayed free of the clone"
        );
        let cloned: Cloned = cloning.await.expect("the clone task ends").expect("the clone is made");
        assert!(cloned.made > MANY_FILES, "made {}", cloned.made);
        let _joined = holder.await;
    });
            remove(&root);
        },
    );
}

/// How long one copy of a source file is given to answer,
/// on a fixture whose source name holds a named pipe,
/// which is the one object a plain open waits for a writer on.
/// Why this figure:
/// the answer is one `open` of a name this control made,
/// so a copy that answers at all answers in milliseconds;
/// a copy that waits for a writer never answers,
/// and this ceiling is what turns that wait into a failed assertion rather than a held suite.
const A_COPY_ANSWERS_WITHIN: Duration = Duration::from_secs(20);

/// What:
///  Make a named pipe at `path`,
///  the one foreign object whose plain open waits for a writer that never comes.
/// Why:
///  The clone meets files a walk named a moment ago,
///  and a name a dev server swapped for a pipe between the walk and the copy must be refused at once:
///  a copy that waits for a writer would hold the filling's job for a writer nobody will open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkfifo(name, 0o600)
/// ```
fn named_pipe_at(path: &Path) {
    /// The bytes of a pathname,
    /// for the C interface.
    use std::os::unix::ffi::OsStrExt as _;
    let named: std::ffi::CString = std::ffi::CString::new(path.as_os_str().as_bytes())
        .expect("a fixture path holds no NUL byte");
    // SAFETY: the string is NUL-terminated and outlives the call, and the name is a fresh path in the fixture.
    let made: libc::c_int = unsafe { libc::mkfifo(named.as_ptr(), 0o600) };
    assert_eq!(made, 0, "make a named pipe at {}", path.display());
}

/// What:
///  A source name that holds a named pipe is refused at once,
///  never waited on.
/// Why:
///  The program's own copy opens its source through `waits_logs_names_and_checksums_used_everywhere/opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path/plain_file.rs`,
///  which takes the open without following a link and without waiting (`O_NOFOLLOW | O_NONBLOCK`)
///  and refuses a name that is no regular file,
///  and the tree placing asks the copy its caller handed it,
///  which this control's clone is handed as the program's own.
///  A copy that answered no error within the ceiling above is a copy that waited.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answered = within(A_COPY_ANSWERS_WITHIN, () => copy(pipe, destination)); assert(answered instanceof Error);
/// ```
#[test]
fn a_named_pipe_at_the_source_is_refused_without_waiting() {
    let root: PathBuf = fixture("prewarm-copy-pipe");
    let source: PathBuf = root.join("a-pipe");
    let destination: PathBuf = root.join("a-copy");
    named_pipe_at(source.as_path());
    let (said, heard) = std::sync::mpsc::channel();
    let from: PathBuf = source.clone();
    let to: PathBuf = destination.clone();
    let reader = std::thread::spawn(move || {
        let answer: Result<
            (),
            monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_tree_clone_placing::CopyFileFailure,
        > = crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_file_copying::copy_file_exclusive(
            from.as_path(),
            to.as_path(),
        );
        let _sent = said.send(answer.is_err());
    });
    let answered_eagerly: bool = heard
        .recv_timeout(A_COPY_ANSWERS_WITHIN)
        .expect("the copy answers at once rather than waiting for a writer");
    assert!(
        answered_eagerly,
        "a named pipe at the source is no regular file, so the copy refuses it"
    );
    reader.join().expect("the copying thread ends");
    assert!(!destination.exists(), "nothing was written for the pipe");
    remove(root.as_path());
}

/// The clone function a control records:
/// whether it was called,
/// and whether the filesystem cloned.
static RECORDED_CLONE_CALLED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
static RECORDED_CLONE_SHARED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// A clone function that records it was asked and answers what the filesystem's clone does.
fn recording_clone(
    source: &std::fs::File,
    destination: &std::fs::File,
) -> bool {
    RECORDED_CLONE_CALLED.store(true, std::sync::atomic::Ordering::SeqCst);
    let shared: bool =
        crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_file_copying::try_clone(
            source,
            destination,
        );
    RECORDED_CLONE_SHARED.store(shared, std::sync::atomic::Ordering::SeqCst);
    return shared;
}

/// What:
///  A filling's clone finishes while the test process has one descriptor left free,
///  once another thread gives it back,
///  and the placed file keeps the source's modification time.
/// Why:
///  The process's soft open-file limit is lowered to one descriptor beyond the ones this child holds,
///  and the gaps below it are filled so exactly one descriptor is free,
///  which a helper thread holds for a moment and gives back.
///  A copy that opens its source and its destination together meets `EMFILE` there;
///  the copy closes what it opened,
///  gives its room back,
///  waits and opens both again,
///  so the filling finishes once the descriptor is free.
///  The placed file has the source's time because Cargo rebuilds what looks newer.
///  The limit is lowered in a child process of this test's own.
#[test]
fn a_filling_clones_under_a_low_open_file_limit() {
    let Some(root) = child_directory() else {
        started_this_test_in_a_child(
            module_path!(),
            "a_filling_clones_under_a_low_open_file_limit",
            Some(fixture("filling-low-open").as_path()),
        );
        return;
    };
    // What: one warm clone before the limit is lowered, so the runtime and its blocking thread already stand.
    // Why:  a runtime built after the limit is lowered opens no descriptor room is left for.
    let warm_source: PathBuf = root.join("warm-source");
    std::fs::create_dir_all(warm_source.as_path()).expect("warm folder");
    std::fs::write(warm_source.join("file"), b"warm").expect("warm file");
    let _warm = clone_tree(
        warm_source.as_path(),
        root.join("warm-destination").as_path(),
        1,
        the_programs_copy(),
    )
    .expect("warm clone");
    let source: PathBuf = root.join("source");
    for d in 0..20 {
        let folder: PathBuf = source.join(format!("dir-{d}"));
        std::fs::create_dir_all(folder.as_path()).expect("dir");
        for f in 0..20 {
            std::fs::write(folder.join(format!("file-{f}")), b"x").expect("file");
        }
    }
    let timed_file: PathBuf = source.join("dir-0/file-0");
    let old: std::time::SystemTime =
        std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
    let timed: std::fs::File = std::fs::File::options()
        .write(true)
        .open(timed_file.as_path())
        .expect("open for time");
    timed.set_modified(old).expect("set modified");
    drop(timed);
    // What: one descriptor held open before the limit is lowered, and freed by a helper thread after a moment.
    // Why:  the limit leaves exactly one descriptor free, so the clone's second open meets `EMFILE`
    //       until the helper gives the descriptor back.
    let drain: std::fs::File = std::fs::File::open(timed_file.as_path()).expect("drain file");
    let room: u64 = 1;
    let before =
        set_soft_limit(u64::try_from(open_descriptors()).expect("a count of descriptors") + room);
    let held_for_a_moment = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        drop(drain);
    });
    let made = clone_tree(
        source.as_path(),
        root.join("destination").as_path(),
        1,
        the_programs_copy(),
    );
    held_for_a_moment.join().expect("helper thread");
    restore_limit(before);
    assert!(
        made.is_ok(),
        "a filling's clone finishes once a descriptor is free: {made:?}"
    );
    let placed: std::fs::Metadata =
        std::fs::metadata(root.join("destination/dir-0/file-0")).expect("placed file");
    assert_eq!(
        placed.modified().expect("placed time"),
        old,
        "the placed file keeps the source's modification time when descriptors were short"
    );
    remove(root.as_path());
}

/// What:
///  A copy that met the open-file limit clones its file,
///  keeps the source's bytes and times,
///  and the cloning function was the one asked to write the destination.
/// Why:
///  The copy makes one file open at a time impossible without holding its bytes in memory,
///  so it retries the two opens instead of copying bytes by hand;
///  a retry that fell back to another writer would lose the clone and with it the shared blocks.
///  The limit is lowered in a child process of this test's own and a helper thread frees a descriptor.
#[test]
fn a_copy_under_short_descriptors_still_clones_and_keeps_times() {
    let Some(root) = child_directory() else {
        started_this_test_in_a_child(
            module_path!(),
            "a_copy_under_short_descriptors_still_clones_and_keeps_times",
            Some(fixture("filling-copy-clones").as_path()),
        );
        return;
    };
    let source: PathBuf = root.join("source");
    std::fs::write(source.as_path(), b"dry-run bytes").expect("source file");
    let old: std::time::SystemTime =
        std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
    let timed: std::fs::File = std::fs::File::options()
        .write(true)
        .open(source.as_path())
        .expect("open for time");
    timed.set_modified(old).expect("set modified");
    drop(timed);
    let destination: PathBuf = root.join("destination");
    let drain: std::fs::File = std::fs::File::open(source.as_path()).expect("drain file");
    let room: u64 = 1;
    let before =
        set_soft_limit(u64::try_from(open_descriptors()).expect("a count of descriptors") + room);
    let held_for_a_moment = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        drop(drain);
    });
    let copied = crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_file_copying::copy_file_exclusive_with(
        source.as_path(),
        destination.as_path(),
        recording_clone,
    );
    held_for_a_moment.join().expect("helper thread");
    restore_limit(before);
    copied.expect("the copy finishes once a descriptor is free");
    assert_eq!(
        std::fs::read(destination.as_path()).expect("destination bytes"),
        b"dry-run bytes"
    );
    let placed: std::fs::Metadata =
        std::fs::metadata(destination.as_path()).expect("destination metadata");
    assert_eq!(
        placed.modified().expect("destination time"),
        old,
        "the copied file keeps the source's modification time"
    );
    assert!(
        RECORDED_CLONE_CALLED.load(std::sync::atomic::Ordering::SeqCst),
        "the function that clones was the one asked to write the destination"
    );
    let shared: bool = RECORDED_CLONE_SHARED.load(std::sync::atomic::Ordering::SeqCst);
    if !shared {
        assert_eq!(
            std::fs::read(destination.as_path()).expect("destination bytes"),
            b"dry-run bytes",
            "where the filesystem cannot clone, the byte copy wrote the same bytes"
        );
    }
    remove(root.as_path());
}

/// What:
///  A copy that stays short of descriptors gives its own error once its wait bound ends.
/// Why:
///  The wait is bounded and never holds the room or the source file;
///  when no descriptor comes free the error goes up to the filling's retry and its pending record.
///  The limit is lowered in a child process of this test's own.
#[test]
fn a_copy_still_short_gives_its_error_after_its_bound() {
    let Some(root) = child_directory() else {
        started_this_test_in_a_child(
            module_path!(),
            "a_copy_still_short_gives_its_error_after_its_bound",
            Some(fixture("filling-copy-short").as_path()),
        );
        return;
    };
    let source: PathBuf = root.join("source");
    std::fs::write(source.as_path(), b"bytes").expect("source file");
    let destination: PathBuf = root.join("destination");
    let room: u64 = 1;
    let before =
        set_soft_limit(u64::try_from(open_descriptors()).expect("a count of descriptors") + room);
    let filled_gaps: Vec<std::fs::File> =
        leave_free(usize::try_from(room).expect("a count of descriptors"));
    let began: std::time::Instant = std::time::Instant::now();
    let copied = crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_file_copying::copy_file_exclusive_with_waits(
        source.as_path(),
        destination.as_path(),
        recording_clone,
        Duration::from_millis(60),
        Duration::from_millis(10),
        Duration::from_millis(20),
    );
    let took: Duration = began.elapsed();
    drop(filled_gaps);
    restore_limit(before);
    let failed = copied.expect_err("a copy that stays short of descriptors fails");
    assert!(
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_tree_clone_open_files::is_out_of_open_files(&failed.error),
        "the error is the open-file limit: {}",
        failed.error
    );
    assert!(
        took >= Duration::from_millis(50),
        "the copy waited its bound before it gave the error (took {took:?})"
    );
    assert!(!failed.made_the_destination);
    remove(root.as_path());
}

/// What:
///  Ten clones beside each other keep the process's open files at the bound the soft limit gives the clones,
///  and all ten finish.
/// Why:
///  The soft limit is lowered to 32 descriptors,
///  a twentieth of the service's,
///  and the budget bounds what every clone of the process holds together to half of it.
///  A clone that opens without the bound takes its descriptors from the same room,
///  and the peak of open files passes the bound or a clone fails with `EMFILE`.
///  The limit is lowered in a child process of this test's own.
#[test]
fn several_fillings_hold_open_files_under_the_bound() {
    let Some(root) = child_directory() else {
        started_this_test_in_a_child(
            module_path!(),
            "several_fillings_hold_open_files_under_the_bound",
            Some(fixture("filling-open-bound").as_path()),
        );
        return;
    };
    let warm_source: PathBuf = root.join("warm-source");
    std::fs::create_dir_all(warm_source.as_path()).expect("warm folder");
    std::fs::write(warm_source.join("file"), b"warm").expect("warm file");
    let _warm = clone_tree(
        warm_source.as_path(),
        root.join("warm-destination").as_path(),
        1,
        the_programs_copy(),
    )
    .expect("warm clone");
    let source: PathBuf = root.join("source");
    for d in 0..10 {
        let folder: PathBuf = source.join(format!("dir-{d}"));
        std::fs::create_dir_all(folder.as_path()).expect("dir");
        for f in 0..20 {
            std::fs::write(folder.join(format!("file-{f}")), b"x").expect("file");
        }
    }
    let soft: u64 = 16;
    let before = set_soft_limit(soft);
    let bound: usize = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_tree_clone_open_files::bound_from_soft_open_file_limit(soft);
    let baseline: usize = open_descriptors();
    let peak: std::sync::Arc<std::sync::atomic::AtomicUsize> =
        std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let stop: std::sync::Arc<std::sync::atomic::AtomicBool> =
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let sampler_peak = std::sync::Arc::clone(&peak);
    let sampler_stop = std::sync::Arc::clone(&stop);
    let sampler = std::thread::spawn(move || {
        while !sampler_stop.load(std::sync::atomic::Ordering::SeqCst) {
            let open: usize = std::fs::read_dir("/proc/self/fd")
                .map(|it| return it.count())
                .unwrap_or(0);
            let old: usize = sampler_peak.load(std::sync::atomic::Ordering::SeqCst);
            if open > old {
                sampler_peak.store(open, std::sync::atomic::Ordering::SeqCst);
            }
        }
    });
    let mut handles = Vec::new();
    for clone in 0..10 {
        let from: PathBuf = source.clone();
        let to: PathBuf = root.join(format!("destination-{clone}"));
        handles.push(std::thread::spawn(move || {
            let made: usize = clone_tree(from.as_path(), to.as_path(), 1, the_programs_copy())
                .expect("clone")
                .made;
            assert!(made > 200, "made {made}");
        }));
    }
    for handle in handles {
        handle.join().expect("clone thread");
    }
    stop.store(true, std::sync::atomic::Ordering::SeqCst);
    sampler.join().expect("sampler");
    restore_limit(before);
    let seen: usize = peak.load(std::sync::atomic::Ordering::SeqCst);
    assert!(
        seen <= baseline + bound + 1,
        "ten clones beside each other held {seen} open files, above the bound {} plus the baseline {baseline}",
        bound
    );
    remove(root.as_path());
}
