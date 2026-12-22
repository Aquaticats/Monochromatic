//! What:
//!  Captured layout allow-list round cases replayed against the Rust port.
//! Why:
//!  Every round three and round nine case keeps its own named test over the
//!  committed TypeScript oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // roundThree and roundNine cases from the committed corpus.
//! ```

use crate::support::check_case;

/// Captured case `round-nine-empty-lists`.
#[test]
fn split_file_and_library_readings_reference_round_nine_empty_lists() {
    check_case("round-nine-empty-lists");
}

/// Captured case `round-nine-folder-list-directory`.
#[test]
fn split_file_and_library_readings_reference_round_nine_folder_list_directory() {
    check_case("round-nine-folder-list-directory");
}

/// Captured case `round-nine-folder-list-missing`.
#[test]
fn split_file_and_library_readings_reference_round_nine_folder_list_missing() {
    check_case("round-nine-folder-list-missing");
}

/// Captured case `round-nine-no-package`.
#[test]
fn split_file_and_library_readings_reference_round_nine_no_package() {
    check_case("round-nine-no-package");
}

/// Captured case `round-nine-no-package-list-missing`.
#[test]
fn split_file_and_library_readings_reference_round_nine_no_package_list_missing() {
    check_case("round-nine-no-package-list-missing");
}

/// Captured case `round-nine-package-folder-finding`.
#[test]
fn split_file_and_library_readings_reference_round_nine_package_folder_finding() {
    check_case("round-nine-package-folder-finding");
}

/// Captured case `round-nine-package-loop-and-finding`.
#[test]
fn split_file_and_library_readings_reference_round_nine_package_loop_and_finding() {
    check_case("round-nine-package-loop-and-finding");
}

/// Captured case `round-nine-package-loop-unusable-array`.
#[test]
fn split_file_and_library_readings_reference_round_nine_package_loop_unusable_array() {
    check_case("round-nine-package-loop-unusable-array");
}

/// Captured case `round-nine-package-loop-unusable-directory`.
#[test]
fn split_file_and_library_readings_reference_round_nine_package_loop_unusable_directory() {
    check_case("round-nine-package-loop-unusable-directory");
}

/// Captured case `round-nine-package-loop-unusable-empty-list`.
#[test]
fn split_file_and_library_readings_reference_round_nine_package_loop_unusable_empty_list() {
    check_case("round-nine-package-loop-unusable-empty-list");
}

/// Captured case `round-nine-package-loop-unusable-missing`.
#[test]
fn split_file_and_library_readings_reference_round_nine_package_loop_unusable_missing() {
    check_case("round-nine-package-loop-unusable-missing");
}

/// Captured case `round-nine-package-loop-unusable-not-json-layout`.
#[test]
fn split_file_and_library_readings_reference_round_nine_package_loop_unusable_not_json_layout() {
    check_case("round-nine-package-loop-unusable-not-json-layout");
}

/// Captured case `round-nine-package-no-lists`.
#[test]
fn split_file_and_library_readings_reference_round_nine_package_no_lists() {
    check_case("round-nine-package-no-lists");
}

/// Captured case `round-nine-program-entries`.
#[test]
fn split_file_and_library_readings_reference_round_nine_program_entries() {
    check_case("round-nine-program-entries");
}

/// Captured case `round-nine-two-packages-mixed`.
#[test]
fn split_file_and_library_readings_reference_round_nine_two_packages_mixed() {
    check_case("round-nine-two-packages-mixed");
}

/// Captured case `round-three-empty-lists`.
#[test]
fn split_file_and_library_readings_reference_round_three_empty_lists() {
    check_case("round-three-empty-lists");
}

/// Captured case `round-three-no-package`.
#[test]
fn split_file_and_library_readings_reference_round_three_no_package() {
    check_case("round-three-no-package");
}

/// Captured case `round-three-no-package-list-missing`.
#[test]
fn split_file_and_library_readings_reference_round_three_no_package_list_missing() {
    check_case("round-three-no-package-list-missing");
}

/// Captured case `round-three-package-folder-finding-clean-file-list`.
#[test]
fn split_file_and_library_readings_reference_round_three_package_folder_finding_clean_file_list() {
    check_case("round-three-package-folder-finding-clean-file-list");
}

/// Captured case `round-three-package-loop-tolerated`.
#[test]
fn split_file_and_library_readings_reference_round_three_package_loop_tolerated() {
    check_case("round-three-package-loop-tolerated");
}

/// Captured case `round-three-package-loop-unusable-array`.
#[test]
fn split_file_and_library_readings_reference_round_three_package_loop_unusable_array() {
    check_case("round-three-package-loop-unusable-array");
}

/// Captured case `round-three-package-loop-unusable-directory`.
#[test]
fn split_file_and_library_readings_reference_round_three_package_loop_unusable_directory() {
    check_case("round-three-package-loop-unusable-directory");
}

/// Captured case `round-three-package-loop-unusable-empty-list`.
#[test]
fn split_file_and_library_readings_reference_round_three_package_loop_unusable_empty_list() {
    check_case("round-three-package-loop-unusable-empty-list");
}

/// Captured case `round-three-package-loop-unusable-missing`.
#[test]
fn split_file_and_library_readings_reference_round_three_package_loop_unusable_missing() {
    check_case("round-three-package-loop-unusable-missing");
}

/// Captured case `round-three-package-loop-unusable-not-json-layout`.
#[test]
fn split_file_and_library_readings_reference_round_three_package_loop_unusable_not_json_layout() {
    check_case("round-three-package-loop-unusable-not-json-layout");
}

/// Captured case `round-three-package-no-lists`.
#[test]
fn split_file_and_library_readings_reference_round_three_package_no_lists() {
    check_case("round-three-package-no-lists");
}

/// Captured case `round-three-program-and-package-loops`.
#[test]
fn split_file_and_library_readings_reference_round_three_program_and_package_loops() {
    check_case("round-three-program-and-package-loops");
}

/// Captured case `round-three-program-list-directory`.
#[test]
fn split_file_and_library_readings_reference_round_three_program_list_directory() {
    check_case("round-three-program-list-directory");
}

/// Captured case `round-three-program-list-missing`.
#[test]
fn split_file_and_library_readings_reference_round_three_program_list_missing() {
    check_case("round-three-program-list-missing");
}

/// Captured case `round-three-program-loop`.
#[test]
fn split_file_and_library_readings_reference_round_three_program_loop() {
    check_case("round-three-program-loop");
}

/// Captured case `round-three-two-packages-mixed`.
#[test]
fn split_file_and_library_readings_reference_round_three_two_packages_mixed() {
    check_case("round-three-two-packages-mixed");
}
