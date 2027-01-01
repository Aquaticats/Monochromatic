//! Controls for what the refresh before the lock may put into the locked index:
//! a record only where the entry is still the one the refresh began from,
//! and none for a file written in the very second the refresh began.

use super::{
    StatRefreshedBeforeTheLock,
    refresh_before_the_lock,
};
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::{
    FullIndex,
    parse_full_index,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    age,
    remove,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_inode::renew_inode;
use std::path::{
    Path,
    PathBuf,
};

/// A repository with one committed file whose modification time is `modified`,
///  and whose inode has changed since Git recorded it.
fn with_a_stale_entry(
    root: &Path,
    modified: std::time::SystemTime,
) -> PathBuf {
    let repo: PathBuf = repository(root, "repo");
    let file: PathBuf = repo.join("a.txt");
    std::fs::write(file.as_path(), "a\n").expect("a");
    std::fs::File::options()
        .write(true)
        .open(file.as_path())
        .expect("a")
        .set_times(std::fs::FileTimes::new().set_modified(modified))
        .expect("the time of a");
    git(repo.as_path(), &["add", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=files"]);
    // What: a second name keeps the inode the index recorded reachable while the file gets a new one.
    // Why: a freed inode number can be handed out again, and a new file with the old entry's inode number would let
    //       Git's same-second stat check take it for the recorded object.
    let held: PathBuf = repo.join(".git/a.txt.before-the-stale-inode");
    std::fs::hard_link(file.as_path(), held.as_path()).expect("the old inode stays reachable");
    renew_inode(file.as_path());
    return repo;
}

/// The index of `repo` as it is now.
fn index_of(repo: &Path) -> FullIndex {
    let bytes: Vec<u8> = std::fs::read(repo.join(".git/index")).expect("the index");
    return parse_full_index(bytes.as_slice(), 20).expect("parsed");
}

/// The refresh of the index of `repo`.
fn refreshed(repo: &Path) -> StatRefreshedBeforeTheLock {
    return refresh_before_the_lock(
        &git_context(),
        repo,
        repo.join(".git/index").as_path(),
        &[],
        1,
    );
}

#[test]
fn a_record_is_put_only_where_the_entry_is_still_the_one_the_refresh_began_from() {
    let root: PathBuf = fixture("refresh-before-the-lock-changed-in-between");
    let past: std::time::SystemTime =
        std::time::SystemTime::now() - std::time::Duration::from_secs(120);
    let repo: PathBuf = with_a_stale_entry(root.as_path(), past);
    let learned: StatRefreshedBeforeTheLock = refreshed(repo.as_path());
    assert!(!learned.is_empty(), "the stale entry is learned");

    let mut untouched: FullIndex = index_of(repo.as_path());
    let before: FullIndex = untouched.clone();
    learned.apply(&mut untouched, &[]);
    assert_ne!(
        untouched.entries[0].stat, before.entries[0].stat,
        "an entry nobody wrote takes the record"
    );
    let mut written_by_the_landing: FullIndex = before.clone();
    learned.apply(&mut written_by_the_landing, &[b"a.txt".to_vec()]);
    assert_eq!(
        written_by_the_landing.entries[0].stat, before.entries[0].stat,
        "a path the landing wrote keeps what it wrote"
    );

    // Another program refreshes the same entry between the refresh and the lock: same content, a newer record.
    // The hard link keeps the refreshed entry's inode reachable so the new file cannot take its number back.
    let held: PathBuf = repo.join(".git/a.txt.before-their-refresh");
    std::fs::hard_link(repo.join("a.txt").as_path(), held.as_path())
        .expect("the learned inode stays reachable");
    renew_inode(repo.join("a.txt").as_path());
    git(repo.as_path(), &["update-index", "--refresh"]);
    let mut refreshed_by_them: FullIndex = index_of(repo.as_path());
    let as_they_refreshed_it: FullIndex = refreshed_by_them.clone();
    learned.apply(&mut refreshed_by_them, &[]);
    assert_eq!(
        refreshed_by_them.entries[0].stat, as_they_refreshed_it.entries[0].stat,
        "the record another program wrote for the same content is the newer one and stays"
    );

    // Another program stages other content for the path between the refresh and the lock.
    std::fs::write(repo.join("a.txt"), "another\n").expect("another");
    age(repo.join("a.txt").as_path());
    git(repo.as_path(), &["add", "a.txt"]);
    let mut theirs: FullIndex = index_of(repo.as_path());
    let as_they_wrote_it: FullIndex = theirs.clone();
    learned.apply(&mut theirs, &[]);
    assert_eq!(
        theirs.entries[0].stat, as_they_wrote_it.entries[0].stat,
        "the entry another program wrote keeps its own record"
    );
    remove(root.as_path());
}

#[test]
fn a_file_written_in_the_second_the_refresh_began_is_not_recorded() {
    let root: PathBuf = fixture("refresh-before-the-lock-same-second");
    // A time that is not in the past of the refresh, so the control does not depend on where a second ends.
    let ahead: std::time::SystemTime =
        std::time::SystemTime::now() + std::time::Duration::from_secs(120);
    let repo: PathBuf = with_a_stale_entry(root.as_path(), ahead);
    assert!(
        refreshed(repo.as_path()).is_empty(),
        "a later write within that second could leave the same stat data, so nothing is recorded"
    );
    remove(root.as_path());
}
