//! Controls for the fill's post-restore check:
//! an untouched restored tree passes,
//! a path another session writes after Git recorded it is refused by name,
//! and the compared set is exactly the entries the restore rewrote.
//! Why:
//!  The check's whole value is that its set is the written paths,
//!  and that its verdict is the file's own stat against what Git recorded,
//!  so a control that only asserted "it refuses" proves nothing about the set,
//!  and one that only asserted "it passes" proves nothing about the read.
//!  A Git run is needed and no ZFS is,
//!  so these controls need a repository on any filesystem.

use super::*;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository_without_automatic_maintenance;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::{
    commit_all,
    tracked,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::{
    Path,
    PathBuf,
};

/// The hash length of the fixtures these controls make.
const HASH_LENGTH: usize = 20;

/// What:
///  The two index files one restore leaves,
///  written where the check reads them:
///  the index the reset left at `private`,
///  and the captured index the clone copied at `<clone>/.git/index`.
/// Why:
///  The check reads exactly those two files,
///  so a control that made up the set by hand proves the reader,
///  and not the state the restore leaves.
///  `git add` writes what Git records for the file it stages,
///  which is what the reset's own `-u` records for a path it rewrites.
fn restored(
    (clone_root, private): (&Path, &Path),
    (after_the_write, captured): (&[u8], &[u8]),
) -> (PathBuf, PathBuf) {
    std::fs::create_dir_all(private).expect("the registration");
    std::fs::write(private.join(PENDING_INDEX_NAME), after_the_write).expect("the private index");
    std::fs::write(clone_root.join(".git").join(INDEX_NAME), captured)
        .expect("the clone's copied index");
    return (private.to_path_buf(), clone_root.to_path_buf());
}

/// An untouched restored tree passes,
/// a path another session writes after Git recorded it is refused,
/// with its name and the field that moved,
/// and a path the restore did not write is not compared.
#[test]
fn the_post_restore_check_refuses_a_path_written_after_the_restore() {
    let root: PathBuf = fixture("fill-post-restore-check");
    let repo: PathBuf = repository_without_automatic_maintenance(root.as_path(), "source");
    tracked(repo.as_path(), "a.txt", b"one\n");
    tracked(repo.as_path(), "b.txt", b"kept\n");
    commit_all(repo.as_path(), "fixture");
    let captured: Vec<u8> =
        std::fs::read(repo.join(".git").join(INDEX_NAME)).expect("the captured index");
    // The restore's own write: the target commit holds other bytes for `a.txt`, and Git records the file it wrote.
    tracked(repo.as_path(), "a.txt", b"one\ntwo\n");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    let after_the_write: Vec<u8> =
        std::fs::read(repo.join(".git").join(INDEX_NAME)).expect("the index after the write");
    let (registration, clone_root): (PathBuf, PathBuf) = restored(
        (repo.as_path(), root.join("registration").as_path()),
        (after_the_write.as_slice(), captured.as_slice()),
    );
    assert_eq!(
        check_the_written_paths((registration.as_path(), clone_root.as_path()), HASH_LENGTH),
        Ok(1),
        "the tree Git wrote is the tree the entries describe, so the check passes"
    );
    // A path the restore did not write is outside the compared set, which is the design's recorded residual (Y1).
    tracked(repo.as_path(), "b.txt", b"written by another session\n");
    assert_eq!(
        check_the_written_paths((registration.as_path(), clone_root.as_path()), HASH_LENGTH),
        Ok(1),
        "the check compares the paths the restore wrote and no others"
    );
    // The same write into a written path is refused, and the sentence names the path and what moved.
    std::fs::write(repo.join("a.txt"), b"one\nthree\n").expect("another session's write");
    let refusal: String =
        check_the_written_paths((registration.as_path(), clone_root.as_path()), HASH_LENGTH)
            .expect_err("a written path another session changed is refused");
    assert!(refusal.contains("a.txt"), "{refusal}");
    assert!(refusal.contains("size"), "{refusal}");
    assert!(refusal.contains("Ways forward"), "{refusal}");
    remove(root.as_path());
}

/// The compared set is exactly the entries the restore rewrote:
/// nothing for a deleted path,
/// nothing for an untouched path,
/// and the path the reset created.
#[test]
fn the_compared_set_is_the_entries_the_restore_rewrote() {
    let root: PathBuf = fixture("fill-post-restore-set");
    let repo: PathBuf = repository_without_automatic_maintenance(root.as_path(), "source");
    tracked(repo.as_path(), "a.txt", b"one\n");
    tracked(repo.as_path(), "b.txt", b"kept\n");
    tracked(repo.as_path(), "c.txt", b"gone at the target commit\n");
    commit_all(repo.as_path(), "fixture");
    let captured: Vec<u8> =
        std::fs::read(repo.join(".git").join(INDEX_NAME)).expect("the captured index");
    // The reset against a target commit that holds no `c.txt` removes it, and one that holds `d.txt` makes it.
    git(repo.as_path(), &["rm", "--quiet", "--", "c.txt"]);
    tracked(repo.as_path(), "d.txt", b"made by the reset\n");
    git(repo.as_path(), &["add", "--", "d.txt"]);
    let after_the_write: Vec<u8> =
        std::fs::read(repo.join(".git").join(INDEX_NAME)).expect("the index after the write");
    let written: Vec<Recorded> =
        written_entries(captured.as_slice(), after_the_write.as_slice(), HASH_LENGTH)
            .expect("both indexes are ones this reader walks");
    assert_eq!(
        written
            .iter()
            .map(|entry| return entry.path.clone())
            .collect::<Vec<Vec<u8>>>(),
        vec![b"d.txt".to_vec()],
        "a removed path has no file to compare and an untouched path keeps its record"
    );
    let (registration, clone_root): (PathBuf, PathBuf) = restored(
        (repo.as_path(), root.join("registration").as_path()),
        (after_the_write.as_slice(), captured.as_slice()),
    );
    assert_eq!(
        check_the_written_paths((registration.as_path(), clone_root.as_path()), HASH_LENGTH),
        Ok(1),
        "the one path the reset made is the one the check compares"
    );
    // A private index the captured index already equals is a restore that wrote nothing, so nothing is compared.
    let quiet: Vec<u8> = captured.clone();
    let (registration, clone_root): (PathBuf, PathBuf) = restored(
        (repo.as_path(), root.join("quiet-registration").as_path()),
        (quiet.as_slice(), captured.as_slice()),
    );
    assert_eq!(
        check_the_written_paths((registration.as_path(), clone_root.as_path()), HASH_LENGTH),
        Ok(0),
        "no write is nothing to compare"
    );
    remove(root.as_path());
}
