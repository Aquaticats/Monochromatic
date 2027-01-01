//! What:
//!  The named TypeScript unit-test cases whose behavior this boundary owns.
//! Why:
//!  Each Rust test name mirrors one `it` case in the version-bump and repair library
//!  test files and replays its counted-path oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // it('reports the library file that names a program module, under the level', ...);
//! ```

use monochromatic_empty_home as _;

mod split_library_code_uses_corpus_support;

use split_library_code_uses_corpus_support::run_case;
use split_library_code_uses_corpus_support::run_cases;

#[test]
fn split_library_code_uses_typescript_reports_library_file_that_names_program_module_under_level() {
    run_case("typescript-version-bump-reports-library-file-under-level");
}

#[test]
fn split_library_code_uses_typescript_reports_same_library_file_one_level_up() {
    run_case("typescript-version-bump-reports-library-file-one-level-up");
}

#[test]
fn split_library_code_uses_typescript_names_no_program_in_either_shape() {
    run_cases(&[
        "typescript-version-bump-names-no-program-under-level",
        "typescript-version-bump-names-no-program-one-level-up",
    ]);
}

#[test]
fn split_library_code_uses_typescript_reads_no_library_file_in_tree_that_holds_none() {
    run_case("typescript-version-bump-no-library-file-counts-nothing");
}

#[test]
fn split_library_code_uses_typescript_lifted_library_file_names_program_by_crate_name() {
    run_case("typescript-version-bump-lifted-file-names-program");
}

#[test]
fn split_library_code_uses_typescript_repair_reports_test_file_under_level() {
    run_case("typescript-repair-reports-library-test-file-under-level");
}

#[test]
fn split_library_code_uses_typescript_repair_reports_same_test_file_one_level_up() {
    run_case("typescript-repair-reports-library-test-file-one-level-up");
}

#[test]
fn split_library_code_uses_typescript_repair_names_no_program_in_either_shape() {
    run_cases(&[
        "typescript-repair-names-no-program-under-level",
        "typescript-repair-names-no-program-one-level-up",
    ]);
}

#[test]
fn split_library_code_uses_typescript_repair_reads_no_test_file_in_tree_that_holds_none() {
    run_case("typescript-repair-no-library-test-file-counts-nothing");
}

#[test]
fn split_library_code_uses_typescript_repair_lifted_test_file_names_program_crate_name() {
    run_case("typescript-repair-lifted-file-names-program");
}
