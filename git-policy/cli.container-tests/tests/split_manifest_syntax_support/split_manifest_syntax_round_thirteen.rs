//! What:
//!  The manifest inputs of the round-thirteen program-manifest controls.
//! Why:
//!  Every captured dependency shape and library shape keeps its own named Rust test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-round-thirteen-reads-the-programs-manifest.unit.test.ts
//! ```

use crate::support;

// Check one captured round-thirteen manifest shape and its package name.
fn check_taken(name: &str) {
    support::check_manifest_case(name);
}

/// Captured case `round_thirteen_taken_table_of_its_own`.
#[test]
fn round_thirteen_taken_table_of_its_own() {
    check_taken("round_thirteen_taken_table_of_its_own");
}

/// Captured case `round_thirteen_taken_dev_dependencies_table`.
#[test]
fn round_thirteen_taken_dev_dependencies_table() {
    check_taken("round_thirteen_taken_dev_dependencies_table");
}

/// Captured case `round_thirteen_taken_build_dependencies_table`.
#[test]
fn round_thirteen_taken_build_dependencies_table() {
    check_taken("round_thirteen_taken_build_dependencies_table");
}

/// Captured case `round_thirteen_taken_target_dependencies_table`.
#[test]
fn round_thirteen_taken_target_dependencies_table() {
    check_taken("round_thirteen_taken_target_dependencies_table");
}

/// Captured case `round_thirteen_taken_dotted_workspace`.
#[test]
fn round_thirteen_taken_dotted_workspace() {
    check_taken("round_thirteen_taken_dotted_workspace");
}

/// Captured case `round_thirteen_taken_dotted_version`.
#[test]
fn round_thirteen_taken_dotted_version() {
    check_taken("round_thirteen_taken_dotted_version");
}

/// Captured case `round_thirteen_taken_quoted_key`.
#[test]
fn round_thirteen_taken_quoted_key() {
    check_taken("round_thirteen_taken_quoted_key");
}

/// Captured case `round_thirteen_taken_target_dev_dependencies_bare`.
#[test]
fn round_thirteen_taken_target_dev_dependencies_bare() {
    check_taken("round_thirteen_taken_target_dev_dependencies_bare");
}

/// Captured case `round_thirteen_taken_target_build_dependencies_bare`.
#[test]
fn round_thirteen_taken_target_build_dependencies_bare() {
    check_taken("round_thirteen_taken_target_build_dependencies_bare");
}

/// Captured case `round_thirteen_taken_target_dev_dependencies_table`.
#[test]
fn round_thirteen_taken_target_dev_dependencies_table() {
    check_taken("round_thirteen_taken_target_dev_dependencies_table");
}

/// Captured case `round_thirteen_taken_target_build_dependencies_table`.
#[test]
fn round_thirteen_taken_target_build_dependencies_table() {
    check_taken("round_thirteen_taken_target_build_dependencies_table");
}

/// Captured case `round_thirteen_taken_target_dev_dependencies_dotted`.
#[test]
fn round_thirteen_taken_target_dev_dependencies_dotted() {
    check_taken("round_thirteen_taken_target_dev_dependencies_dotted");
}

/// Captured case `round_thirteen_taken_target_build_dependencies_quoted`.
#[test]
fn round_thirteen_taken_target_build_dependencies_quoted() {
    check_taken("round_thirteen_taken_target_build_dependencies_quoted");
}

/// Captured case `round_thirteen_library_shape_table`.
#[test]
fn round_thirteen_library_shape_table() {
    support::check_manifest_case("round_thirteen_library_shape_table");
    support::check_path_dependency(
        "round_thirteen_library_shape_table_monochromatic_parallel_work_within_a_budget",
    );
}

/// Captured case `round_thirteen_library_shape_dotted`.
#[test]
fn round_thirteen_library_shape_dotted() {
    support::check_manifest_case("round_thirteen_library_shape_dotted");
    support::check_path_dependency(
        "round_thirteen_library_shape_dotted_monochromatic_parallel_work_within_a_budget",
    );
}

/// Captured case `round_thirteen_library_shape_quoted`.
#[test]
fn round_thirteen_library_shape_quoted() {
    support::check_manifest_case("round_thirteen_library_shape_quoted");
    support::check_path_dependency(
        "round_thirteen_library_shape_quoted_monochromatic_parallel_work_within_a_budget",
    );
}

/// Captured case `round_thirteen_commented_shape`.
#[test]
fn round_thirteen_commented_shape() {
    support::check_manifest_case("round_thirteen_commented_shape");
}

/// Captured case `round_thirteen_deeper_shape`.
#[test]
fn round_thirteen_deeper_shape() {
    support::check_manifest_case("round_thirteen_deeper_shape");
}

/// Captured case `round_thirteen_workspace_and_metadata_shape`.
#[test]
fn round_thirteen_workspace_and_metadata_shape() {
    support::check_manifest_case("round_thirteen_workspace_and_metadata_shape");
}

/// Captured case `round_thirteen_fixture_program_manifest`.
#[test]
fn round_thirteen_fixture_program_manifest() {
    support::check_manifest_case("round_thirteen_fixture_program_manifest");
}

/// Captured case `round_thirteen_program_manifest_with_library_line`.
#[test]
fn round_thirteen_program_manifest_with_library_line() {
    support::check_manifest_case("round_thirteen_program_manifest_with_library_line");
    support::check_path_dependency(
        "round_thirteen_program_manifest_with_library_line_monochromatic_parallel_work_within_a_budget",
    );
}

/// Captured case `round_thirteen_program_manifest_with_bytes_line`.
#[test]
fn round_thirteen_program_manifest_with_bytes_line() {
    support::check_manifest_case("round_thirteen_program_manifest_with_bytes_line");
}

/// Captured case `round_thirteen_binstall_gone_manifest`.
#[test]
fn round_thirteen_binstall_gone_manifest() {
    support::check_manifest_case("round_thirteen_binstall_gone_manifest");
}
