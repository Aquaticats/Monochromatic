//! What:
//!  The captured group-record cases that mirror the TypeScript unit test's names.
//! Why:
//!  Each test names one behavior the TypeScript test held,
//!  and replays the matching committed case.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! it({ name: 'refuses a target folder with no row', fn: ... });
//! ```

use super::source_groups_tree_corpus_test::run_tree_case;

#[test]
fn refuses_a_target_folder_with_no_row() {
    run_tree_case("group", "a-target-folder-with-no-row");
}

#[test]
fn refuses_a_row_for_a_folder_no_source_holds() {
    run_tree_case("group", "a-row-for-a-folder-no-source-holds");
}

#[test]
fn refuses_a_group_holding_one_folder_only() {
    run_tree_case("group", "a-group-holding-one-folder-only");
}

#[test]
fn refuses_a_group_whose_child_keeps_its_shelfs_name() {
    run_tree_case("group", "a-group-whose-child-keeps-its-shelfs-name");
}

#[test]
fn refuses_a_name_that_is_no_rust_module_name() {
    run_tree_case("group", "a-name-that-is-no-Rust-module-name");
}

#[test]
fn refuses_a_target_folder_only_a_decided_row_names_with_no_row() {
    run_tree_case(
        "group",
        "a-target-folder-only-a-decided-row-names-with-no-row",
    );
}

#[test]
fn refuses_a_target_folder_with_no_sentence() {
    run_tree_case("group", "a-target-folder-with-no-sentence");
}

#[test]
fn refuses_a_target_folder_whose_sentence_is_empty() {
    run_tree_case("group", "a-target-folder-whose-sentence-is-empty");
}

#[test]
fn refuses_a_target_folder_whose_sentence_is_more_than_one() {
    run_tree_case(
        "group",
        "a-target-folder-whose-sentence-is-more-than-one",
    );
}

#[test]
fn refuses_a_target_folder_whose_sentence_only_repeats_its_name() {
    run_tree_case(
        "group",
        "a-target-folder-whose-sentence-only-repeats-its-name",
    );
}

#[test]
fn refuses_a_target_folder_whose_sentence_is_a_placeholder() {
    run_tree_case(
        "group",
        "a-target-folder-whose-sentence-is-a-placeholder",
    );
}

#[test]
fn names_the_folder_a_group_of_one_leaves_out() {
    run_tree_case("group", "a-target-folder-with-no-row");
}

#[test]
fn reads_an_untouched_fixture_as_whole() {
    run_tree_case("group", "untouched-fixture");
}
