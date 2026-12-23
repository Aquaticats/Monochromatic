//! Captured TypeScript repair layout cases replayed against the Rust port.
//!
//! The layout fields `names` and `testFiles` are compared;
//! the captured `programPaths` field waits on the crate-split library use counter,
//! which is reported as a missing caller dependency.

mod source_layout_corpus_support;

use source_layout_corpus_support::run_case;

/// Captured case:
/// repair-lifted-up.
#[test]
fn source_layout_repair_lifted_up() {
    run_case("repair-lifted-up");
}

/// Captured case:
/// repair-live-library-tests.
#[test]
fn source_layout_repair_live_library_tests() {
    run_case("repair-live-library-tests");
}

/// Captured case:
/// repair-live-toolchain-file-placing.
#[test]
fn source_layout_repair_live_toolchain_file_placing() {
    run_case("repair-live-toolchain-file-placing");
}

/// Captured case:
/// repair-no-program-level.
#[test]
fn source_layout_repair_no_program_level() {
    run_case("repair-no-program-level");
}

/// Captured case:
/// repair-no-program-up.
#[test]
fn source_layout_repair_no_program_up() {
    run_case("repair-no-program-up");
}

/// Captured case:
/// repair-none-up.
#[test]
fn source_layout_repair_none_up() {
    run_case("repair-none-up");
}

/// Captured case:
/// repair-program-paths-level.
#[test]
fn source_layout_repair_program_paths_level() {
    run_case("repair-program-paths-level");
}

/// Captured case:
/// repair-program-paths-up.
#[test]
fn source_layout_repair_program_paths_up() {
    run_case("repair-program-paths-up");
}
