//! Controls of the separate-folder helpers.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::built_files_in_conflict_snapshot::{
    ChangeKind,
    ChangedPath,
    changes_between,
    snapshot_of,
};
#[test]
fn snapshot_reports_added_changed_and_deleted_files() {
    let root = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("built-files-folder-snapshot");
    std::fs::write(root.join("kept.txt"), b"one\n").expect("kept");
    std::fs::write(root.join("gone.txt"), b"gone\n").expect("gone");
    let before = snapshot_of(root.as_path()).expect("before");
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
