//! Controls for the question whether an index still records the stat data its worktree has:
//! an index Git has just written needs no refresh,
//! a file whose inode changed does,
//! a path the commit stages from the worktree does not,
//! and the paths the walk names are exactly the stale ones,
//! so a refresh can look at those and no others.

use super::stale_stat_data;
/// The whole index in memory and the reader that makes it,
///  for the control that changes one field of each entry.
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::{
    FullIndex,
    parse_full_index,
};
/// The writer of a whole index and the checksum it ends with.
use crate::reading_what_git_saved_on_disk::writing_the_whole_index_file_as_git_writes_it::index_full_write::{
    Trailer,
    write_full_index,
};
/// The SHA-1 the writer signs an index with.
use crate::the_background_commit_helper::landing_commits::index_reset_file_names_and_checksums::sha1_bytes;
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_index_stat_staleness_staging::WorktreeStaging;
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_index_stat_staleness_walk::StaleStatData;
/// The walk,
/// the slices it takes and the measurements its break-even rests on,
///  which this file drives directly.
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_index_stat_staleness_walk::{
    EntrySlice,
    STAT_WALK_BREAK_EVEN_ENTRIES,
    stale_paths_in_slice,
    walk_in_slices,
    workers_for,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    age,
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_inode::renew_inode;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// A repository with `a.txt` and `b.txt` committed,
/// so both index entries record the stat data their files have.
fn committed_repository(root: &Path) -> PathBuf {
    let repo: PathBuf = repository(root, "repo");
    std::fs::write(repo.join("a.txt"), "a\n").expect("a");
    std::fs::write(repo.join("b.txt"), "b\n").expect("b");
    git(repo.as_path(), &["add", "a.txt", "b.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=files"]);
    return repo;
}

/// The real index of `repo`.
fn real_index(repo: &Path) -> PathBuf {
    return repo.join(".git").join("index");
}

/// The answer for a commit of `paths`,
/// as the command line types them.
fn verdict_of(
    repo: &Path,
    paths: &[&str],
) -> StaleStatData {
    let typed: Vec<OsString> = paths
        .iter()
        .map(|path| {
            return OsString::from(*path);
        })
        .collect();
    return stale_stat_data(
        &git_context(),
        repo,
        real_index(repo).as_path(),
        WorktreeStaging::Named(typed.as_slice()),
    );
}

/// The answer for a commit whose content comes from the index alone.
fn verdict(repo: &Path) -> StaleStatData {
    return stale_stat_data(
        &git_context(),
        repo,
        real_index(repo).as_path(),
        WorktreeStaging::None,
    );
}

/// Whether an answer says a refresh is needed at all:
/// the paths a refresh has to look at,
/// or a question for Git.
fn needs_refresh(answer: &StaleStatData) -> bool {
    return !matches!(answer, StaleStatData::Current);
}

/// The answer for a commit of `paths`,
/// as the command line types them,
/// asked as whether the refresh is needed.
fn needs_refresh_of(
    repo: &Path,
    paths: &[&str],
) -> bool {
    return needs_refresh(&verdict_of(repo, paths));
}

/// The answer for a commit whose content comes from the index alone,
/// asked as whether the refresh is needed.
fn needs_refresh_here(repo: &Path) -> bool {
    return needs_refresh(&verdict(repo));
}

/// An index Git has just written describes the worktree,
/// so the commit pays no refresh:
/// the positive control for this is the inode case below,
/// which this answer must not swallow.
#[test]
fn an_index_that_records_the_worktrees_stat_data_needs_no_refresh() {
    let root: PathBuf = fixture("index-staleness-fresh");
    let repo: PathBuf = committed_repository(root.as_path());
    assert!(
        !needs_refresh_here(repo.as_path()),
        "a commit the worktree has not moved starts no Git for the stat data"
    );
    remove(root.as_path());
}

/// A file the move to another disk gave a new inode,
/// with its bytes and its modification time kept,
/// is the staleness the refresh exists for:
/// the index records an inode the file no longer has.
#[test]
fn a_file_whose_inode_changed_needs_the_refresh() {
    let root: PathBuf = fixture("index-staleness-inode");
    let repo: PathBuf = committed_repository(root.as_path());
    renew_inode(repo.join("a.txt").as_path());
    assert!(
        needs_refresh_here(repo.as_path()),
        "a moved file leaves stat data the worktree no longer has"
    );
    remove(root.as_path());
}

/// A change the commit stages from the worktree is written into the private index afresh,
/// so its stale record cannot cost the scratch commit a read,
/// and a change it does not stage can:
/// one index,
/// two selections,
/// two answers.
#[test]
fn only_a_change_the_commit_does_not_stage_needs_the_refresh() {
    let root: PathBuf = fixture("index-staleness-named");
    let repo: PathBuf = committed_repository(root.as_path());
    std::fs::write(repo.join("a.txt"), "changed\n").expect("change a");
    assert!(
        !needs_refresh_of(repo.as_path(), &["a.txt"]),
        "the commit stages a.txt from the worktree, so its record is replaced"
    );
    assert!(
        needs_refresh_of(repo.as_path(), &["b.txt"]),
        "the commit leaves a.txt alone, so its record costs the scratch commit a read"
    );
    assert!(
        needs_refresh_here(repo.as_path()),
        "an index commit takes what the index holds, so the change is not restaged"
    );
    remove(root.as_path());
}

/// An entry a landing left without stat data,
/// which is what `git reset --no-refresh` writes,
/// is stale even though the bytes it names are the worktree's.
/// What:
///  An index whose entries record another device number than the file system reports now,
///  with every other field as Git wrote it,
///  needs no refresh,
///  and a real Git asked to refresh it writes nothing.
/// Why:
///  A file system's device number can change across a reboot.
///  Git does not compare it (it is compiled without `USE_STDEV`),
///  so a refresh leaves it as it is,
///  and a check that compared it would call those entries stale in every commit for good.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('ignores a changed device number, as Git does');
/// ```
#[test]
fn an_entry_recording_another_device_number_needs_no_refresh() {
    let root: PathBuf = fixture("index-staleness-device");
    let repo: PathBuf = committed_repository(root.as_path());
    // Read the index, change each entry's device number, and write it back with a fresh checksum.
    let written: Vec<u8> = std::fs::read(real_index(repo.as_path()).as_path()).expect("the index");
    let mut index: FullIndex = parse_full_index(written.as_slice(), 20).expect("parsed");
    for entry in &mut index.entries {
        entry.stat.dev ^= 1;
    }
    let renumbered: Vec<u8> =
        write_full_index(&index, &sha1_bytes, Trailer::Hashed).expect("an index to write");
    std::fs::write(real_index(repo.as_path()), renumbered.as_slice()).expect("the changed index");

    assert!(
        !needs_refresh_here(repo.as_path()),
        "Git does not compare the device number, so no Git is started for it"
    );
    git(repo.as_path(), &["update-index", "--refresh"]);
    assert_eq!(
        std::fs::read(real_index(repo.as_path())).expect("the index after the refresh"),
        renumbered,
        "Git's own refresh leaves the device number as it is"
    );
    remove(root.as_path());
}

#[test]
fn an_entry_without_stat_data_needs_the_refresh() {
    let root: PathBuf = fixture("index-staleness-unstatted");
    let repo: PathBuf = committed_repository(root.as_path());
    let blob: String = git_text(repo.as_path(), &["rev-parse", "HEAD:a.txt"]);
    let cache_info: String = format!("100644,{blob},a.txt");
    git(
        repo.as_path(),
        &["update-index", "--add", "--cacheinfo", cache_info.as_str()],
    );
    assert!(
        needs_refresh_here(repo.as_path()),
        "an entry with no stat data is one the scratch commit hashes"
    );
    remove(root.as_path());
}

/// A file marked assume-unchanged is one Git's own refresh never re-reads,
/// so the refresh here would change nothing and is not asked for.
#[test]
fn an_assume_unchanged_entry_needs_no_refresh() {
    let root: PathBuf = fixture("index-staleness-assume");
    let repo: PathBuf = committed_repository(root.as_path());
    git(
        repo.as_path(),
        &["update-index", "--assume-unchanged", "--", "a.txt"],
    );
    renew_inode(repo.join("a.txt").as_path());
    assert!(
        !needs_refresh_here(repo.as_path()),
        "Git's refresh skips an assume-unchanged entry, so no Git is started for it"
    );
    remove(root.as_path());
}

/// An index this reader cannot understand is left to Git's own refresh.
#[test]
fn an_index_that_cannot_be_read_needs_the_refresh() {
    let root: PathBuf = fixture("index-staleness-unreadable");
    let repo: PathBuf = committed_repository(root.as_path());
    std::fs::write(real_index(repo.as_path()), b"not an index")
        .expect("a file no reader understands");
    assert_eq!(
        verdict(repo.as_path()),
        StaleStatData::Unknown,
        "a declined read asks Git for the whole index"
    );
    remove(root.as_path());
}

/// A repository nothing was ever staged in has no index,
/// and no stat data to refresh,
/// so the refresh is not asked for either.
#[test]
fn a_missing_index_needs_no_refresh() {
    let root: PathBuf = fixture("index-staleness-missing");
    let repo: PathBuf = committed_repository(root.as_path());
    std::fs::remove_file(real_index(repo.as_path())).expect("remove the index");
    assert!(
        !needs_refresh_here(repo.as_path()),
        "there is no stat data to refresh"
    );
    remove(root.as_path());
}

/// A repository whose `files` files are committed,
/// each of them aged so its entry is not racily clean.
fn many_files_repository(
    root: &Path,
    files: usize,
) -> PathBuf {
    let repo: PathBuf = repository(root, "repo");
    for number in 0..files {
        let path: PathBuf = repo.join(format!("f{number}.txt"));
        std::fs::write(path.as_path(), format!("{number}\n")).expect("write");
        age(path.as_path());
    }
    git(repo.as_path(), &["add", "--all"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=files"]);
    return repo;
}

/// The entries of `repo`'s index,
/// and the walk of all of them.
fn slice_of(repo: &Path) -> EntrySlice<'static> {
    let bytes: Vec<u8> = std::fs::read(real_index(repo)).expect("index");
    let parsed: crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::FullIndex =
        crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::parse_full_index(bytes.as_slice(), 20).expect("parsed");
    // The control holds them for the length of its walk, and leaking them names that once.
    let index: &'static crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::FullIndex = Box::leak(Box::new(parsed));
    return EntrySlice {
        entries: index.entries.as_slice(),
        worktree_root: Box::leak(repo.to_path_buf().into_boxed_path()),
        restaged: &[],
    };
}

/// The slices answer exactly what the one linear walk answers,
/// for every thread count and both answers:
/// this is the control that the parallel walk changed no verdict.
#[test]
fn the_sliced_walk_answers_as_the_one_linear_walk_does() {
    let root: PathBuf = fixture("index-staleness-slices");
    let repo: PathBuf = many_files_repository(root.as_path(), 40);
    assert!(
        stale_paths_in_slice(slice_of(repo.as_path())).is_empty(),
        "a clean index names no path on one thread"
    );
    for workers in 1..=8 {
        assert!(
            walk_in_slices(slice_of(repo.as_path()), workers).is_some_and(|stale| {
                return stale.is_empty();
            }),
            "a clean index names no path on {workers} threads"
        );
    }
    renew_inode(repo.join("f10.txt").as_path());
    assert_eq!(
        stale_paths_in_slice(slice_of(repo.as_path())),
        vec![b"f10.txt".to_vec()],
        "the renewed inode is named on one thread"
    );
    for workers in 1..=8 {
        assert_eq!(
            walk_in_slices(slice_of(repo.as_path()), workers),
            Some(vec![b"f10.txt".to_vec()]),
            "the renewed inode is named on {workers} threads"
        );
    }
    remove(root.as_path());
}

/// The walk names the entries that lost their stat data and no others:
/// the whole of what the refresh has to look at,
/// where a yes-or-no answer left the refresh looking at every entry of the index.
#[test]
fn the_walk_names_every_stale_path_and_no_other() {
    let root: PathBuf = fixture("index-staleness-names");
    let repo: PathBuf = many_files_repository(root.as_path(), 40);
    renew_inode(repo.join("f3.txt").as_path());
    renew_inode(repo.join("f31.txt").as_path());
    assert_eq!(
        verdict(repo.as_path()),
        StaleStatData::Stale {
            paths: vec![b"f3.txt".to_vec(), b"f31.txt".to_vec()],
            entries: 40
        },
        "the two entries whose inodes moved are the ones the refresh is told about, and the index's size comes with them"
    );
    remove(root.as_path());
}

/// Below the break-even of the neighbouring file-tree jobs the walk keeps one thread.
#[test]
fn a_walk_below_the_break_even_uses_one_thread() {
    assert_eq!(
        workers_for(STAT_WALK_BREAK_EVEN_ENTRIES - 1),
        1,
        "a short walk pays no thread"
    );
}
