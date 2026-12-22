//! What:
//!  Round thirteen's decision list refusals,
//!  extra branch cases and the direct tree operations.
//! Why:
//!  Missing,
//!  malformed,
//!  empty and unreadable lists,
//!  missing sections,
//!  missing manifests,
//!  invalid placement data and the direct two-sides and dependency lines cases
//!  each keep their captured expected outcome.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-round-thirteen-reads-the-programs-manifest.unit.test.ts
//! ```

/// Import the captured case runner.
use super::split_program_dependencies_runner::run_case;

/// TypeScript test:
/// round 13 does not read done when the list of lifted libraries is missing,
/// and prints its refusal.
#[test]
fn list_missing() {
    run_case("list-missing");
}

/// TypeScript test:
/// round 13 does not read done when the list of lifted libraries is not JSON,
/// and prints its refusal.
#[test]
fn list_not_json() {
    run_case("list-not-json");
}

/// TypeScript test:
/// round 13 does not read done when the list of lifted libraries names no library,
/// because an empty list proves nothing.
#[test]
fn list_empty() {
    run_case("list-empty");
}

/// Extra refusal:
/// round 13 does not read done when the list of lifted libraries cannot be read,
/// and prints its refusal.
#[test]
fn list_unreadable() {
    run_case("list-unreadable");
}

/// Extra branch:
/// round 13 does not read done when all kept sections are missing.
#[test]
fn missing_all_kept_sections() {
    run_case("missing-all-kept-sections");
}

/// Extra branch:
/// round 13 does not read done when fewer lifted libraries stand.
#[test]
fn standing_library_missing() {
    run_case("standing-library-missing");
}

/// Rejection case:
/// round 13 rejects when the program manifest is missing.
#[test]
fn missing_program_manifest() {
    run_case("missing-program-manifest");
}

/// Rejection case:
/// round 13 rejects when placement data is not JSON.
#[test]
fn invalid_placement_json() {
    run_case("invalid-placement-json");
}

/// Rejection case:
/// round 13 rejects when placement data holds no placements map.
#[test]
fn placement_data_missing_map() {
    run_case("placement-data-missing-map");
}

/// Rejection case:
/// round 13 rejects when a library manifest cannot be read.
#[test]
fn unreadable_library_manifest() {
    run_case("unreadable-library-manifest");
}

/// Direct case:
/// filesOfTheTwoSides over the base tree.
#[test]
fn two_sides_base() {
    run_case("two-sides-base");
}

/// Direct case:
/// dependencyLinesTheProgramKeeps over the base tree.
#[test]
fn dependency_lines_base() {
    run_case("dependency-lines-base");
}

/// Rejection case:
/// dependencyLinesTheProgramKeeps rejects when the program manifest is missing.
#[test]
fn dependency_lines_missing_manifest() {
    run_case("dependency-lines-missing-manifest");
}
