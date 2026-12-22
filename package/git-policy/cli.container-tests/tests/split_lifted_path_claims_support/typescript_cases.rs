//! What:
//!  TypeScript unit-test cases preserved by name over the captured corpus.
//! Why:
//!  Each named TypeScript control maps to the captured cases that cover its
//!  branches.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Executed by the three live TypeScript unit suites named in the corpus README.
//! ```

use crate::support::check_case;

/// TypeScript case:
/// every library the plan lifts reads lifted in a tree where its files have
/// left the program crate
/// (`the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`).
#[test]
fn split_lifted_path_claims_typescript_every_library_reads_lifted() {
    check_case("readings-all-lifted");
}

/// TypeScript case:
/// round 13 reads done beside round 11 when every library has left the program
/// crate
/// (`the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`).
#[test]
fn split_lifted_path_claims_typescript_round_thirteen_beside_round_eleven() {
    check_case("readings-all-lifted");
}

/// TypeScript case:
/// a manifest that stands while the library keeps its file in the program
/// crate does not read lifted
/// (`the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`).
#[test]
fn split_lifted_path_claims_typescript_manifest_ahead_does_not_read_lifted() {
    check_case("readings-manifest-ahead");
}

/// TypeScript case:
/// round 10 does not read done while the test-folders library keeps its file
/// in the program crate
/// (`the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`).
#[test]
fn split_lifted_path_claims_typescript_test_folders_file_still_standing() {
    check_case("readings-test-folders-standing");
}

/// TypeScript case:
/// a library whose files have left with no manifest does not read lifted
/// (`the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`).
#[test]
fn split_lifted_path_claims_typescript_no_manifest_does_not_read_lifted() {
    check_case("readings-no-manifest");
}

/// TypeScript case:
/// a package that holds no source of its own does not read lifted
/// (`the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`).
#[test]
fn split_lifted_path_claims_typescript_no_source_does_not_read_lifted() {
    check_case("readings-no-source");
}

/// TypeScript case:
/// a library whose crate a file of the program names does not read lifted
/// while the manifest names it not
/// (`the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`).
#[test]
fn split_lifted_path_claims_typescript_program_names_unnamed_crate() {
    check_case("readings-unnamed-dependency");
}

/// TypeScript case:
/// one library lifted while the others keep their files in the program crate
/// reads not done and names them
/// (`the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`).
#[test]
fn split_lifted_path_claims_typescript_one_of_three_lifted_names_others() {
    check_case("readings-one-of-three");
}

/// TypeScript case:
/// rounds 10 and 11 do not read done when the list of lifted libraries is
/// missing or not JSON
/// (`the-crate-split-rounds-left-whether-a-library-has-left.unit.test.ts`).
#[test]
fn split_lifted_path_claims_typescript_unreadable_lifted_list() {
    check_case("readings-missing-lifted-list");
}

/// TypeScript case:
/// a library the plan's data gives no file does not read lifted,
/// and the line names the plan's data
/// (`the-crate-split-rounds-left-whether-a-library-the-plan-gives-no-file-has-left.unit.test.ts`).
#[test]
fn split_lifted_path_claims_typescript_no_row_library_names_plan_data() {
    check_case("readings-no-row");
}

/// TypeScript case:
/// the same tree reads lifted once a row of the plan's data names the library
/// (`the-crate-split-rounds-left-whether-a-library-the-plan-gives-no-file-has-left.unit.test.ts`).
#[test]
fn split_lifted_path_claims_typescript_row_named_reads_lifted() {
    check_case("readings-row-named");
}

/// TypeScript case:
/// every placed file standing at the path its row names reads lifted,
/// and both lines read done
/// (`the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`).
#[test]
fn split_lifted_path_claims_typescript_every_placed_file_stands() {
    check_case("readings-path-stands");
    check_case("paths-expected-path-stands-test-folders");
    check_case("paths-expected-path-stands-second");
}

/// TypeScript case:
/// a placed file written one folder over keeps both lines not done and names
/// the path it expected
/// (`the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`).
#[test]
fn split_lifted_path_claims_typescript_placed_file_one_folder_over() {
    check_case("readings-path-one-over");
}

/// TypeScript case:
/// a file at its right path and a copy still in the crate are counted apart
/// (`the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`).
#[test]
fn split_lifted_path_claims_typescript_right_path_and_copy_apart() {
    check_case("readings-path-apart");
}

/// TypeScript case:
/// a library the placing gives no row reads as it reads today
/// (`the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`).
#[test]
fn split_lifted_path_claims_typescript_no_row_reads_as_before() {
    check_case("readings-path-no-row");
}

/// TypeScript case:
/// a row that names no file keeps the name its key's last segment carries
/// (`the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`).
#[test]
fn split_lifted_path_claims_typescript_row_naming_no_file_keeps_key_name() {
    check_case("readings-path-key-named");
    check_case("paths-expected-path-stands-planning-key");
    check_case("paths-expected-path-stands-decided-key");
}

/// TypeScript case:
/// a sidecar test file the lift lost keeps both lines not done and names the
/// path beside its subject
/// (`the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`).
#[test]
fn split_lifted_path_claims_typescript_sidecar_lost_names_path_beside_subject() {
    check_case("readings-path-sidecar-lost");
}

/// TypeScript case:
/// a sidecar test file the lift wrote into another folder of the package keeps
/// both lines not done
/// (`the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`).
#[test]
fn split_lifted_path_claims_typescript_sidecar_elsewhere_stays_not_done() {
    check_case("readings-path-sidecar-elsewhere");
}

/// TypeScript case:
/// a file the split rule gives the library keeps the line not done when its
/// package lost it
/// (`the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`).
#[test]
fn split_lifted_path_claims_typescript_split_rule_file_lost() {
    check_case("readings-path-split-lost");
}

/// TypeScript case:
/// every file the placing gives,
/// rows and rule-placed files alike,
/// standing at its path reads lifted
/// (`the-crate-split-rounds-left-whether-a-lifted-file-stands-at-the-path-its-placement-names.unit.test.ts`).
#[test]
fn split_lifted_path_claims_typescript_every_row_and_rule_file_stands() {
    check_case("readings-path-stands");
    check_case("paths-expected-sidecar-declared-in-standing-file");
}
