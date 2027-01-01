//! The control of one in-process reader under the variables that name another store.

use super::*;

/// A record names a branch only where no variable names another store.
#[test]
fn a_registrations_branch_is_not_claimed_under_a_store_variable() {
    crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::whether_the_refs_or_objects_are_kept_elsewhere::tests::under_each_variable_that_names_another_store(
        "extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::store_variable_tests::a_registrations_branch_is_not_claimed_under_a_store_variable",
        || {
            let root = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("store-variable-registration");
            std::fs::write(root.join("HEAD"), "ref: refs/heads/main\n").expect("HEAD");
            return root;
        },
        |admin, moved| {
            assert_eq!(branch_of_registration(admin.as_path()).is_none(), moved);
        },
    );
}
