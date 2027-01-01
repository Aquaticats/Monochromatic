//! The control of one in-process reader under the variables that name another store.

use super::*;

/// The head file says `main` only where no variable names another store.
#[test]
fn the_merges_branch_is_left_to_git_under_a_store_variable() {
    crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::whether_the_refs_or_objects_are_kept_elsewhere::tests::under_each_variable_that_names_another_store(
        "merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::merge_isolation_version_rises::store_variable_tests::the_merges_branch_is_left_to_git_under_a_store_variable",
        || {
            let root = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("store-variable-merge-branch");
            std::fs::write(root.join("HEAD"), "ref: refs/heads/main\n").expect("HEAD");
            return root;
        },
        |root, moved| {
            // A Git that cannot be started answers nothing, so `false` shows that the reader asked Git.
            let mut context = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
            context.real_git = std::path::PathBuf::from("/nonexistent/git");
            assert_eq!(checkout_is_main(root.as_path(), &context, root.as_path()), !moved);
        },
    );
}
