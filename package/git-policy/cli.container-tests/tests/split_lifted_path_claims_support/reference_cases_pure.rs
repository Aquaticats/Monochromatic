//! What:
//!  Captured pure path-shape and sentence cases replayed against the Rust port.
//! Why:
//!  Every target path,
//!  missing shelf,
//!  sentence and empty-set branch keeps its own named test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // noExpectedFiles, libraryTargetPathOf and unplacedFilesSentenceOf cases.
//! ```

use crate::support::check_case;

/// Captured case `pure-no-expected-files`.
#[test]
fn split_lifted_path_claims_reference_pure_no_expected_files() {
    check_case("pure-no-expected-files");
}

/// Captured case `pure-library-target-path-ordinary`.
#[test]
fn split_lifted_path_claims_reference_pure_library_target_path_ordinary() {
    check_case("pure-library-target-path-ordinary");
}

/// Captured case `pure-library-target-path-lifted`.
#[test]
fn split_lifted_path_claims_reference_pure_library_target_path_lifted() {
    check_case("pure-library-target-path-lifted");
}

/// Captured case `pure-library-target-path-root-folder`.
#[test]
fn split_lifted_path_claims_reference_pure_library_target_path_root_folder() {
    check_case("pure-library-target-path-root-folder");
}

/// Captured case `pure-library-target-path-missing-shelf`.
#[test]
fn split_lifted_path_claims_reference_pure_library_target_path_missing_shelf() {
    check_case("pure-library-target-path-missing-shelf");
}

/// Captured case `pure-library-target-path-key-planning`.
#[test]
fn split_lifted_path_claims_reference_pure_library_target_path_key_planning() {
    check_case("pure-library-target-path-key-planning");
}

/// Captured case `pure-library-target-path-key-with-level`.
#[test]
fn split_lifted_path_claims_reference_pure_library_target_path_key_with_level() {
    check_case("pure-library-target-path-key-with-level");
}

/// Captured case `pure-library-target-path-key-deep`.
#[test]
fn split_lifted_path_claims_reference_pure_library_target_path_key_deep() {
    check_case("pure-library-target-path-key-deep");
}

/// Captured case `pure-library-target-path-key-mod-rs`.
#[test]
fn split_lifted_path_claims_reference_pure_library_target_path_key_mod_rs() {
    check_case("pure-library-target-path-key-mod-rs");
}

/// Captured case `pure-unplaced-unreadable-no-problem`.
#[test]
fn split_lifted_path_claims_reference_pure_unplaced_unreadable_no_problem() {
    check_case("pure-unplaced-unreadable-no-problem");
}

/// Captured case `pure-unplaced-unreadable-with-problem`.
#[test]
fn split_lifted_path_claims_reference_pure_unplaced_unreadable_with_problem() {
    check_case("pure-unplaced-unreadable-with-problem");
}

/// Captured case `pure-unplaced-missing-shelves-many`.
#[test]
fn split_lifted_path_claims_reference_pure_unplaced_missing_shelves_many() {
    check_case("pure-unplaced-missing-shelves-many");
}

/// Captured case `pure-unplaced-missing-paths-four`.
#[test]
fn split_lifted_path_claims_reference_pure_unplaced_missing_paths_four() {
    check_case("pure-unplaced-missing-paths-four");
}

/// Captured case `pure-unplaced-all-present`.
#[test]
fn split_lifted_path_claims_reference_pure_unplaced_all_present() {
    check_case("pure-unplaced-all-present");
}
