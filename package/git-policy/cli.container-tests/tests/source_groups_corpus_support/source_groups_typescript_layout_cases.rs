//! What:
//!  The captured layout cases that mirror the TypeScript unit test's names.
//! Why:
//!  Each test names one behavior the TypeScript test held,
//!  and replays the matching committed case.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! it({ name: 'names the block whose files globs cover two packages', fn: ... });
//! ```

use super::source_groups_tree_corpus_test::run_tree_case;

#[test]
fn answers_no_fault_for_a_block_before_its_round() {
    run_tree_case("layout", "block-before-its-round");
}

#[test]
fn names_the_block_whose_files_globs_cover_two_packages() {
    run_tree_case("layout", "block-naming-two-packages");
}

#[test]
fn names_the_block_whose_files_name_a_glob_other_than_the_crates_own() {
    run_tree_case("layout", "block-naming-another-glob");
}

#[test]
fn names_the_block_that_turns_one_rule_on_at_a_severity_other_than_an_error() {
    run_tree_case("layout", "rule-on-at-warning");
}

#[test]
fn names_the_block_that_turns_one_rule_on_with_no_severity() {
    run_tree_case("layout", "rule-on-with-no-severity");
}

#[test]
fn names_the_block_whose_allow_list_names_another_packages_list() {
    run_tree_case("layout", "list-of-another-package");
}

#[test]
fn names_the_block_whose_allow_list_stands_nowhere() {
    run_tree_case("layout", "list-does-not-stand");
}

#[test]
fn names_the_package_whose_block_a_copy_of_the_configuration_leaves_out() {
    run_tree_case("layout", "configuration-without-test-folders-block");
}

#[test]
fn names_each_package_lifted_after_the_test_folders_when_its_block_is_left_out() {
    run_tree_case(
        "layout",
        "configuration-without-dependent-version-bump-check-block",
    );
    run_tree_case(
        "layout",
        "configuration-without-fix-packages-after-copying-a-folder-block",
    );
    run_tree_case(
        "layout",
        "configuration-without-parallel-work-within-a-budget-block",
    );
    run_tree_case(
        "layout",
        "configuration-without-starting-and-watching-programs-block",
    );
}

#[test]
fn answers_no_fault_for_a_fixture_holding_every_covered_packages_block_and_lists() {
    run_tree_case("layout", "fixture-of-every-covered-package");
}

#[test]
fn names_a_package_the_list_of_covered_packages_repeats() {
    run_tree_case("layout", "repeated-covered-package");
}

#[test]
fn names_the_configuration_whose_text_is_not_json_with_comments() {
    run_tree_case("layout", "configuration-not-jsonc");
}

#[test]
fn names_the_configuration_that_stands_nowhere() {
    run_tree_case("layout", "tree-with-no-configuration");
}
