//! The control of one in-process reader under the variables that name another store.

use super::*;

/// History is plain only where no variable names another store.
#[test]
fn history_is_not_plain_under_a_store_variable() {
    crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::whether_the_refs_or_objects_are_kept_elsewhere::tests::under_each_variable_that_names_another_store(
        "the_background_commit_helper::landing_commits::service_built_checks::store_variable_tests::history_is_not_plain_under_a_store_variable",
        || return monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("store-variable-history"),
        |root, moved| {
            let context = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
            let snapshot = ConfigSnapshot::parse(b"", true).expect("an empty listing");
            assert_eq!(
                history_is_plain(root.as_path(), &context, Some(&snapshot)),
                !moved
            );
        },
    );
}
