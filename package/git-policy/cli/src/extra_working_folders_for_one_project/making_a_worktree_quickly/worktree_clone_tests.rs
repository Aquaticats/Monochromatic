//! Controls for the clone rung:
//! the plain-path refusal,
//! the clone of files,
//! links,
//! modes and times with the source's index installed,
//! a source that changed after the check,
//! the clearing of a partial destination,
//! and an empty run through the slices on any filesystem.

use super::*;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::PARALLEL_BREAK_EVEN_ENTRIES;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_rewrite_contract::StatFields;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_btrfs_fixture_root_a_run_states::btrfs_fixture;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::StatEntry;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::stored_stats;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_entries::clone_with;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_entry::{
    Seams,
    Work,
    clone_entry,
};
#[cfg(any(test, feature = "measurement-routes"))]
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_index::install_the_index;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_paths::{
    Created,
    Directories,
    entry_names,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_slices::A_HOST_THAT_BOUNDS_NO_WORKER;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::{
    commit_all,
    main_identity,
    tracked,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::common_source;
use std::collections::{
    HashMap,
    HashSet,
};
use std::ffi::OsString;
use std::fs::File;
use std::os::unix::fs::{
    MetadataExt,
    PermissionsExt,
};
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;

/// An ordinary-directory repository with an executable file,
/// a link,
/// a nested file,
/// aged,
/// and a `--no-checkout` worktree.
fn clone_fixture(root: &Path) -> (PathBuf, PathBuf, PathBuf) {
    let repo: PathBuf = std::fs::canonicalize(repository(root, "repo")).expect("canonical");
    tracked(repo.as_path(), ".gitignore", b"ignored/\n");
    tracked(repo.as_path(), "plain.txt", b"plain\n");
    tracked(repo.as_path(), "bin/tool.sh", b"#!/bin/sh\n");
    std::fs::set_permissions(
        repo.join("bin/tool.sh"),
        std::fs::Permissions::from_mode(0o755),
    )
    .expect("executable");
    tracked(repo.as_path(), "empty.txt", b"");
    std::os::unix::fs::symlink("plain.txt", repo.join("link")).expect("link");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::age(repo.join("link").as_path());
    commit_all(repo.as_path(), "files");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--no-checkout",
            "-b",
            "topic",
            "../topic",
        ],
    );
    let destination: PathBuf = std::fs::canonicalize(root.join("topic")).expect("destination");
    let admin: PathBuf = repo.join(".git/worktrees/topic");
    return (repo, destination, admin);
}

/// A path that climbs out,
/// is absolute,
/// is empty or enters `.git` is refused;
/// a plain one gives its names.
#[test]
fn only_plain_paths_become_entries() {
    assert_eq!(
        entry_names(b"a/b.txt"),
        Ok(vec![OsString::from("a"), OsString::from("b.txt")])
    );
    for path in [
        b"../x".as_slice(),
        b"/etc/passwd",
        b"",
        b".git/config",
        b"a/../../b",
        b"a/.git/x",
    ] {
        assert!(
            entry_names(path).is_err(),
            "{}",
            String::from_utf8_lossy(path)
        );
    }
}

/// Files are cloned with the source's bytes,
/// mode and modification time,
/// the link has the same target,
/// and the installed index makes the new worktree clean at once.
#[test]
fn btrfs_files_links_modes_and_times_are_cloned_and_the_index_is_installed() {
    let Some(root) = btrfs_fixture("clone-files") else {
        return;
    };
    let (repo, destination, admin) = clone_fixture(root.as_path());
    let source = common_source(&git_context(), &main_identity(repo.as_path())).expect("a source");
    clone_into(&source, destination.as_path(), admin.as_path()).expect("clones");
    assert_eq!(
        std::fs::read(destination.join("plain.txt")).expect("plain"),
        b"plain\n"
    );
    assert_eq!(
        std::fs::read_link(destination.join("link")).expect("link"),
        PathBuf::from("plain.txt")
    );
    for name in ["plain.txt", "bin/tool.sh", "empty.txt"] {
        let (from, to) = (
            std::fs::metadata(repo.join(name)).expect("source"),
            std::fs::metadata(destination.join(name)).expect("clone"),
        );
        assert_eq!(
            (to.mode() & 0o7777, to.mtime(), to.mtime_nsec(), to.len()),
            (
                from.mode() & 0o7777,
                from.mtime(),
                from.mtime_nsec(),
                from.len()
            ),
            "{name}"
        );
    }
    let status: String = git_text(destination.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(status, "", "the first status of the clone is clean");
    remove(root.as_path());
}

/// A source that changed after the check is refused by the comparison with its own index;
/// the entries the run created stay
///  (nothing is removed by a name),
/// and the reason counts them.
#[test]
fn btrfs_a_changed_source_is_refused_and_the_partial_destination_is_left_for_the_checkout() {
    let Some(root) = btrfs_fixture("clone-changed") else {
        return;
    };
    let (repo, destination, admin) = clone_fixture(root.as_path());
    let source = common_source(&git_context(), &main_identity(repo.as_path())).expect("a source");
    std::fs::write(repo.join("plain.txt"), b"PLAIN\n").expect("edit after the check");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::age(repo.join("plain.txt").as_path());
    let reason: String =
        clone_into(&source, destination.as_path(), admin.as_path()).expect_err("refused");
    assert!(
        reason.contains("the source changed while it was cloned"),
        "{reason}"
    );
    assert!(
        !admin.join("index").exists(),
        "no index for a refused clone"
    );
    assert!(reason.contains("entries it created stay"), "{reason}");
    assert!(
        destination.join(".gitignore").exists() || destination.join("bin").exists(),
        "what was cloned stays"
    );
    remove(root.as_path());
}

/// A tracked file the source lost ends the rung with the file's name.
#[test]
fn btrfs_a_missing_source_file_ends_the_rung() {
    let Some(root) = btrfs_fixture("clone-missing") else {
        return;
    };
    let (repo, destination, admin) = clone_fixture(root.as_path());
    let source = common_source(&git_context(), &main_identity(repo.as_path())).expect("a source");
    std::fs::remove_file(repo.join("plain.txt")).expect("remove");
    let reason: String =
        clone_into(&source, destination.as_path(), admin.as_path()).expect_err("refused");
    assert!(reason.contains("plain.txt"), "{reason}");
    remove(root.as_path());
}

/// How many files the sliced-run controls track:
/// more entries than one thread's break-even,
/// across several directories.
const MANY_FILES: usize = 40;

/// The slices the controls force,
/// so the split happens on a host of any size.
const SLICES_OF_A_CONTROL: usize = 3;

/// How many directories the fixture's files are spread over.
const MANY_DIRECTORIES: usize = 7;

/// The recorded path of the fixture's file at `index`.
fn many_path(index: usize) -> String {
    return format!("many/dir{}/file{index}.txt", index % MANY_DIRECTORIES);
}

/// An ordinary-directory repository with `MANY_FILES` tracked files under `many/`,
/// committed,
/// and a `--no-checkout` worktree beside it.
fn many_file_fixture(root: &Path) -> (PathBuf, PathBuf, PathBuf) {
    let repo: PathBuf = std::fs::canonicalize(repository(root, "repo")).expect("canonical");
    tracked(repo.as_path(), ".gitignore", b"ignored/\n");
    for index in 0..MANY_FILES {
        tracked(
            repo.as_path(),
            many_path(index).as_str(),
            format!("bytes of {index}\n").as_bytes(),
        );
    }
    commit_all(repo.as_path(), "many");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--no-checkout",
            "-b",
            "topic",
            "../topic",
        ],
    );
    let destination: PathBuf = std::fs::canonicalize(root.join("topic")).expect("destination");
    let admin: PathBuf = repo.join(".git/worktrees/topic");
    return (repo, destination, admin);
}

/// An ordinary-directory repository with `MANY_FILES` empty tracked files under `many/`,
/// committed,
/// and a `--no-checkout` worktree beside it.
fn empty_many_file_fixture(root: &Path) -> (PathBuf, PathBuf, PathBuf) {
    let repo: PathBuf = std::fs::canonicalize(repository(root, "repo")).expect("canonical");
    for index in 0..MANY_FILES {
        tracked(repo.as_path(), many_path(index).as_str(), b"");
    }
    commit_all(repo.as_path(), "empty");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--no-checkout",
            "-b",
            "topic",
            "../topic",
        ],
    );
    let destination: PathBuf = std::fs::canonicalize(root.join("topic")).expect("destination");
    let admin: PathBuf = repo.join(".git/worktrees/topic");
    return (repo, destination, admin);
}

/// The frozen entries of the source's index,
/// and handles on the destination and the administrative directory,
/// as the sliced controls hold them.
fn sliced_handles(
    source: &SnapshotSource,
    destination: &Path,
    admin: &Path,
) -> (Arc<[StatEntry]>, File, File) {
    let entries: Arc<[StatEntry]> = Arc::from(
        stored_stats(
            source.clean.index_bytes.as_slice(),
            source.clean.hash_length,
        )
        .expect("entries"),
    );
    return (
        entries,
        open_root(destination).expect("destination"),
        open_root(admin).expect("administrative directory"),
    );
}

/// What:
///  Empty tracked files go through the slices with no `FICLONE` at all:
/// every entry is made in the index's order,
///  and the installed index leaves the destination clean at once.
/// Why:
///   A file with no bytes is cloned by being created and given the source's fields,
/// so this control needs no reflink recency and no reflink at all:
/// it covers `clone_in_slices`,
/// the per-slice stat merge,
/// the single index install and the created order on ZFS and in the gate image,
/// where the btrfs controls print `BTRFS CONTROL NOT RUN`
///  and pass without doing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(createdFilesOfATreeOfEmptyFiles).toEqual(indexOrder);
/// ```
#[test]
fn the_slices_clone_every_empty_entry_without_a_reflink() {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("clone-slices-empty");
    let (repo, destination, admin) = empty_many_file_fixture(root.as_path());
    let source = common_source(&git_context(), &main_identity(repo.as_path())).expect("a source");
    let (entries, held, administrative) =
        sliced_handles(&source, destination.as_path(), admin.as_path());
    let mut created: Vec<Created> = Vec::new();
    let (stats, _beside): (HashMap<Vec<u8>, StatFields>, Option<()>) = clone_in_slices::<(), ()>(
        &source,
        Arc::clone(&entries),
        &held,
        &mut created,
        SLICES_OF_A_CONTROL,
        None,
    )
    .expect("clones");
    install_the_index(
        &administrative,
        source.clean.index_bytes.as_slice(),
        &stats,
        &HashSet::new(),
        source.clean.hash_length,
    )
    .expect("index");
    let listed: Vec<String> = entries
        .iter()
        .map(|entry: &StatEntry| {
            return String::from_utf8_lossy(entry.path.as_slice()).into_owned();
        })
        .collect();
    let made: Vec<String> = created
        .iter()
        .filter(|entry: &&Created| {
            return !entry.directory;
        })
        .map(|entry: &Created| {
            return joined_names(entry.names.as_slice());
        })
        .collect();
    assert_eq!(
        made, listed,
        "the slices' entries stay in the index's order"
    );
    for path in listed.iter() {
        let bytes: Vec<u8> =
            std::fs::read(destination.join(path.as_str())).expect("a cloned entry");
        assert!(
            bytes.is_empty(),
            "{path} is empty, so the clone needed no reflink"
        );
    }
    assert_eq!(
        git_text(destination.as_path(), &["status", "--porcelain=v1"]),
        "",
        "the first status of the clone is clean"
    );
    remove(root.as_path());
}

/// What:
///  The work beside the copies answers on the join the slices are awaited on,
///  and the index installed afterwards leaves the destination clean.
/// Why:
///   This is the concurrent order option B ships,
/// and the class controls' fixtures are below the clone's break-even,
/// so they take the one-thread path;
/// only this control and the whole-repository runs reach the join.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [stats, answer] = cloneInSlices(source, entries, held, created, 3, [41, double]);
/// expect(answer).toEqual({ ran: 42 });
/// ```
#[test]
fn the_slices_answer_beside_a_job_that_runs_with_the_copies() {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("clone-slices-beside");
    let (repo, destination, admin) = empty_many_file_fixture(root.as_path());
    let source = common_source(&git_context(), &main_identity(repo.as_path())).expect("a source");
    let (entries, held, administrative) =
        sliced_handles(&source, destination.as_path(), admin.as_path());
    let mut created: Vec<Created> = Vec::new();
    let (stats, answer): (HashMap<Vec<u8>, StatFields>, Option<usize>) = clone_in_slices(
        &source,
        entries,
        &held,
        &mut created,
        SLICES_OF_A_CONTROL,
        Some((41usize, double_it)),
    )
    .expect("clones");
    assert_eq!(
        answer,
        Some(82),
        "the job beside the copies answered on the same join"
    );
    install_the_index(
        &administrative,
        source.clean.index_bytes.as_slice(),
        &stats,
        &HashSet::new(),
        source.clean.hash_length,
    )
    .expect("index");
    assert_eq!(
        git_text(destination.as_path(), &["status", "--porcelain=v1"]),
        "",
        "the first status of the clone is clean"
    );
    remove(root.as_path());
}

/// The job of the control above:
/// one number in,
/// twice the number out.
fn double_it(state: usize) -> usize {
    return state * 2;
}

/// What:
///  The wait for the slices is a step of the add's own record,
/// entered where the thread that waits for them holds the recording.
/// Why:
///   A slice runs as a job of the blocking pool,
/// which holds no recording of the add,
/// so a step entered inside a slice is lost from the record and the step's name would depend on the engine that ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(record.steps.cloneEntries.calls).toBe(1);
/// ```
#[test]
fn the_wait_for_the_slices_is_a_step_of_the_record() {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("clone-slices-step");
    let (repo, destination, admin) = empty_many_file_fixture(root.as_path());
    let source = common_source(&git_context(), &main_identity(repo.as_path())).expect("a source");
    let (entries, held, _administrative) =
        sliced_handles(&source, destination.as_path(), admin.as_path());
    let mut created: Vec<Created> = Vec::new();
    let common: PathBuf = repo.join(".git");
    crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin(common.clone(), true);
    clone_in_slices::<(), ()>(
        &source,
        entries,
        &held,
        &mut created,
        SLICES_OF_A_CONTROL,
        None,
    )
    .expect("clones");
    crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::finish(0);
    let text: String =
        std::fs::read_to_string(common.join(crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::ADD_TIMING_FILE))
            .expect("the add's record");
    let record: serde_json::Value = serde_json::from_str(text.trim_end()).expect("one JSON object");
    assert_eq!(
        record["steps"]["cloneEntries"]["calls"], 1,
        "the slices' wait is a step of the record: {record}"
    );
    remove(root.as_path());
}

/// What:
///  The record names how the run was split:
/// its entries,
/// its slices and the workers their wait was spread across.
/// Why:
///   Whether the slices ran at all is otherwise visible only as a side effect of the work sums,
/// so a reader of the record cannot tell a sliced run from a serial one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(record.notes.cloneSlices).toBe(`${entries} entries in ${slices} slices, up to ${workers} workers`);
/// ```
#[test]
fn the_record_names_the_slices_the_run_was_split_into() {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("clone-slices-note");
    let (repo, destination, admin) = empty_many_file_fixture(root.as_path());
    let source = common_source(&git_context(), &main_identity(repo.as_path())).expect("a source");
    let (entries, held, _administrative) =
        sliced_handles(&source, destination.as_path(), admin.as_path());
    let mut created: Vec<Created> = Vec::new();
    let common: PathBuf = repo.join(".git");
    crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin(common.clone(), true);
    clone_in_slices::<(), ()>(
        &source,
        entries,
        &held,
        &mut created,
        SLICES_OF_A_CONTROL,
        None,
    )
    .expect("clones");
    crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::finish(0);
    let text: String =
        std::fs::read_to_string(common.join(crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::ADD_TIMING_FILE))
            .expect("the add's record");
    let record: serde_json::Value = serde_json::from_str(text.trim_end()).expect("one JSON object");
    let expected: String = format!(
        "{MANY_FILES} entries in {SLICES_OF_A_CONTROL} slices, up to {SLICES_OF_A_CONTROL} workers"
    );
    assert_eq!(
        record["notes"]["cloneSlices"].as_str(),
        Some(expected.as_str()),
        "the record names the run's slices: {record}"
    );
    remove(root.as_path());
}

/// Every entry of a run the slices own is cloned into its directory,
/// and the installed index makes the whole destination clean at once.
#[test]
fn btrfs_the_slices_clone_every_entry_of_a_large_run() {
    let Some(root) = btrfs_fixture("clone-slices") else {
        return;
    };
    let (repo, destination, admin) = many_file_fixture(root.as_path());
    let source = common_source(&git_context(), &main_identity(repo.as_path())).expect("a source");
    let entries: Arc<[StatEntry]> = Arc::from(
        stored_stats(
            source.clean.index_bytes.as_slice(),
            source.clean.hash_length,
        )
        .expect("entries"),
    );
    // The fixture tracks `MANY_FILES` paths under `many/` and the `.gitignore` beside them, so the tracked count is the
    // number of files every slice must make, not the constant (a control that counted the constant failed on btrfs the
    // first time it ran there, 2026-11-20).
    let tracked: usize = entries.len();
    let held: File = open_root(destination.as_path()).expect("destination");
    let administrative: File = open_root(admin.as_path()).expect("administrative directory");
    let mut created: Vec<Created> = Vec::new();
    let (stats, _beside): (HashMap<Vec<u8>, StatFields>, Option<()>) = clone_in_slices::<(), ()>(
        &source,
        entries,
        &held,
        &mut created,
        SLICES_OF_A_CONTROL,
        None,
    )
    .expect("clones");
    install_the_index(
        &administrative,
        source.clean.index_bytes.as_slice(),
        &stats,
        &HashSet::new(),
        source.clean.hash_length,
    )
    .expect("index");
    assert_eq!(
        created
            .iter()
            .filter(|entry: &&Created| {
                return !entry.directory;
            })
            .count(),
        tracked,
        "every file of every slice was made"
    );
    for index in 0..MANY_FILES {
        let name: String = many_path(index);
        assert_eq!(
            std::fs::read(destination.join(name.as_str())).expect("clone"),
            std::fs::read(repo.join(name.as_str())).expect("source"),
            "{name}"
        );
    }
    assert_eq!(
        git_text(destination.as_path(), &["status", "--porcelain=v1"]),
        "",
        "the first status of the clone is clean"
    );
    remove(root.as_path());
}

/// A source entry that changed after the check ends its slice and stops the others,
/// nothing is removed,
/// and no index is installed.
#[test]
fn btrfs_a_changed_entry_ends_a_sliced_run_and_keeps_what_the_slices_made() {
    let Some(root) = btrfs_fixture("clone-slices-changed") else {
        return;
    };
    let (repo, destination, admin) = many_file_fixture(root.as_path());
    let source = common_source(&git_context(), &main_identity(repo.as_path())).expect("a source");
    let entries: Arc<[StatEntry]> = Arc::from(
        stored_stats(
            source.clean.index_bytes.as_slice(),
            source.clean.hash_length,
        )
        .expect("entries"),
    );
    let held: File = open_root(destination.as_path()).expect("destination");
    let changed: String = many_path(MANY_FILES / 2);
    std::fs::write(repo.join(changed.as_str()), b"CHANGED\n").expect("edit after the check");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::age(repo.join(changed.as_str()).as_path());
    let mut created: Vec<Created> = Vec::new();
    let refused: Result<(HashMap<Vec<u8>, StatFields>, Option<()>), String> =
        clone_in_slices::<(), ()>(
            &source,
            entries,
            &held,
            &mut created,
            SLICES_OF_A_CONTROL,
            None,
        );
    let reason: String = match refused {
        Err(reason) => reason,
        Ok(_cloned) => panic!("the changed entry must end the run"),
    };
    assert!(
        reason.contains("the source changed while it was cloned")
            && reason.contains(changed.as_str()),
        "{reason}"
    );
    assert!(
        !created.is_empty(),
        "what the slices made before the failure is kept, not removed"
    );
    assert!(!admin.join("index").exists(), "no index for a refused run");
    remove(root.as_path());
}

/// Below the break-even the copy stage was measured at,
/// the clones take one thread,
/// whatever host the budget is asked about.
#[test]
fn the_clones_use_one_thread_below_the_break_even() {
    assert_eq!(
        clone_worker_count(
            PARALLEL_BREAK_EVEN_ENTRIES - 1,
            &A_HOST_THAT_BOUNDS_NO_WORKER
        ),
        1
    );
    assert_eq!(clone_worker_count(0, &A_HOST_THAT_BOUNDS_NO_WORKER), 1);
}

/// Clone with the destination and the administrative directory opened as the ladder holds them.
fn clone_into(
    source: &SnapshotSource,
    destination: &Path,
    admin: &Path,
) -> Result<Cloned, String> {
    let held: File = open_root(destination).expect("destination");
    let administrative: File = open_root(admin).expect("administrative directory");
    return clone_tracked_files(source, &held, &administrative);
}

/// Clone one entry through the given handles,
/// with the stat fields of the objects made discarded.
fn entry_through(
    handles: (&File, &File),
    components: &[&str],
    entry: &StatEntry,
    source: &SnapshotSource,
    created: &mut Vec<Created>,
    seams: &mut Seams<'_>,
) -> Result<(), String> {
    let names: Vec<OsString> = components.iter().map(OsString::from).collect();
    let work: Work<'_> = Work {
        entry,
        names: names.as_slice(),
        index_seconds: source.clean.index_seconds,
    };
    let mut stats: HashMap<Vec<u8>, StatFields> = HashMap::new();
    return clone_entry(handles.0, handles.1, &work, (created, &mut stats), seams);
}

/// The frozen entries of the source's index and handles on the source root and the destination,
/// as `clone_all` holds them.
fn handles(
    source: &SnapshotSource,
    repo: &Path,
    destination: &Path,
) -> (Vec<StatEntry>, File, File) {
    let entries: Vec<StatEntry> = stored_stats(
        source.clean.index_bytes.as_slice(),
        source.clean.hash_length,
    )
    .expect("entries");
    return (
        entries,
        open_root(repo).expect("source root"),
        open_root(destination).expect("destination"),
    );
}

/// The entry of one tracked path.
fn entry_of<'a>(
    entries: &'a [StatEntry],
    path: &str,
) -> &'a StatEntry {
    return entries
        .iter()
        .find(|entry: &&StatEntry| {
            return entry.path == path.as_bytes();
        })
        .expect("a tracked path");
}

/// A file replaced between the look and the open by another file of the same size and time is refused by the descriptor's
///  own metadata,
/// and nothing of it reaches the destination.
#[test]
fn btrfs_a_file_swapped_between_the_look_and_the_open_is_not_cloned() {
    let Some(root) = btrfs_fixture("clone-swap-file") else {
        return;
    };
    let (repo, destination, _admin) = clone_fixture(root.as_path());
    let source = common_source(&git_context(), &main_identity(repo.as_path())).expect("a source");
    let (entries, source_root, destination_root) =
        handles(&source, repo.as_path(), destination.as_path());
    let modified = std::fs::metadata(repo.join("plain.txt"))
        .expect("metadata")
        .modified()
        .expect("time");
    let mut swap = || {
        std::fs::write(repo.join("swap.tmp"), b"PLAIN\n")
            .expect("the other file, one byte of difference per letter, same size");
        std::fs::File::options()
            .write(true)
            .open(repo.join("swap.tmp"))
            .expect("open")
            .set_modified(modified)
            .expect("the same time");
        std::fs::rename(repo.join("swap.tmp"), repo.join("plain.txt")).expect("swap");
    };
    let mut created: Vec<Created> = Vec::new();
    let reason: String = entry_through(
        (&source_root, &destination_root),
        &["plain.txt"],
        entry_of(entries.as_slice(), "plain.txt"),
        &source,
        &mut created,
        &mut Seams {
            after_lookup: &mut swap,
            after_clone: &mut || {},
            before_index: &mut || {},
        },
    )
    .expect_err("refused");
    assert!(
        reason.contains("the source changed while it was cloned") && reason.contains("differs"),
        "{reason}"
    );
    assert!(
        !destination.join("plain.txt").exists() && created.is_empty(),
        "the other file's bytes were not cloned"
    );
    remove(root.as_path());
}

/// A file written after its data was cloned is refused,
/// and the entry it made is on the list of what stays.
#[test]
fn btrfs_a_file_written_during_the_clone_is_refused_and_listed() {
    let Some(root) = btrfs_fixture("clone-write-during") else {
        return;
    };
    let (repo, destination, _admin) = clone_fixture(root.as_path());
    let source = common_source(&git_context(), &main_identity(repo.as_path())).expect("a source");
    let (entries, source_root, destination_root) =
        handles(&source, repo.as_path(), destination.as_path());
    let mut append = || {
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .open(repo.join("plain.txt"))
            .expect("open");
        std::io::Write::write_all(&mut file, b"more\n").expect("append");
    };
    let mut created: Vec<Created> = Vec::new();
    let reason: String = entry_through(
        (&source_root, &destination_root),
        &["plain.txt"],
        entry_of(entries.as_slice(), "plain.txt"),
        &source,
        &mut created,
        &mut Seams {
            after_lookup: &mut || {},
            after_clone: &mut append,
            before_index: &mut || {},
        },
    )
    .expect_err("refused");
    assert!(reason.contains("written during the clone"), "{reason}");
    assert_eq!(
        created
            .iter()
            .map(|entry: &Created| {
                return entry.names.clone();
            })
            .collect::<Vec<_>>(),
        vec![vec![OsString::from("plain.txt")]]
    );
    remove(root.as_path());
}

/// A parent directory renamed away and replaced after the handle was taken is read through the handle:
/// the original's bytes are cloned,
/// never the stand-in's.
#[test]
fn btrfs_a_parent_directory_swapped_after_it_was_opened_is_read_through_its_handle() {
    let Some(root) = btrfs_fixture("clone-swap-parent") else {
        return;
    };
    let (repo, destination, _admin) = clone_fixture(root.as_path());
    let source = common_source(&git_context(), &main_identity(repo.as_path())).expect("a source");
    let (entries, _source_root, destination_root) =
        handles(&source, repo.as_path(), destination.as_path());
    let held_parent: File =
        open_root(repo.join("bin").as_path()).expect("the parent, opened first");
    std::fs::rename(repo.join("bin"), repo.join("bin.orig")).expect("renamed away");
    std::fs::create_dir(repo.join("bin")).expect("stand-in");
    std::fs::write(repo.join("bin/tool.sh"), b"#!/bin/sh\n").expect("a stand-in of the same size");
    let mut created: Vec<Created> = Vec::new();
    let mut seams: Seams<'_> = Seams {
        after_lookup: &mut || {},
        after_clone: &mut || {},
        before_index: &mut || {},
    };
    let mut tool: StatEntry = entry_of(entries.as_slice(), "bin/tool.sh").clone();
    tool.path = b"tool.sh".to_vec();
    let outcome = entry_through(
        (&held_parent, &destination_root),
        &["tool.sh"],
        &tool,
        &source,
        &mut created,
        &mut seams,
    );
    assert_eq!(
        outcome,
        Ok(()),
        "the original inode matches its entry although the path now names another"
    );
    assert_ne!(
        std::fs::metadata(destination.join("tool.sh"))
            .expect("clone")
            .ino(),
        std::fs::metadata(repo.join("bin/tool.sh"))
            .expect("stand-in")
            .ino()
    );
    assert_eq!(
        std::fs::read(destination.join("tool.sh")).expect("clone"),
        std::fs::read(repo.join("bin.orig/tool.sh")).expect("original")
    );
    remove(root.as_path());
}

/// A failed run removes nothing:
/// a file and a directory that were in the destination before stay,
/// and so do the clones that were made,
/// which the reason counts.
#[test]
fn btrfs_a_failed_run_removes_nothing_and_counts_what_stays() {
    let Some(root) = btrfs_fixture("clone-created-only") else {
        return;
    };
    let (repo, destination, admin) = clone_fixture(root.as_path());
    let source = common_source(&git_context(), &main_identity(repo.as_path())).expect("a source");
    std::fs::write(destination.join("keep.txt"), b"mine").expect("a file that was there");
    std::fs::create_dir(destination.join("bin")).expect("a directory that was there");
    std::fs::write(destination.join("bin/mine"), b"mine").expect("its content");
    std::fs::write(repo.join("plain.txt"), b"PLAIN\n").expect("edit after the check");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::age(repo.join("plain.txt").as_path());
    let reason: String =
        clone_into(&source, destination.as_path(), admin.as_path()).expect_err("refused");
    assert!(
        reason.contains("the source changed while it was cloned")
            && reason.contains("entries it created stay"),
        "{reason}"
    );
    let mut left: Vec<String> = walk(destination.as_path());
    left.sort();
    for kept in [".git", "bin", "bin/mine", "keep.txt"] {
        assert!(
            left.iter().any(|name: &String| {
                return name == kept;
            }),
            "{kept} stays: {left:?}"
        );
    }
    assert!(
        left.iter().any(|name: &String| {
            return name == "bin/tool.sh" || name == ".gitignore";
        }),
        "the clones that were made stay: {left:?}"
    );
    remove(root.as_path());
}

/// Every path below a directory,
/// relative,
/// directories included.
fn walk(top: &Path) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut pending: Vec<PathBuf> = vec![top.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in std::fs::read_dir(directory.as_path())
            .expect("listing")
            .flatten()
        {
            found.push(
                entry
                    .path()
                    .strip_prefix(top)
                    .expect("below")
                    .to_string_lossy()
                    .into_owned(),
            );
            if entry.file_type().is_ok_and(|kind: std::fs::FileType| {
                return kind.is_dir();
            }) {
                pending.push(entry.path());
            }
        }
    }
    return found;
}

/// The index that was proven clean is the one cloned from:
/// a source that moved to another commit after the check,
/// with its own consistent index,
/// is refused,
/// never cloned as the other commit.
#[test]
fn btrfs_the_frozen_index_is_used_not_a_second_read_of_the_file() {
    let Some(root) = btrfs_fixture("clone-frozen") else {
        return;
    };
    let (repo, destination, admin) = clone_fixture(root.as_path());
    tracked(repo.as_path(), "later.txt", b"later\n");
    commit_all(repo.as_path(), "later");
    let source = common_source(&git_context(), &main_identity(repo.as_path())).expect("a source");
    git(repo.as_path(), &["reset", "--quiet", "--hard", "HEAD~1"]);
    let reason: String =
        clone_into(&source, destination.as_path(), admin.as_path()).expect_err("refused");
    assert!(reason.contains("later.txt"), "{reason}");
    assert!(!admin.join("index").exists());
    remove(root.as_path());
}

/// The report of what a failed run left names how many entries stay,
/// a few of their names,
/// and the command that lists the untracked ones.
#[test]
fn the_report_of_what_stays_names_the_count_the_examples_and_the_command() {
    let created: Vec<Created> = vec![
        Created {
            names: vec![OsString::from("dir")],
            directory: true,
        },
        Created {
            names: vec![OsString::from("dir"), OsString::from("a.txt")],
            directory: false,
        },
        Created {
            names: vec![OsString::from("b.txt")],
            directory: false,
        },
    ];
    let report: String = leftover_report(created.as_slice(), Path::new("/base/topic"));
    assert!(
        report.starts_with("3 entries")
            && report.contains("dir/a.txt, b.txt")
            && report.contains("git -C /base/topic status"),
        "{report}"
    );
}

/// A run that created only directories names no example,
/// because there is no file to name.
///
/// (The release pass over alpha.45 printed "2 entries the clones created stay in /work/topic (for example )" for such a
/// run.)
#[test]
fn the_report_of_what_stays_names_no_example_when_only_directories_stay() {
    let created: Vec<Created> = vec![
        Created {
            names: vec![OsString::from("dir")],
            directory: true,
        },
        Created {
            names: vec![OsString::from("dir"), OsString::from("deeper")],
            directory: true,
        },
    ];
    let report: String = leftover_report(created.as_slice(), Path::new("/base/topic"));
    assert!(
        report.starts_with("2 entries") && report.contains("stay in /base/topic;"),
        "no empty example stands in the sentence: {report}"
    );
    assert!(
        !report.contains("for example"),
        "a run of directories names no example: {report}"
    );
}

/// A file replaced after it was cloned,
/// with the same size and time,
/// is not certified:
/// the index records the inode that was cloned,
/// so Git sees the replacement as changed.
#[test]
fn btrfs_a_destination_file_replaced_before_the_index_is_not_certified() {
    let Some(root) = btrfs_fixture("clone-replaced-before-index") else {
        return;
    };
    let (repo, destination, admin) = clone_fixture(root.as_path());
    let source = common_source(&git_context(), &main_identity(repo.as_path())).expect("a source");
    let modified = std::fs::metadata(repo.join("plain.txt"))
        .expect("metadata")
        .modified()
        .expect("time");
    let mut replace = || {
        std::fs::rename(
            destination.join("plain.txt"),
            destination.join("plain.orig"),
        )
        .expect("moved");
        std::fs::write(destination.join("plain.txt"), b"PLAIN\n")
            .expect("a replacement of the same size");
        std::fs::File::options()
            .write(true)
            .open(destination.join("plain.txt"))
            .expect("open")
            .set_modified(modified)
            .expect("the same time");
    };
    let mut directories: Directories = HashMap::new();
    let held: File = open_root(destination.as_path()).expect("destination");
    directories.insert(Vec::new(), held.try_clone().expect("clone handle"));
    let administrative: File = open_root(admin.as_path()).expect("admin");
    let mut created: Vec<Created> = Vec::new();
    let stats: HashMap<Vec<u8>, StatFields> = clone_with(
        &source,
        &mut directories,
        &mut created,
        &mut Seams {
            after_lookup: &mut || {},
            after_clone: &mut || {},
            before_index: &mut replace,
        },
    )
    .expect("clones");
    install_the_index(
        &administrative,
        source.clean.index_bytes.as_slice(),
        &stats,
        &HashSet::new(),
        source.clean.hash_length,
    )
    .expect("index");
    let entries = stored_stats(
        std::fs::read(admin.join("index"))
            .expect("index")
            .as_slice(),
        source.clean.hash_length,
    )
    .expect("entries");
    let recorded = entry_of(entries.as_slice(), "plain.txt").stored.ino;
    assert_eq!(
        recorded,
        std::fs::metadata(destination.join("plain.orig"))
            .expect("the clone")
            .ino() as u32,
        "the inode that was cloned"
    );
    assert_ne!(
        recorded,
        std::fs::metadata(destination.join("plain.txt"))
            .expect("the replacement")
            .ino() as u32
    );
    remove(root.as_path());
}

/// A subdirectory the run walks that is another device is refused,
/// so nothing is created across a subvolume.
#[test]
fn btrfs_a_destination_directory_on_another_device_is_refused() {
    let Some(root) = btrfs_fixture("clone-device") else {
        return;
    };
    let (repo, destination, admin) = clone_fixture(root.as_path());
    let source = common_source(&git_context(), &main_identity(repo.as_path())).expect("a source");
    crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_create_at(destination.join("bin").as_path())
        .expect("a subvolume where bin goes");
    let reason: String =
        clone_into(&source, destination.as_path(), admin.as_path()).expect_err("refused");
    assert!(reason.contains("another device"), "{reason}");
    assert!(
        !destination.join("bin/tool.sh").exists(),
        "nothing was created in it"
    );
    remove(root.as_path());
}

/// A link replaced after it was made,
/// by another of the same length,
/// is not certified:
/// the index keeps the stat fields the source's entry had,
/// which match neither link,
/// instead of recording those of whatever the name holds by then.
#[test]
fn btrfs_a_destination_link_replaced_before_the_index_is_not_certified() {
    let Some(root) = btrfs_fixture("clone-link-replaced-before-index") else {
        return;
    };
    let (repo, destination, admin) = clone_fixture(root.as_path());
    let source = common_source(&git_context(), &main_identity(repo.as_path())).expect("a source");
    let mut replace = || {
        std::fs::remove_file(destination.join("link")).expect("the clone's link goes");
        std::os::unix::fs::symlink("plainXtxt", destination.join("link"))
            .expect("a link of the same length");
    };
    let mut directories: Directories = HashMap::new();
    let held: File = open_root(destination.as_path()).expect("destination");
    directories.insert(Vec::new(), held.try_clone().expect("clone handle"));
    let administrative: File = open_root(admin.as_path()).expect("admin");
    let mut created: Vec<Created> = Vec::new();
    let stats: HashMap<Vec<u8>, StatFields> = clone_with(
        &source,
        &mut directories,
        &mut created,
        &mut Seams {
            after_lookup: &mut || {},
            after_clone: &mut || {},
            before_index: &mut replace,
        },
    )
    .expect("clones");
    install_the_index(
        &administrative,
        source.clean.index_bytes.as_slice(),
        &stats,
        &HashSet::new(),
        source.clean.hash_length,
    )
    .expect("index");
    let entries = stored_stats(
        std::fs::read(admin.join("index"))
            .expect("index")
            .as_slice(),
        source.clean.hash_length,
    )
    .expect("entries");
    let seed = stored_stats(
        source.clean.index_bytes.as_slice(),
        source.clean.hash_length,
    )
    .expect("seed");
    let recorded = entry_of(entries.as_slice(), "link").stored;
    assert_eq!(
        recorded.ino,
        entry_of(seed.as_slice(), "link").stored.ino,
        "the stored fields are the source's, not the live name's"
    );
    assert_ne!(
        recorded.ino,
        std::fs::symlink_metadata(destination.join("link"))
            .expect("replacement")
            .ino() as u32
    );
    remove(root.as_path());
}

/// What:
///  A non-empty tracked file is offered to the clone on whatever filesystem the run is on:
///  where the filesystem clones,
///  the destination holds the source's bytes,
///  and where it refuses `FICLONE`,
///  the rung ends with the clone's own refusal.
/// Why:
///   Every control that clones real bytes is btrfs- or ZFS-gated,
/// so replacing the clone call with nothing left the whole suite green
/// (`~/temp/agent/integration-pass-zfs-step-3-with-the-dirty-source-waiver-2026-11-20/keep/review.md`,
/// finding L2);
/// an empty file is made without a clone,
/// so only a file with bytes can tell whether the clone was attempted,
/// and the gate's tmpfs answers with a refused `FICLONE` rather than a clone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = cloneEntry(aFileOfBytes);
/// if (outcome.ok) expect(destination).toBe(sourceBytes); else expect(outcome.reason).toContain('the clone was refused');
/// ```
#[test]
fn a_file_with_bytes_is_offered_to_the_clone_wherever_the_run_is() {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("clone-non-empty-file");
    let (repo, destination, _admin) = clone_fixture(root.as_path());
    let source = common_source(&git_context(), &main_identity(repo.as_path())).expect("a source");
    let (entries, source_root, destination_root) =
        handles(&source, repo.as_path(), destination.as_path());
    let bytes: Vec<u8> = std::fs::read(repo.join("plain.txt")).expect("the tracked file");
    assert!(
        !bytes.is_empty(),
        "the control needs a file with bytes, which is the case no other control clones"
    );
    let mut created: Vec<Created> = Vec::new();
    let mut seams: Seams<'_> = Seams {
        after_lookup: &mut || {},
        after_clone: &mut || {},
        before_index: &mut || {},
    };
    let outcome: Result<(), String> = entry_through(
        (&source_root, &destination_root),
        &["plain.txt"],
        entry_of(entries.as_slice(), "plain.txt"),
        &source,
        &mut created,
        &mut seams,
    );
    match outcome {
        Ok(()) => assert_eq!(
            std::fs::read(destination.join("plain.txt")).expect("the clone"),
            bytes,
            "a filesystem that clones gives the destination the source's bytes"
        ),
        Err(reason) => assert!(
            reason.contains("the clone was refused"),
            "the file was offered to the clone and the filesystem refused it: {reason}"
        ),
    }
    remove(root.as_path());
}
