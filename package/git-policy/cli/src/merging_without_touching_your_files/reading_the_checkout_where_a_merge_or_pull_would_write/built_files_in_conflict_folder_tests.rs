//! Controls of the separate-folder helpers.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::built_files_in_conflict_snapshot::{
    ChangeKind,
    ChangedPath,
    changes_between,
    snapshot_of,
    time_until_writes_are_newer,
};
use std::time::{
    Duration,
    SystemTime,
};
#[test]
fn snapshot_reports_added_changed_and_deleted_files() {
    let root = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("built-files-folder-snapshot");
    std::fs::write(root.join("kept.txt"), b"one\n").expect("kept");
    std::fs::write(root.join("gone.txt"), b"gone\n").expect("gone");
    let before = snapshot_of(root.as_path()).expect("before");
    let wait = time_until_writes_are_newer(&before);
    std::thread::sleep(wait);
    std::fs::write(root.join("kept.txt"), b"two\n").expect("changed");
    std::fs::remove_file(root.join("gone.txt")).expect("removed");
    std::fs::write(root.join("new.txt"), b"new\n").expect("new");
    let after = snapshot_of(root.as_path()).expect("after");
    let changes = changes_between(&before, &after);
    assert_eq!(
        changes,
        vec![
            ChangedPath {
                path: String::from("gone.txt"),
                kind: ChangeKind::Deleted
            },
            ChangedPath {
                path: String::from("kept.txt"),
                kind: ChangeKind::Modified
            },
            ChangedPath {
                path: String::from("new.txt"),
                kind: ChangeKind::Added
            },
        ]
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

#[test]
fn a_stamp_in_the_future_makes_a_task_wait_for_the_clock_to_pass_it() {
    let root = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("built-files-folder-future-stamp");
    let path = root.join("future.txt");
    std::fs::write(path.as_path(), b"one\n").expect("future");
    let file = std::fs::File::options()
        .write(true)
        .open(path.as_path())
        .expect("open");
    file.set_modified(SystemTime::now() + Duration::from_secs(5))
        .expect("future modification time");
    drop(file);
    let before = snapshot_of(root.as_path()).expect("before");
    let wait: Duration = time_until_writes_are_newer(&before);
    assert!(
        wait > Duration::from_secs(4),
        "the task waits for a future stamp, got {wait:?}"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}
