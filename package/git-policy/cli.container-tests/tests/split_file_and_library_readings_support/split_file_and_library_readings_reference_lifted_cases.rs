//! What:
//!  Captured lifted library round cases replayed against the Rust port.
//! Why:
//!  Every round ten and round eleven case keeps its own named test over the
//!  committed TypeScript oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // roundTen and roundEleven cases from the committed corpus.
//! ```

use crate::support::check_case;

/// Captured case `round-eleven-lifted-all`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_lifted_all() {
    check_case("round-eleven-lifted-all");
}

/// Captured case `round-eleven-list-array`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_list_array() {
    check_case("round-eleven-list-array");
}

/// Captured case `round-eleven-list-directory`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_list_directory() {
    check_case("round-eleven-list-directory");
}

/// Captured case `round-eleven-list-empty`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_list_empty() {
    check_case("round-eleven-list-empty");
}

/// Captured case `round-eleven-list-invalid-json`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_list_invalid_json() {
    check_case("round-eleven-list-invalid-json");
}

/// Captured case `round-eleven-list-missing`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_list_missing() {
    check_case("round-eleven-list-missing");
}

/// Captured case `round-eleven-manifest-declares-no-package`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_manifest_declares_no_package() {
    check_case("round-eleven-manifest-declares-no-package");
}

/// Captured case `round-eleven-no-build-second`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_no_build_second() {
    check_case("round-eleven-no-build-second");
}

/// Captured case `round-eleven-no-manifest-second`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_no_manifest_second() {
    check_case("round-eleven-no-manifest-second");
}

/// Captured case `round-eleven-no-readme-second`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_no_readme_second() {
    check_case("round-eleven-no-readme-second");
}

/// Captured case `round-eleven-no-row`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_no_row() {
    check_case("round-eleven-no-row");
}

/// Captured case `round-eleven-no-row-named`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_no_row_named() {
    check_case("round-eleven-no-row-named");
}

/// Captured case `round-eleven-no-source-third`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_no_source_third() {
    check_case("round-eleven-no-source-third");
}

/// Captured case `round-eleven-one-of-three`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_one_of_three() {
    check_case("round-eleven-one-of-three");
}

/// Captured case `round-eleven-path-one-over`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_path_one_over() {
    check_case("round-eleven-path-one-over");
}

/// Captured case `round-eleven-program-dependency`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_program_dependency() {
    check_case("round-eleven-program-dependency");
}

/// Captured case `round-eleven-program-names-declared`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_program_names_declared() {
    check_case("round-eleven-program-names-declared");
}

/// Captured case `round-eleven-program-path`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_program_path() {
    check_case("round-eleven-program-path");
}

/// Captured case `round-eleven-reject-invalid-placement-data`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_reject_invalid_placement_data() {
    check_case("round-eleven-reject-invalid-placement-data");
}

/// Captured case `round-eleven-reject-missing-placement-data`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_reject_missing_placement_data() {
    check_case("round-eleven-reject-missing-placement-data");
}

/// Captured case `round-eleven-reject-missing-program-manifest`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_reject_missing_program_manifest() {
    check_case("round-eleven-reject-missing-program-manifest");
}

/// Captured case `round-eleven-second-standing`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_second_standing() {
    check_case("round-eleven-second-standing");
}

/// Captured case `round-eleven-test-folders-standing`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_test_folders_standing() {
    check_case("round-eleven-test-folders-standing");
}

/// Captured case `round-eleven-unnamed-dependency`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_unnamed_dependency() {
    check_case("round-eleven-unnamed-dependency");
}

/// Captured case `round-eleven-unpinned-dependency`.
#[test]
fn split_file_and_library_readings_reference_round_eleven_unpinned_dependency() {
    check_case("round-eleven-unpinned-dependency");
}

/// Captured case `round-ten-lifted-all`.
#[test]
fn split_file_and_library_readings_reference_round_ten_lifted_all() {
    check_case("round-ten-lifted-all");
}

/// Captured case `round-ten-list-empty`.
#[test]
fn split_file_and_library_readings_reference_round_ten_list_empty() {
    check_case("round-ten-list-empty");
}

/// Captured case `round-ten-list-invalid-json`.
#[test]
fn split_file_and_library_readings_reference_round_ten_list_invalid_json() {
    check_case("round-ten-list-invalid-json");
}

/// Captured case `round-ten-list-missing`.
#[test]
fn split_file_and_library_readings_reference_round_ten_list_missing() {
    check_case("round-ten-list-missing");
}

/// Captured case `round-ten-no-build-test-folders`.
#[test]
fn split_file_and_library_readings_reference_round_ten_no_build_test_folders() {
    check_case("round-ten-no-build-test-folders");
}

/// Captured case `round-ten-no-manifest-second`.
#[test]
fn split_file_and_library_readings_reference_round_ten_no_manifest_second() {
    check_case("round-ten-no-manifest-second");
}

/// Captured case `round-ten-no-readme-test-folders`.
#[test]
fn split_file_and_library_readings_reference_round_ten_no_readme_test_folders() {
    check_case("round-ten-no-readme-test-folders");
}

/// Captured case `round-ten-no-source-third`.
#[test]
fn split_file_and_library_readings_reference_round_ten_no_source_third() {
    check_case("round-ten-no-source-third");
}

/// Captured case `round-ten-one-of-three`.
#[test]
fn split_file_and_library_readings_reference_round_ten_one_of_three() {
    check_case("round-ten-one-of-three");
}

/// Captured case `round-ten-path-one-over`.
#[test]
fn split_file_and_library_readings_reference_round_ten_path_one_over() {
    check_case("round-ten-path-one-over");
}

/// Captured case `round-ten-reject-invalid-placement-data`.
#[test]
fn split_file_and_library_readings_reference_round_ten_reject_invalid_placement_data() {
    check_case("round-ten-reject-invalid-placement-data");
}

/// Captured case `round-ten-reject-missing-placement-data`.
#[test]
fn split_file_and_library_readings_reference_round_ten_reject_missing_placement_data() {
    check_case("round-ten-reject-missing-placement-data");
}

/// Captured case `round-ten-reject-missing-program-manifest`.
#[test]
fn split_file_and_library_readings_reference_round_ten_reject_missing_program_manifest() {
    check_case("round-ten-reject-missing-program-manifest");
}

/// Captured case `round-ten-second-standing`.
#[test]
fn split_file_and_library_readings_reference_round_ten_second_standing() {
    check_case("round-ten-second-standing");
}

/// Captured case `round-ten-test-folders-standing`.
#[test]
fn split_file_and_library_readings_reference_round_ten_test_folders_standing() {
    check_case("round-ten-test-folders-standing");
}

/// Captured case `round-ten-unnamed-dependency`.
#[test]
fn split_file_and_library_readings_reference_round_ten_unnamed_dependency() {
    check_case("round-ten-unnamed-dependency");
}
