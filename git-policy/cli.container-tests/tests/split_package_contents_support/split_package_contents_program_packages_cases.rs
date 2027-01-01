//! What:
//!  Captured program package cases replayed against the Rust port.
//! Why:
//!  Each manifest shape and folded list shape keeps its own named test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // programPackagesIn cases from the committed corpus.
//! ```

use crate::support::run_case;

/// Captured case `program-packages-good`.
#[test]
fn split_package_contents_program_packages_good() {
    run_case("program-packages-good");
}

/// Captured case `program-packages-no-folded`.
#[test]
fn split_package_contents_program_packages_no_folded() {
    run_case("program-packages-no-folded");
}

/// Captured case `program-packages-multiple-folded`.
#[test]
fn split_package_contents_program_packages_multiple_folded() {
    run_case("program-packages-multiple-folded");
}

/// Captured case `program-packages-duplicate-folded`.
#[test]
fn split_package_contents_program_packages_duplicate_folded() {
    run_case("program-packages-duplicate-folded");
}

/// Captured case `program-packages-missing-package-name`.
#[test]
fn split_package_contents_program_packages_missing_package_name() {
    run_case("program-packages-missing-package-name");
}

/// Captured case `program-packages-no-package-table`.
#[test]
fn split_package_contents_program_packages_no_package_table() {
    run_case("program-packages-no-package-table");
}

/// Captured case `program-packages-package-without-name`.
#[test]
fn split_package_contents_program_packages_package_without_name() {
    run_case("program-packages-package-without-name");
}

/// Captured case `program-packages-empty-name`.
#[test]
fn split_package_contents_program_packages_empty_name() {
    run_case("program-packages-empty-name");
}

/// Captured case `program-packages-single-quoted-name`.
#[test]
fn split_package_contents_program_packages_single_quoted_name() {
    run_case("program-packages-single-quoted-name");
}

/// Captured case `program-packages-name-spaces`.
#[test]
fn split_package_contents_program_packages_name_spaces() {
    run_case("program-packages-name-spaces");
}

/// Captured case `program-packages-first-name-wins`.
#[test]
fn split_package_contents_program_packages_first_name_wins() {
    run_case("program-packages-first-name-wins");
}

/// Captured case `program-packages-no-equals`.
#[test]
fn split_package_contents_program_packages_no_equals() {
    run_case("program-packages-no-equals");
}

/// Captured case `program-packages-comment-name`.
#[test]
fn split_package_contents_program_packages_comment_name() {
    run_case("program-packages-comment-name");
}

/// Captured case `program-packages-comment-header`.
#[test]
fn split_package_contents_program_packages_comment_header() {
    run_case("program-packages-comment-header");
}

/// Captured case `program-packages-crlf`.
#[test]
fn split_package_contents_program_packages_crlf() {
    run_case("program-packages-crlf");
}

/// Captured case `program-packages-name-in-metadata`.
#[test]
fn split_package_contents_program_packages_name_in_metadata() {
    run_case("program-packages-name-in-metadata");
}

/// Captured case `program-packages-dotted-name`.
#[test]
fn split_package_contents_program_packages_dotted_name() {
    run_case("program-packages-dotted-name");
}

/// Captured case `program-packages-malformed-header`.
#[test]
fn split_package_contents_program_packages_malformed_header() {
    run_case("program-packages-malformed-header");
}

/// Captured case `program-packages-trailing-comment-value`.
#[test]
fn split_package_contents_program_packages_trailing_comment_value() {
    run_case("program-packages-trailing-comment-value");
}
