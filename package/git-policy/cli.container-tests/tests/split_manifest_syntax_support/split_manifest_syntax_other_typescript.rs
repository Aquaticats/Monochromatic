//! What:
//!  The remaining captured TypeScript manifest cases from rounds two,
//!  six,
//!  ten,
//!  eleven and thirteen.
//! Why:
//!  Package-name absence,
//!  program dependency matching and fixture manifests keep named Rust tests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-*unit.test.ts
//! ```

use crate::support;

/// Captured case `round_six_manifest_of_a_package`.
#[test]
fn round_six_manifest_of_a_package() {
    support::check_manifest_case("round_six_manifest_of_a_package");
}

/// Captured case `round_six_manifest_of_no_package`.
#[test]
fn round_six_manifest_of_no_package() {
    support::check_manifest_case("round_six_manifest_of_no_package");
}

/// Captured case `round_two_manifest_of_a_package`.
#[test]
fn round_two_manifest_of_a_package() {
    support::check_manifest_case("round_two_manifest_of_a_package");
}

/// Captured case `round_two_manifest_of_no_package`.
#[test]
fn round_two_manifest_of_no_package() {
    support::check_manifest_case("round_two_manifest_of_no_package");
}

/// Captured case `whether_library_left_program_manifest`.
#[test]
fn whether_library_left_program_manifest() {
    support::check_manifest_case("whether_library_left_program_manifest");
}

/// Captured case `whether_library_left_program_manifest_with_library`.
#[test]
fn whether_library_left_program_manifest_with_library() {
    support::check_manifest_case("whether_library_left_program_manifest_with_library");
}

/// Captured case `whether_library_left_dependency_named`.
#[test]
fn whether_library_left_dependency_named() {
    support::check_dependency_on("whether_library_left_dependency_named");
}

/// Captured case `whether_library_left_dependency_absent`.
#[test]
fn whether_library_left_dependency_absent() {
    support::check_dependency_on("whether_library_left_dependency_absent");
}

/// Captured case `round_thirteen_library_line_named`.
#[test]
fn round_thirteen_library_line_named() {
    support::check_dependency_on("round_thirteen_library_line_named");
}

/// Captured case `read_from_tree_program_manifest`.
#[test]
fn read_from_tree_program_manifest() {
    support::check_manifest_case("read_from_tree_program_manifest");
    support::check_path_dependency(
        "read_from_tree_program_manifest_monochromatic_dependent_version_bump_check",
    );
}
