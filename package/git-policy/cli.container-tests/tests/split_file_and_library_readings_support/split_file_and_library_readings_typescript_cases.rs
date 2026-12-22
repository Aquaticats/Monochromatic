//! What:
//!  TypeScript unit-test cases preserved by name over the captured corpus.
//! Why:
//!  Each named TypeScript control maps to the captured cases that cover its
//!  round outputs.
//!  Helper-level cases already covered by `split_lifted_path_claims` stay in
//!  that group.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Executed by the four live TypeScript unit suites named in the corpus README.
//! ```

use crate::support::check_case;

/// TypeScript case:
/// round 3 reads not done when a lifted package's file-loop list tolerates a
/// use,
/// and names the package and that entry
/// (`the-crate-split-rounds-left-rounds-three-and-nine-over-the-lifted-packages.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_round_three_package_loop_tolerated() {
    check_case("round-three-package-loop-tolerated");
}

/// TypeScript case:
/// round 9 reads not done when a lifted package's folder-rule list tolerates a
/// finding,
/// and names the package
/// (`the-crate-split-rounds-left-rounds-three-and-nine-over-the-lifted-packages.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_round_nine_package_finding_tolerated() {
    check_case("round-three-package-folder-finding-clean-file-list");
    check_case("round-nine-package-loop-and-finding");
}

/// TypeScript case:
/// both lines read not done when a package stands with no list of their rule,
/// and name the list they could not read
/// (`the-crate-split-rounds-left-rounds-three-and-nine-over-the-lifted-packages.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_rounds_three_and_nine_package_no_lists() {
    check_case("round-three-package-no-lists");
    check_case("round-nine-package-no-lists");
}

/// TypeScript case:
/// both lines read done with both lists empty,
/// and name the program's list and the package's
/// (`the-crate-split-rounds-left-rounds-three-and-nine-over-the-lifted-packages.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_rounds_three_and_nine_empty_lists() {
    check_case("round-three-empty-lists");
    check_case("round-nine-empty-lists");
}

/// TypeScript case:
/// both lines read what the command read before when no package stands,
/// in the same words and the same count
/// (`the-crate-split-rounds-left-rounds-three-and-nine-over-the-lifted-packages.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_rounds_three_and_nine_no_package() {
    check_case("round-three-no-package");
    check_case("round-nine-no-package");
}

/// TypeScript case:
/// both lines read not done when no package stands and the plan's list is
/// missing,
/// and name the list
/// (`the-crate-split-rounds-left-rounds-three-and-nine-over-the-lifted-packages.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_rounds_three_and_nine_no_package_list_missing() {
    check_case("round-three-no-package-list-missing");
    check_case("round-nine-no-package-list-missing");
}

/// TypeScript case:
/// both lines read not done when the plan's list is missing and a lifted
/// package tolerates a loop and a finding,
/// and name the list
/// (`the-crate-split-rounds-left-rounds-three-and-nine-over-the-lifted-packages.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_rounds_three_and_nine_unusable_list_missing() {
    check_case("round-three-package-loop-unusable-missing");
    check_case("round-nine-package-loop-unusable-missing");
}

/// TypeScript case:
/// both lines read not done when the plan's list is not JSON and a lifted
/// package tolerates a loop and a finding,
/// and name the list
/// (`the-crate-split-rounds-left-rounds-three-and-nine-over-the-lifted-packages.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_rounds_three_and_nine_unusable_list_not_json() {
    check_case("round-three-package-loop-unusable-not-json-layout");
    check_case("round-nine-package-loop-unusable-not-json-layout");
}

/// TypeScript case:
/// both lines read not done when the plan's list names no lifted library and a
/// lifted package tolerates a loop and a finding,
/// and name the list
/// (`the-crate-split-rounds-left-rounds-three-and-nine-over-the-lifted-packages.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_rounds_three_and_nine_unusable_list_empty() {
    check_case("round-three-package-loop-unusable-empty-list");
    check_case("round-nine-package-loop-unusable-empty-list");
}

/// TypeScript case:
/// both lines read not done when the plan's list is a JSON array with no list
/// in it and a lifted package tolerates a loop and a finding,
/// and name the list
/// (`the-crate-split-rounds-left-rounds-three-and-nine-over-the-lifted-packages.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_rounds_three_and_nine_unusable_list_array() {
    check_case("round-three-package-loop-unusable-array");
    check_case("round-nine-package-loop-unusable-array");
}

/// TypeScript case:
/// both lines read not done when the plan's list is a directory and a lifted
/// package tolerates a loop and a finding,
/// and name the list
/// (`the-crate-split-rounds-left-rounds-three-and-nine-over-the-lifted-packages.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_rounds_three_and_nine_unusable_list_directory() {
    check_case("round-three-package-loop-unusable-directory");
    check_case("round-nine-package-loop-unusable-directory");
}

/// TypeScript case:
/// every library the plan lifts reads lifted in a tree where its files have
/// left the program crate
/// (`the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_every_library_reads_lifted() {
    check_case("round-ten-lifted-all");
    check_case("round-eleven-lifted-all");
}

/// TypeScript case:
/// round 13 reads done beside round 11 when every library has left the program
/// crate
/// (`the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_round_eleven_done_beside_round_thirteen() {
    check_case("round-eleven-lifted-all");
}

/// TypeScript case:
/// a manifest that stands while the library keeps its file in the program
/// crate does not read lifted
/// (`the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_manifest_ahead_does_not_read_lifted() {
    check_case("round-ten-second-standing");
    check_case("round-eleven-second-standing");
}

/// TypeScript case:
/// round 10 does not read done while the test-folders library keeps its file
/// in the program crate
/// (`the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_test_folders_file_still_standing() {
    check_case("round-ten-test-folders-standing");
    check_case("round-eleven-test-folders-standing");
}

/// TypeScript case:
/// a library whose files have left with no manifest does not read lifted
/// (`the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_no_manifest_does_not_read_lifted() {
    check_case("round-ten-no-manifest-second");
    check_case("round-eleven-no-manifest-second");
}

/// TypeScript case:
/// a package that holds no source of its own does not read lifted
/// (`the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_no_source_does_not_read_lifted() {
    check_case("round-ten-no-source-third");
    check_case("round-eleven-no-source-third");
}

/// TypeScript case:
/// a library whose crate a file of the program names does not read lifted
/// while the manifest names it not
/// (`the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_program_names_unnamed_crate() {
    check_case("round-ten-unnamed-dependency");
    check_case("round-eleven-unnamed-dependency");
}

/// TypeScript case:
/// one library lifted while the others keep their files in the program crate
/// reads not done and names them
/// (`the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_one_of_three_lifted_names_others() {
    check_case("round-ten-one-of-three");
    check_case("round-eleven-one-of-three");
}

/// TypeScript case:
/// rounds 10 and 11 do not read done when the list of lifted libraries is
/// missing or not JSON
/// (`the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_unreadable_lifted_list() {
    check_case("round-ten-list-missing");
    check_case("round-eleven-list-missing");
    check_case("round-ten-list-invalid-json");
    check_case("round-eleven-list-invalid-json");
}

/// TypeScript case:
/// a library the plan's data gives no file does not read lifted,
/// and the line names the plan's data
/// (`the-crate-split-rounds-left-whether-a-library-the-plan-gives-no-file-has-left.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_no_row_library_names_plan_data() {
    check_case("round-eleven-no-row");
}

/// TypeScript case:
/// the same tree reads lifted once a row of the plan's data names the library
/// (`the-crate-split-rounds-left-whether-a-library-the-plan-gives-no-file-has-left.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_row_named_reads_lifted() {
    check_case("round-eleven-no-row-named");
}

/// TypeScript case:
/// every placed file standing at the path its row names reads lifted,
/// and both lines read done
/// (`the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_every_placed_file_stands() {
    check_case("round-ten-lifted-all");
    check_case("round-eleven-lifted-all");
}

/// TypeScript case:
/// a placed file written one folder over keeps both lines not done and names
/// the path it expected
/// (`the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_placed_file_one_folder_over() {
    check_case("round-ten-path-one-over");
    check_case("round-eleven-path-one-over");
}

/// TypeScript case:
/// every file the placing gives,
/// rows and rule-placed files alike,
/// standing at its path reads lifted
/// (`the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`).
#[test]
fn split_file_and_library_readings_typescript_every_row_and_rule_file_stands() {
    check_case("round-ten-lifted-all");
    check_case("round-eleven-lifted-all");
}
