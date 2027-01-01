//! What:
//!  Captured expected-file and owed-path cases replayed against the Rust port.
//! Why:
//!  Each lower-level path case keeps its own named test beside the readings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expectedFilesOf, pathsThePlacingGivesALibrary and pathsNoFileStandsAtOf cases.
//! ```

use crate::support::check_case;

/// Captured case `paths-expected-all-lifted`.
#[test]
fn split_lifted_path_claims_reference_paths_expected_all_lifted() {
    check_case("paths-expected-all-lifted");
}

/// Captured case `paths-expected-path-stands-test-folders`.
#[test]
fn split_lifted_path_claims_reference_paths_expected_path_stands_test_folders() {
    check_case("paths-expected-path-stands-test-folders");
}

/// Captured case `paths-expected-path-stands-second`.
#[test]
fn split_lifted_path_claims_reference_paths_expected_path_stands_second() {
    check_case("paths-expected-path-stands-second");
}

/// Captured case `paths-expected-path-stands-planning-key`.
#[test]
fn split_lifted_path_claims_reference_paths_expected_path_stands_planning_key() {
    check_case("paths-expected-path-stands-planning-key");
}

/// Captured case `paths-expected-path-stands-decided-key`.
#[test]
fn split_lifted_path_claims_reference_paths_expected_path_stands_decided_key() {
    check_case("paths-expected-path-stands-decided-key");
}

/// Captured case `paths-expected-no-row`.
#[test]
fn split_lifted_path_claims_reference_paths_expected_no_row() {
    check_case("paths-expected-no-row");
}

/// Captured case `paths-expected-shelf-missing-row`.
#[test]
fn split_lifted_path_claims_reference_paths_expected_shelf_missing_row() {
    check_case("paths-expected-shelf-missing-row");
}

/// Captured case `paths-expected-sidecar-declared-in-standing-file`.
#[test]
fn split_lifted_path_claims_reference_paths_expected_sidecar_declared_in_standing_file() {
    check_case("paths-expected-sidecar-declared-in-standing-file");
}

/// Captured case `paths-owes-all-lifted`.
#[test]
fn split_lifted_path_claims_reference_paths_owes_all_lifted() {
    check_case("paths-owes-all-lifted");
}

/// Captured case `paths-owes-path-stands-test-folders`.
#[test]
fn split_lifted_path_claims_reference_paths_owes_path_stands_test_folders() {
    check_case("paths-owes-path-stands-test-folders");
}

/// Captured case `paths-owes-path-stands-second`.
#[test]
fn split_lifted_path_claims_reference_paths_owes_path_stands_second() {
    check_case("paths-owes-path-stands-second");
}

/// Captured case `paths-owes-path-stands-planning-key`.
#[test]
fn split_lifted_path_claims_reference_paths_owes_path_stands_planning_key() {
    check_case("paths-owes-path-stands-planning-key");
}

/// Captured case `paths-owes-path-stands-decided-key`.
#[test]
fn split_lifted_path_claims_reference_paths_owes_path_stands_decided_key() {
    check_case("paths-owes-path-stands-decided-key");
}

/// Captured case `paths-owes-no-row`.
#[test]
fn split_lifted_path_claims_reference_paths_owes_no_row() {
    check_case("paths-owes-no-row");
}

/// Captured case `paths-owes-shelf-unreadable`.
#[test]
fn split_lifted_path_claims_reference_paths_owes_shelf_unreadable() {
    check_case("paths-owes-shelf-unreadable");
}

/// Captured case `paths-owes-shelf-missing-row`.
#[test]
fn split_lifted_path_claims_reference_paths_owes_shelf_missing_row() {
    check_case("paths-owes-shelf-missing-row");
}

/// Captured case `paths-owes-missing-file`.
#[test]
fn split_lifted_path_claims_reference_paths_owes_missing_file() {
    check_case("paths-owes-missing-file");
}

/// Captured case `paths-owes-files-under-root`.
#[test]
fn split_lifted_path_claims_reference_paths_owes_files_under_root() {
    check_case("paths-owes-files-under-root");
}
