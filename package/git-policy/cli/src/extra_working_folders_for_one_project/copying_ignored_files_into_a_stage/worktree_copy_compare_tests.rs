//! Entry comparison and source-stability checks on real filesystem trees.

use super::*;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_compare_entry_match::entry_matches;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_manifest::{
    EntryKind,
    collect_entry_manifest,
    retained_mode,
    stamp_of,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_file_copying::RECENT_CHANGE_NANOS;

/// A file length that spans two comparison chunks with a short last chunk.
const LARGE_LENGTH: usize = 64 * 1_024 + 17;

/// One manifest entry for a path and kind,
/// with the mode the path currently has.
fn entry_of(
    root: &Path,
    kind: EntryKind,
    relative_path: &[u8],
) -> WorktreeCopyEntry {
    let metadata: std::fs::Metadata = std::fs::symlink_metadata(
        root.join(crate::safe_file_saving::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes(relative_path)),
    )
    .expect("metadata");
    return WorktreeCopyEntry {
        kind,
        mode: retained_mode(&metadata),
        relative_path: relative_path.to_vec(),
    };
}

/// An absent destination never matches,
/// whatever the expected entry.
#[test]
fn absent_entry_never_matches() {
    let root: PathBuf = fixture("compare-absent");
    let stage: PathBuf = root.join("stage");
    std::fs::create_dir(stage.as_path()).expect("stage");
    std::fs::write(stage.join("file"), b"x").expect("staged");
    let target: PathBuf = root.join("target");
    std::fs::create_dir(target.as_path()).expect("target");
    let staged: WorktreeCopyEntry = entry_of(stage.as_path(), EntryKind::File, b"file");
    assert!(!entry_matches(stage.as_path(), target.as_path(), &staged).expect("compare"));
    remove(root.as_path());
}

/// A directory matches a directory with the same mode and nothing else;
/// a file never matches a directory.
#[test]
fn directory_entries_compare_kind_and_mode() {
    let root: PathBuf = fixture("compare-directory");
    let stage: PathBuf = root.join("stage");
    std::fs::create_dir_all(stage.join("dir")).expect("stage dir");
    let target: PathBuf = root.join("target");
    std::fs::create_dir_all(target.join("dir")).expect("target dir");
    let staged: WorktreeCopyEntry = entry_of(stage.as_path(), EntryKind::Directory, b"dir");
    assert!(entry_matches(stage.as_path(), target.as_path(), &staged).expect("same"));
    std::fs::remove_dir(target.join("dir")).expect("replace");
    std::fs::write(target.join("dir"), b"file").expect("file in place of directory");
    assert!(!entry_matches(stage.as_path(), target.as_path(), &staged).expect("kind"));
    remove(root.as_path());
}

/// A file matches only identical bytes with the same mode;
/// a different size,
/// a different byte,
/// or a different mode does not.
#[cfg(unix)]
#[test]
fn file_entries_compare_bytes_and_mode() {
    use std::os::unix::fs::PermissionsExt;
    let root: PathBuf = fixture("compare-file");
    let stage: PathBuf = root.join("stage");
    let target: PathBuf = root.join("target");
    std::fs::create_dir_all(stage.as_path()).expect("stage");
    std::fs::create_dir_all(target.as_path()).expect("target");
    std::fs::write(stage.join("file"), b"same bytes").expect("staged");
    std::fs::write(target.join("file"), b"same bytes").expect("target");
    let staged: WorktreeCopyEntry = entry_of(stage.as_path(), EntryKind::File, b"file");
    assert!(entry_matches(stage.as_path(), target.as_path(), &staged).expect("equal"));
    std::fs::write(target.join("file"), b"same bytez").expect("one byte differs");
    assert!(!entry_matches(stage.as_path(), target.as_path(), &staged).expect("byte"));
    std::fs::write(target.join("file"), b"longer than staged").expect("size differs");
    assert!(!entry_matches(stage.as_path(), target.as_path(), &staged).expect("size"));
    std::fs::write(target.join("file"), b"same bytes").expect("restore bytes");
    std::fs::set_permissions(target.join("file"), std::fs::Permissions::from_mode(0o600))
        .expect("mode");
    std::fs::set_permissions(stage.join("file"), std::fs::Permissions::from_mode(0o644))
        .expect("staged mode");
    let staged_with_mode: WorktreeCopyEntry = entry_of(stage.as_path(), EntryKind::File, b"file");
    assert!(!entry_matches(stage.as_path(), target.as_path(), &staged_with_mode).expect("mode"));
    remove(root.as_path());
}

/// Files longer than one comparison chunk are compared chunk by chunk,
/// and a difference in the last chunk is found.
#[test]
fn large_files_are_compared_across_chunks() {
    let root: PathBuf = fixture("compare-large");
    let stage: PathBuf = root.join("stage");
    let target: PathBuf = root.join("target");
    std::fs::create_dir_all(stage.as_path()).expect("stage");
    std::fs::create_dir_all(target.as_path()).expect("target");
    let mut bytes: Vec<u8> = vec![7; LARGE_LENGTH];
    std::fs::write(stage.join("big"), bytes.as_slice()).expect("staged");
    std::fs::write(target.join("big"), bytes.as_slice()).expect("target");
    let staged: WorktreeCopyEntry = entry_of(stage.as_path(), EntryKind::File, b"big");
    assert!(entry_matches(stage.as_path(), target.as_path(), &staged).expect("equal"));
    let last: usize = bytes.len() - 1;
    bytes[last] = 8;
    std::fs::write(target.join("big"), bytes.as_slice()).expect("last byte");
    assert!(!entry_matches(stage.as_path(), target.as_path(), &staged).expect("last chunk"));
    remove(root.as_path());
}

/// Symbolic links match on exact target text,
/// not on what they resolve to.
#[cfg(unix)]
#[test]
fn symbolic_links_compare_target_text() {
    let root: PathBuf = fixture("compare-link");
    let stage: PathBuf = root.join("stage");
    let target: PathBuf = root.join("target");
    std::fs::create_dir_all(stage.as_path()).expect("stage");
    std::fs::create_dir_all(target.as_path()).expect("target");
    std::os::unix::fs::symlink("../shared", stage.join("link")).expect("staged link");
    std::os::unix::fs::symlink("../shared", target.join("link")).expect("same link");
    let staged: WorktreeCopyEntry = entry_of(stage.as_path(), EntryKind::Symlink, b"link");
    assert!(entry_matches(stage.as_path(), target.as_path(), &staged).expect("same target"));
    std::fs::remove_file(target.join("link")).expect("remove");
    std::os::unix::fs::symlink("../other", target.join("link")).expect("other link");
    assert!(!entry_matches(stage.as_path(), target.as_path(), &staged).expect("other target"));
    std::fs::remove_file(target.join("link")).expect("remove again");
    std::fs::write(target.join("link"), b"plain").expect("plain file");
    assert!(!entry_matches(stage.as_path(), target.as_path(), &staged).expect("not a link"));
    remove(root.as_path());
}

/// A source that still matches the stage passes the final check.
#[test]
fn unchanged_source_passes_final_check() {
    let root: PathBuf = fixture("compare-final-same");
    let source: PathBuf = root.join("source");
    std::fs::create_dir_all(source.join("cache")).expect("cache");
    std::fs::write(source.join("cache/file"), b"x").expect("file");
    let selected: Vec<Vec<u8>> = vec![b"cache".to_vec()];
    let entries: Vec<WorktreeCopyEntry> =
        collect_entry_manifest(source.as_path(), selected.as_slice(), &[]).expect("manifest");
    let stage: PathBuf = root.join("stage");
    std::fs::create_dir_all(stage.join("cache")).expect("stage cache");
    std::fs::write(stage.join("cache/file"), b"x").expect("stage file");
    assert_final_source_equivalence(
        source.as_path(),
        stage.as_path(),
        selected.as_slice(),
        &[],
        entries.as_slice(),
    )
    .expect("unchanged");
    remove(root.as_path());
}

/// The source's manifest walk is a job of the process's blocking pool:
/// it asks for the one place of the process's bound before it runs,
/// which a walk on a thread of its own never does.
/// The bound is made once for the whole process and is never resized,
/// so a hold that comes after another test's blocking job decides nothing,
/// and this body runs in a child of its own
/// (`foundation/blocking_jobs_within_the_budget.rs`,
/// issue 6477).
#[test]
fn the_source_walk_takes_a_place_of_the_processs_bound() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_source_walk_takes_a_place_of_the_processs_bound",
        || {
            use std::sync::atomic::{
                AtomicBool,
                Ordering,
            };
            use std::sync::mpsc::RecvTimeoutError;
            let (given_back, wanted): (
                std::sync::Arc<AtomicBool>,
                std::sync::mpsc::Receiver<bool>,
            ) = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::hold_the_only_place();
            let root: PathBuf = fixture("compare-the-bound");
            let source: PathBuf = root.join("source");
            std::fs::create_dir_all(source.join("cache")).expect("cache");
            std::fs::write(source.join("cache/file"), b"x").expect("file");
            let selected: Vec<Vec<u8>> = vec![b"cache".to_vec()];
            let entries: Vec<WorktreeCopyEntry> =
                collect_entry_manifest(source.as_path(), selected.as_slice(), &[])
                    .expect("manifest");
            let stage: PathBuf = root.join("stage");
            std::fs::create_dir_all(stage.join("cache")).expect("stage cache");
            std::fs::write(stage.join("cache/file"), b"x").expect("stage file");
            assert_final_source_equivalence(
                source.as_path(),
                stage.as_path(),
                selected.as_slice(),
                &[],
                entries.as_slice(),
            )
            .expect("unchanged");
            // The holder gives its place back when a job of the work asks for one, so this answer is the proof that the
            //  source's walk reached the process's bound instead of starting at once.
            match wanted.recv_timeout(monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::PATIENCE) {
                Ok(true) => {}
                Ok(false) => panic!(
                    "the job that holds the only place saw no ask, so the source's walk took no place of the process's bound"
                ),
                Err(RecvTimeoutError::Timeout) => panic!(
                    "the source's walk asked for no place of the process's bound within the patience, so it did not run as a job of the blocking pool"
                ),
                Err(RecvTimeoutError::Disconnected) => {
                    panic!("the job that holds the only place ended without answering")
                }
            }
            assert!(
                given_back.load(Ordering::SeqCst),
                "the place of the process's bound was never given back to the source's walk"
            );
            remove(root.as_path());
        },
    );
}

/// A source file that changed after the manifest blocks the destination with the changed entry named.
#[test]
fn changed_source_entry_fails_final_check() {
    let root: PathBuf = fixture("compare-final-changed");
    let source: PathBuf = root.join("source");
    std::fs::create_dir_all(source.join("cache")).expect("cache");
    std::fs::write(source.join("cache/file"), b"x").expect("file");
    let selected: Vec<Vec<u8>> = vec![b"cache".to_vec()];
    let entries: Vec<WorktreeCopyEntry> =
        collect_entry_manifest(source.as_path(), selected.as_slice(), &[]).expect("manifest");
    let stage: PathBuf = root.join("stage");
    std::fs::create_dir_all(stage.join("cache")).expect("stage cache");
    std::fs::write(stage.join("cache/file"), b"x").expect("stage file");
    std::fs::write(source.join("cache/file"), b"y").expect("source changed");
    let failure: WorktreeCopyError = assert_final_source_equivalence(
        source.as_path(),
        stage.as_path(),
        selected.as_slice(),
        &[],
        entries.as_slice(),
    )
    .expect_err("changed");
    assert_eq!(
        failure.0,
        "monochromatic-git-policy-cli: ignored source entry changed while copying: \"cache/file\"."
    );
    remove(root.as_path());
}

/// A source that gained an entry after the manifest blocks the destination by count.
#[test]
fn added_source_entry_fails_final_check_by_count() {
    let root: PathBuf = fixture("compare-final-count");
    let source: PathBuf = root.join("source");
    std::fs::create_dir_all(source.join("cache")).expect("cache");
    std::fs::write(source.join("cache/file"), b"x").expect("file");
    let selected: Vec<Vec<u8>> = vec![b"cache".to_vec()];
    let entries: Vec<WorktreeCopyEntry> =
        collect_entry_manifest(source.as_path(), selected.as_slice(), &[]).expect("manifest");
    let stage: PathBuf = root.join("stage");
    std::fs::create_dir_all(stage.join("cache")).expect("stage cache");
    std::fs::write(stage.join("cache/file"), b"x").expect("stage file");
    std::fs::write(source.join("cache/added"), b"new").expect("added");
    let failure: WorktreeCopyError = assert_final_source_equivalence(
        source.as_path(),
        stage.as_path(),
        selected.as_slice(),
        &[],
        entries.as_slice(),
    )
    .expect_err("count");
    assert_eq!(
        failure.0,
        "monochromatic-git-policy-cli: ignored source paths changed while snapshot was staged."
    );
    remove(root.as_path());
}

/// What:
///  Give one fixture file a modification time the copy's own granularity margin before now.
/// Why:
///   The file times this host's filesystems record advance in steps of one millisecond
/// (measured 2026-11-26 for issue 6520:
/// two stamps of one file a write apart differed by exactly 1,000,000 ns),
///  so a write made less than a step after the stamp leaves that stamp exactly as it was,
/// and the final check then rightly passes.
///  Stating the file's own modification time this margin into the past puts the control's write
///  a whole step later than the stamp whatever the host's filesystem rounds a write's time to,
/// and states it instead of waiting for a clock to move.
///  The margin is the one the copy trusts for the same question (`RECENT_CHANGE_NANOS`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settle = (path) => utimesSync(path, { mtime: new Date(Date.now() - RECENT_CHANGE_NANOS / 1_000_000) });
/// ```
#[cfg(unix)]
fn settle_the_modification_time(path: &Path) {
    // What: a duration of the same nanoseconds `RECENT_CHANGE_NANOS` counts, which is a number wide enough for the
    //  clock's figures and so is converted to the unsigned width `Duration` takes; the siblings are `u32` and `i64`.
    // Why: the margin is stated once, next to the copy that trusts it, and used here as a length of time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const margin = RECENT_CHANGE_NANOS / 1_000_000; // milliseconds
    // ```
    let margin: std::time::Duration = std::time::Duration::from_nanos(
        u64::try_from(RECENT_CHANGE_NANOS).expect("a margin of nanoseconds"),
    );
    // What: the instant this control states, which is now less that margin; `checked_sub` answers nothing where the
    //  subtraction leaves the clock's range, and a fixture file's instant is never that close to the epoch.
    // Why: the write the control makes after the stamp then lands at a time a whole margin later than the stamp's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stated = new Date(Date.now() - margin);
    // ```
    let stated: std::time::SystemTime = std::time::SystemTime::now()
        .checked_sub(margin)
        .expect("an instant before now");
    // What: the fixture file, opened for writing, which is how the kernel lets a caller change a time of it; the
    //  sibling is `std::fs::File` opened for reading, which may not.
    // Why: the call below changes the time through this handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = openSync(path, 'w');
    // ```
    let file: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .open(path)
        .expect("open the fixture file to state its time");
    // What: one change of the times, with only the modification time stated, so the access time stays as it is.
    // Why: the controls compare stamps, and this is the fact that makes a later write tellable from the stamp.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // file.utimes(undefined, stated); // throws
    // ```
    file.set_times(std::fs::FileTimes::new().set_modified(stated))
        .expect("state the fixture file's modification time");
}

/// The source and stage of one cached file,
/// the manifest of the source,
/// and the stamp of the source file,
/// whose stated modification time is a margin before the stamp's own
/// (`settle_the_modification_time`).
#[cfg(unix)]
fn stamped_pair(
    name: &str,
    source_bytes: &[u8],
    stage_bytes: &[u8],
) -> (PathBuf, PathBuf, PathBuf, Vec<WorktreeCopyEntry>, FileStamp) {
    let root: PathBuf = fixture(name);
    let source: PathBuf = root.join("source");
    std::fs::create_dir_all(source.join("cache")).expect("cache");
    std::fs::write(source.join("cache/file"), source_bytes).expect("file");
    settle_the_modification_time(source.join("cache/file").as_path());
    let entries: Vec<WorktreeCopyEntry> =
        collect_entry_manifest(source.as_path(), &[b"cache".to_vec()], &[]).expect("manifest");
    let stage: PathBuf = root.join("stage");
    std::fs::create_dir_all(stage.join("cache")).expect("stage cache");
    std::fs::write(stage.join("cache/file"), stage_bytes).expect("stage file");
    let stamp: FileStamp =
        stamp_of(&std::fs::symlink_metadata(source.join("cache/file")).expect("metadata"))
            .expect("stamp");
    return (root, source, stage, entries, stamp);
}

/// The final check for a cached file,
/// given the stamps recorded around its clone.
#[cfg(unix)]
fn final_check(
    source: &Path,
    stage: &Path,
    entries: &[WorktreeCopyEntry],
    stamps: &[Option<FileStamp>],
) -> Result<(), WorktreeCopyError> {
    return assert_final_source_equivalence_pruned(
        source,
        stage,
        &[b"cache".to_vec()],
        &[],
        entries,
        &FinalCheck {
            prune: Prune::Never,
            stamps,
        },
    );
}

/// A file whose source stamp is unchanged is proved by the stamp:
/// its bytes are not read again,
/// so a stage that differs in
/// content (which a clone cannot) passes,
/// while the same pair without a stamp fails by bytes.
#[cfg(unix)]
#[test]
fn an_unchanged_stamp_stands_in_for_reading_the_bytes() {
    let (root, source, stage, entries, stamp) =
        stamped_pair("compare-stamp-trusted", b"same", b"diff");
    let stamps: Vec<Option<FileStamp>> = entries
        .iter()
        .map(|entry| {
            return if entry.kind == EntryKind::File {
                Some(stamp)
            } else {
                None
            };
        })
        .collect();
    final_check(
        source.as_path(),
        stage.as_path(),
        entries.as_slice(),
        stamps.as_slice(),
    )
    .expect("the stamp is unchanged");
    let unstamped: Vec<Option<FileStamp>> = vec![None; entries.len()];
    let failure: WorktreeCopyError = final_check(
        source.as_path(),
        stage.as_path(),
        entries.as_slice(),
        unstamped.as_slice(),
    )
    .expect_err("bytes differ");
    assert_eq!(
        failure.0,
        "monochromatic-git-policy-cli: ignored source entry changed while copying: \"cache/file\"."
    );
    remove(root.as_path());
}

/// A write to the source after the stamp was recorded fails the final check,
/// even when the stage still holds the old bytes.
#[cfg(unix)]
#[test]
fn a_source_written_after_the_stamp_fails_the_final_check() {
    let (root, source, stage, entries, stamp) =
        stamped_pair("compare-stamp-written", b"first", b"first");
    let stamps: Vec<Option<FileStamp>> = entries
        .iter()
        .map(|entry| {
            return if entry.kind == EntryKind::File {
                Some(stamp)
            } else {
                None
            };
        })
        .collect();
    final_check(
        source.as_path(),
        stage.as_path(),
        entries.as_slice(),
        stamps.as_slice(),
    )
    .expect("unchanged before the write");
    // Same size, so only the times can tell; the source's stated modification time is a margin before the stamp, so
    //  this write lands in a later step of the file's own clock than the stamp was recorded in.
    std::fs::write(source.join("cache/file"), b"other").expect("write");
    let failure: WorktreeCopyError = final_check(
        source.as_path(),
        stage.as_path(),
        entries.as_slice(),
        stamps.as_slice(),
    )
    .expect_err("written");
    assert_eq!(
        failure.0,
        "monochromatic-git-policy-cli: ignored source entry changed while copying: \"cache/file\"."
    );
    remove(root.as_path());
}

/// A source file replaced by a rename carries a different inode,
/// so its old stamp no longer matches.
#[cfg(unix)]
#[test]
fn a_replaced_source_file_fails_the_final_check() {
    let (root, source, stage, entries, stamp) =
        stamped_pair("compare-stamp-replaced", b"first", b"first");
    let stamps: Vec<Option<FileStamp>> = entries
        .iter()
        .map(|entry| {
            return if entry.kind == EntryKind::File {
                Some(stamp)
            } else {
                None
            };
        })
        .collect();
    std::fs::write(source.join("cache/replacement"), b"first").expect("replacement");
    std::fs::rename(source.join("cache/replacement"), source.join("cache/file"))
        .expect("rename over");
    assert!(
        final_check(
            source.as_path(),
            stage.as_path(),
            entries.as_slice(),
            stamps.as_slice()
        )
        .is_err()
    );
    remove(root.as_path());
}

/// Where the system starts no thread the two manifest walks run one after the other and the final check still passes.
/// The body runs in
/// a child that is refused every thread.
#[test]
fn the_final_check_where_no_thread_can_start_walks_in_turn() {
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::no_threads_child_test_support::run_the_body_where_no_thread_can_start(
        module_path!(),
        "the_final_check_where_no_thread_can_start_walks_in_turn",
        || {
            unchanged_source_passes_final_check();
        },
    );
}

/// What:
///  Put a named pipe at `path`.
/// Why:
///   A dev server in an ignored directory leaves one while an add compares the same directory,
/// and a
///  comparison must not wait for a writer of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// execFileSync('mkfifo', [path]);
/// ```
#[cfg(unix)]
fn make_pipe(path: &Path) {
    use std::os::unix::ffi::OsStrExt;
    let name: std::ffi::CString =
        std::ffi::CString::new(path.as_os_str().as_bytes()).expect("path");
    // SAFETY: `name` is a NUL-terminated string that outlives the call, and the call makes one new name at it.
    let made: libc::c_int = unsafe { libc::mkfifo(name.as_ptr(), 0o600) };
    assert_eq!(
        made,
        0,
        "making the pipe at {}: {}",
        path.display(),
        std::io::Error::last_os_error()
    );
}

/// What:
///  A source file a named pipe replaced after the walk differs from the staged file,
/// and the comparison answers
///  instead of waiting for a writer that never comes.
/// Why:
///   The comparison opens the source's entry to compare its bytes,
/// and opening a pipe for reading waits
///  until some process writes to it,
/// which nothing promises ("nothing should ever wait forever or indefinitely").
///  A pipe holds no bytes a staged file can hold,
/// so the answer is the difference the settling loop retries and
///  then drops,
/// never a wait and never a failure of the add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const compared = await finishedWithinAt(PATIENCE, () => entryMatches({ expectedRoot: source, actualRoot: stage, entry: staged })); expect(compared).toBe(false);
/// ```
#[cfg(unix)]
#[test]
fn a_pipe_that_replaces_a_source_file_is_a_difference_not_a_wait() {
    let root: PathBuf = fixture("compare-pipe");
    let source: PathBuf = root.join("source");
    let stage: PathBuf = root.join("stage");
    std::fs::create_dir_all(source.as_path()).expect("source");
    std::fs::create_dir_all(stage.as_path()).expect("stage");
    std::fs::write(stage.join("file"), b"x").expect("staged");
    let staged: WorktreeCopyEntry = entry_of(stage.as_path(), EntryKind::File, b"file");
    make_pipe(source.join("file").as_path());
    let compared_source: PathBuf = source.clone();
    let compared_stage: PathBuf = stage.clone();
    let compared_entry: WorktreeCopyEntry = staged.clone();
    let answered: Option<Result<bool, WorktreeCopyError>> =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::finished_within_at(
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::PATIENCE,
            move || {
                return entry_matches(
                    compared_source.as_path(),
                    compared_stage.as_path(),
                    &compared_entry,
                );
            },
        );
    let Some(compared) = answered else {
        panic!(
            "the comparison of the source's entry waited for a writer of the named pipe that replaced it and never came"
        );
    };
    assert!(
        !compared.expect("a pipe is a difference, not a failure"),
        "a pipe holds none of the staged bytes, so the entry differs"
    );
    remove(root.as_path());
}
