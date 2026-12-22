//! What:
//!  Captured lifted-library reading cases replayed against the Rust port.
//! Why:
//!  Every manifest,
//!  source,
//!  standing file,
//!  path and rejected input case keeps its own named test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // liftedLibraryReadingsOf cases from the committed corpus.
//! ```

use crate::support::check_case;

/// Captured case `readings-all-lifted`.
#[test]
fn split_lifted_path_claims_reference_readings_all_lifted() {
    check_case("readings-all-lifted");
}

/// Captured case `readings-manifest-ahead`.
#[test]
fn split_lifted_path_claims_reference_readings_manifest_ahead() {
    check_case("readings-manifest-ahead");
}

/// Captured case `readings-test-folders-standing`.
#[test]
fn split_lifted_path_claims_reference_readings_test_folders_standing() {
    check_case("readings-test-folders-standing");
}

/// Captured case `readings-no-manifest`.
#[test]
fn split_lifted_path_claims_reference_readings_no_manifest() {
    check_case("readings-no-manifest");
}

/// Captured case `readings-no-source`.
#[test]
fn split_lifted_path_claims_reference_readings_no_source() {
    check_case("readings-no-source");
}

/// Captured case `readings-unnamed-dependency`.
#[test]
fn split_lifted_path_claims_reference_readings_unnamed_dependency() {
    check_case("readings-unnamed-dependency");
}

/// Captured case `readings-one-of-three`.
#[test]
fn split_lifted_path_claims_reference_readings_one_of_three() {
    check_case("readings-one-of-three");
}

/// Captured case `readings-no-row`.
#[test]
fn split_lifted_path_claims_reference_readings_no_row() {
    check_case("readings-no-row");
}

/// Captured case `readings-row-named`.
#[test]
fn split_lifted_path_claims_reference_readings_row_named() {
    check_case("readings-row-named");
}

/// Captured case `readings-path-stands`.
#[test]
fn split_lifted_path_claims_reference_readings_path_stands() {
    check_case("readings-path-stands");
}

/// Captured case `readings-path-one-over`.
#[test]
fn split_lifted_path_claims_reference_readings_path_one_over() {
    check_case("readings-path-one-over");
}

/// Captured case `readings-path-apart`.
#[test]
fn split_lifted_path_claims_reference_readings_path_apart() {
    check_case("readings-path-apart");
}

/// Captured case `readings-path-no-row`.
#[test]
fn split_lifted_path_claims_reference_readings_path_no_row() {
    check_case("readings-path-no-row");
}

/// Captured case `readings-path-key-named`.
#[test]
fn split_lifted_path_claims_reference_readings_path_key_named() {
    check_case("readings-path-key-named");
}

/// Captured case `readings-path-sidecar-lost`.
#[test]
fn split_lifted_path_claims_reference_readings_path_sidecar_lost() {
    check_case("readings-path-sidecar-lost");
}

/// Captured case `readings-path-sidecar-elsewhere`.
#[test]
fn split_lifted_path_claims_reference_readings_path_sidecar_elsewhere() {
    check_case("readings-path-sidecar-elsewhere");
}

/// Captured case `readings-path-split-lost`.
#[test]
fn split_lifted_path_claims_reference_readings_path_split_lost() {
    check_case("readings-path-split-lost");
}

/// Captured case `readings-shelf-unreadable`.
#[test]
fn split_lifted_path_claims_reference_readings_shelf_unreadable() {
    check_case("readings-shelf-unreadable");
}

/// Captured case `readings-shelf-invalid-json`.
#[test]
fn split_lifted_path_claims_reference_readings_shelf_invalid_json() {
    check_case("readings-shelf-invalid-json");
}

/// Captured case `readings-shelf-missing-row`.
#[test]
fn split_lifted_path_claims_reference_readings_shelf_missing_row() {
    check_case("readings-shelf-missing-row");
}

/// Captured case `readings-missing-lifted-list`.
#[test]
fn split_lifted_path_claims_reference_readings_missing_lifted_list() {
    check_case("readings-missing-lifted-list");
}

/// Captured case `readings-reject-missing-placement-data`.
#[test]
fn split_lifted_path_claims_reference_readings_reject_missing_placement_data() {
    check_case("readings-reject-missing-placement-data");
}

/// Captured case `readings-reject-invalid-placement-data`.
#[test]
fn split_lifted_path_claims_reference_readings_reject_invalid_placement_data() {
    check_case("readings-reject-invalid-placement-data");
}

/// Captured case `readings-reject-placement-data-no-after`.
#[test]
fn split_lifted_path_claims_reference_readings_reject_placement_data_no_after() {
    check_case("readings-reject-placement-data-no-after");
}

/// Captured case `readings-reject-placement-data-is-directory`.
#[test]
fn split_lifted_path_claims_reference_readings_reject_placement_data_is_directory() {
    check_case("readings-reject-placement-data-is-directory");
}

/// Captured case `readings-reject-missing-program-manifest`.
#[test]
fn split_lifted_path_claims_reference_readings_reject_missing_program_manifest() {
    check_case("readings-reject-missing-program-manifest");
}

/// Captured case `readings-reject-program-manifest-is-directory`.
#[test]
fn split_lifted_path_claims_reference_readings_reject_program_manifest_is_directory() {
    check_case("readings-reject-program-manifest-is-directory");
}
