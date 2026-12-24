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
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository_without_automatic_maintenance;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_stat_fields::matches_stored_exactly;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::{
    commit_all,
    tracked,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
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

/// What:
///  Replace either index with a link to the same bytes.
/// Why:
///  A reader that follows the link accepts a file that can change outside the clone.
///  The caller must learn which of the two names stopped being a plain file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const path of [seed, pending]) { replaceWithLink(path); expectRefusalNaming(path); putBack(path); }
/// ```
#[cfg(unix)]
#[test]
fn a_link_to_an_identical_index_cannot_stand_in_for_either_file() {
    let root = fixture("fill-post-restore-linked-index");
    let repo = repository_without_automatic_maintenance(root.as_path(), "source");
    tracked(repo.as_path(), "file", b"original\n");
    commit_all(repo.as_path(), "source");
    let seed = repo.join(".git").join(INDEX_NAME);
    let bytes = std::fs::read(&seed).expect("Git wrote an index");
    let (registration, clone_root) = restored(
        (repo.as_path(), root.join("registration").as_path()),
        (&bytes, &bytes),
    );
    let paths = (registration.as_path(), clone_root.as_path());
    assert_eq!(check_the_written_paths(paths, HASH_LENGTH), Ok(0));
    for name in [seed, registration.join(PENDING_INDEX_NAME)] {
        // Keep the original under another name so the link would read an unchanged index.
        let other = root.join("same-content");
        std::fs::rename(&name, &other).expect("set aside the index");
        std::os::unix::fs::symlink(&other, &name).expect("point at the original");
        let refusal = check_the_written_paths(paths, HASH_LENGTH)
            .expect_err("a link is not the file written by the restore");
        assert!(
            refusal.contains(name.to_string_lossy().as_ref()),
            "{refusal}"
        );
        std::fs::remove_file(&name).expect("remove the link");
        std::fs::rename(&other, &name).expect("put the original index back");
    }
    remove(root.as_path());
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
    let (quiet_registration, quiet_clone): (PathBuf, PathBuf) = restored(
        (repo.as_path(), root.join("quiet-registration").as_path()),
        (quiet.as_slice(), captured.as_slice()),
    );
    assert_eq!(
        check_the_written_paths(
            (quiet_registration.as_path(), quiet_clone.as_path()),
            HASH_LENGTH
        ),
        Ok(0),
        "no write is nothing to compare"
    );
    remove(root.as_path());
}

/// What:
///  Run the restore's own reset in the fixture,
///  as the fill runs it:
///  real Git,
///  the private index,
///  and the fixture's work tree.
/// Why:
///  The check's premise is that a written path holds Git's own record of it,
///  and only a real reset can settle that.
///  The wait is the crate's bounded one,
///  so a Git that never answers fails this control.
fn reset_the_fixture((repo, admin): (&Path, &Path)) {
    let mut command: std::process::Command = std::process::Command::new(REAL_GIT);
    command
        .arg("--git-dir")
        .arg(repo.join(".git"))
        .arg("--work-tree")
        .arg(repo)
        .args(["read-tree", "--reset", "-u", "HEAD"])
        .env("GIT_INDEX_FILE", admin.join(PENDING_INDEX_NAME))
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", repo)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG);
    let output: std::process::Output =
        output_of_within_bound(&mut command, FIXTURE_GIT_BOUND).expect("real Git starts");
    assert!(
        output.status.success(),
        "the reset failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
}

/// The reset records the stat data of every path it writes,
/// so the check compares a file against Git's own record.
#[test]
fn the_reset_records_the_stat_data_of_the_paths_it_writes() {
    let root: PathBuf = fixture("fill-post-restore-reset");
    let repo: PathBuf = repository_without_automatic_maintenance(root.as_path(), "source");
    tracked(repo.as_path(), "a.txt", b"one\n");
    commit_all(repo.as_path(), "first");
    let captured: Vec<u8> =
        std::fs::read(repo.join(".git").join(INDEX_NAME)).expect("the captured index");
    let registration: PathBuf = root.join("registration");
    std::fs::create_dir_all(registration.as_path()).expect("the registration");
    std::fs::write(registration.join(PENDING_INDEX_NAME), captured.as_slice())
        .expect("the private index");
    // The commit the caller asked for holds other bytes for `a.txt` and a path the copied index lacks.
    tracked(repo.as_path(), "a.txt", b"one\ntwo\n");
    tracked(repo.as_path(), "b.txt", b"added\n");
    commit_all(repo.as_path(), "second");
    std::fs::write(repo.join(".git").join(INDEX_NAME), captured.as_slice())
        .expect("the clone's copied index");
    reset_the_fixture((repo.as_path(), registration.as_path()));
    let private: Vec<u8> =
        std::fs::read(registration.join(PENDING_INDEX_NAME)).expect("the private index");
    let written: Vec<Recorded> =
        written_entries(captured.as_slice(), private.as_slice(), HASH_LENGTH)
            .expect("the private index the reset wrote is one this reader walks");
    assert_eq!(
        written
            .iter()
            .map(|entry| return entry.path.clone())
            .collect::<Vec<Vec<u8>>>(),
        vec![b"a.txt".to_vec(), b"b.txt".to_vec()],
        "the reset wrote both paths"
    );
    for entry in &written {
        let now = stat_fields(repo.as_path(), entry.path.as_slice())
            .expect("the path the reset wrote stands");
        assert!(
            matches_stored_exactly(&now, &entry.stored),
            "{} holds the reset's own record",
            String::from_utf8_lossy(entry.path.as_slice())
        );
    }
    assert_eq!(
        check_the_written_paths((registration.as_path(), repo.as_path()), HASH_LENGTH),
        Ok(2),
        "the check passes the paths a real reset wrote"
    );
    remove(root.as_path());
}
