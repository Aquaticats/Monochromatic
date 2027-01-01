//! The control of one in-process reader under the variables that name another store.

use super::*;

/// The ref files answer only where no variable names another store.
#[test]
fn the_ref_listing_is_left_to_git_under_a_store_variable() {
    crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::whether_the_refs_or_objects_are_kept_elsewhere::tests::under_each_variable_that_names_another_store(
        "a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_refs::store_variable_tests::the_ref_listing_is_left_to_git_under_a_store_variable",
        || {
            let root = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("store-variable-ref-listing");
            std::fs::create_dir_all(root.join("refs/heads")).expect("refs");
            return root;
        },
        |root, moved| {
            let sources = SnapshotSources {
                git_dir: root.clone(),
                common_dir: root.clone(),
                ref_format: RefFormat::Files,
                hex_length: Some(40),
            };
            assert_eq!(refs_read_from_files(&sources).is_none(), moved);
        },
    );
}
