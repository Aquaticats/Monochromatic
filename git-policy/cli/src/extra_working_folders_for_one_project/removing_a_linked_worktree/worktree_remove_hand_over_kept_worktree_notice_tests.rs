//! Controls of the kept worktrees doctor lists from their records.

use super::doctor_kept_worktree_lines;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::{
    KeptNoticeRecord,
    RememberedKept,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remember_kept;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::identity_standing_there;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;

/// A kept worktree is listed after its notice was shown,
/// and no longer once a person removed it without this program.
#[test]
fn doctor_lists_a_remembered_worktree_only_while_it_stands() {
    let root: PathBuf = fixture("kept-notice-doctor-gone");
    let worktree: PathBuf = root.join("worktree");
    let registration: PathBuf = root.join("registration");
    std::fs::create_dir_all(worktree.as_path()).expect("the worktree's folder");
    std::fs::create_dir_all(registration.as_path()).expect("the registration's folder");
    let record: RememberedKept = RememberedKept {
        identity: identity_standing_there(worktree.as_path(), registration.as_path())
            .expect("both folders can be identified"),
        worktree: worktree.clone(),
        registration,
        branch: String::from("refs/heads/feature"),
        destination: String::from("main"),
        tip: "1".repeat(40),
        landed_commit: None,
        source_root: None,
        notice: Some(KeptNoticeRecord {
            branch: String::from("refs/heads/feature"),
            reason: String::from("its branch has moved"),
            meaning: String::from("its branch has moved"),
            printed: true,
        }),
        tip_kept_reason: None,
    };
    remember_kept(root.as_path(), &record).expect("the kept record");
    let listed: String = doctor_kept_worktree_lines(root.as_path());
    assert!(
        listed.contains(worktree.display().to_string().as_str())
            && listed.contains("its branch has moved"),
        "doctor names the kept worktree and its reason: {listed}"
    );
    std::fs::remove_dir_all(worktree.as_path()).expect("a person removes the worktree");
    assert_eq!(
        doctor_kept_worktree_lines(root.as_path()),
        "",
        "a worktree that is gone was not left in place"
    );
    remove(root.as_path());
}
