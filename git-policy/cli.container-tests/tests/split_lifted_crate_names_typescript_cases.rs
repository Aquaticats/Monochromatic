//! The TypeScript unit-test cases whose behavior this module boundary owns.

use monochromatic_empty_home as _;

mod split_lifted_crate_names_fixture_support;

use git_policy_cli_container_tests::split_lifted_crate_names_sentences::{
    SentenceReading,
    one_library_sentence_of,
};
use split_lifted_crate_names_fixture_support::run_case;

/// TypeScript case:
/// rounds 10 and 11 do not read done when the list of lifted libraries is missing.
#[test]
fn split_lifted_crate_names_rounds_10_and_11_do_not_read_done_when_list_is_missing() {
    run_case("lifted-libraries-missing");
}

/// TypeScript case:
/// rounds 10 and 11 do not read done when the list of lifted libraries is not JSON.
#[test]
fn split_lifted_crate_names_rounds_10_and_11_do_not_read_done_when_list_is_not_json() {
    run_case("lifted-libraries-invalid-json");
}

/// TypeScript case:
/// round 13 does not read done when the list of lifted libraries names no library.
#[test]
fn split_lifted_crate_names_round_13_list_names_no_library() {
    run_case("lifted-libraries-empty-lifted");
}

/// TypeScript case:
/// the command prints all thirteen lines and exits nonzero when the list is not JSON.
#[test]
fn split_lifted_crate_names_command_names_a_list_that_is_not_json() {
    run_case("lifted-libraries-in-invalid-json");
}

/// TypeScript case:
/// both lines read what the command read before when no package stands.
#[test]
fn split_lifted_crate_names_both_lines_read_before_when_no_package_stands() {
    run_case("standing-no-package");
}

/// TypeScript case:
/// both lines read not done when no package stands and the plan's list is missing.
#[test]
fn split_lifted_crate_names_no_package_with_missing_list_names_the_list() {
    run_case("standing-missing-list");
}

/// TypeScript case:
/// both lines read not done when the plan's list is not JSON or names no library.
#[test]
fn split_lifted_crate_names_unusable_list_not_json_empty_and_array() {
    run_case("standing-invalid-json");
    run_case("standing-empty-list");
    run_case("standing-array-list");
}

/// TypeScript case:
/// both lines read not done when the plan's list is a directory.
#[test]
fn split_lifted_crate_names_unusable_list_directory() {
    run_case("standing-directory-list");
}

/// TypeScript case:
/// reads a package whose manifest declares no package as not there.
#[test]
fn split_lifted_crate_names_manifest_without_a_package_is_not_there() {
    run_case("standing-packages-in-lift-order");
}

/// TypeScript case:
/// one library the plan's data gives no file does not read lifted,
/// and the line names the plan's data.
#[test]
fn split_lifted_crate_names_one_library_sentence_names_the_plan_data_for_no_row() {
    let no_row_sentence: &str = "no row of doc/planning/cli-git-source-layout-groups.json names it, so the plan gives it no file";
    let reading = SentenceReading {
        library: "disposable-test-folders".to_string(),
        manifest: "package/disposable-test-folders/core-rust/Cargo.toml".to_string(),
        package_sources: 1,
        named_places: 0,
        still_standing: Vec::new(),
        lifted: false,
        why: vec![no_row_sentence.to_string()],
    };
    let said: String = one_library_sentence_of(&reading);
    assert_eq!(
        said,
        format!(
            "disposable-test-folders does not read lifted: {no_row_sentence}; files the placing gives it: disposable-test-folders: places 0, standing 0"
        )
    );
}
