//! What:
//!  Captured lifted package fall-short sentence cases replayed against the Rust port.
//! Why:
//!  Every sentence,
//!  joining rule and name limit keeps its own named test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // whyThePackageFallsShort cases from the committed corpus.
//! ```

use crate::support::run_case;

/// Captured case `why-all-hold`.
#[test]
fn split_package_contents_why_all_hold() {
    run_case("why-all-hold");
}

/// Captured case `why-readme-missing-only`.
#[test]
fn split_package_contents_why_readme_missing_only() {
    run_case("why-readme-missing-only");
}

/// Captured case `why-build-missing-only`.
#[test]
fn split_package_contents_why_build_missing_only() {
    run_case("why-build-missing-only");
}

/// Captured case `why-unpinned-one`.
#[test]
fn split_package_contents_why_unpinned_one() {
    run_case("why-unpinned-one");
}

/// Captured case `why-unpinned-many`.
#[test]
fn split_package_contents_why_unpinned_many() {
    run_case("why-unpinned-many");
}

/// Captured case `why-program-dependency-one`.
#[test]
fn split_package_contents_why_program_dependency_one() {
    run_case("why-program-dependency-one");
}

/// Captured case `why-program-dependency-many`.
#[test]
fn split_package_contents_why_program_dependency_many() {
    run_case("why-program-dependency-many");
}

/// Captured case `why-program-paths-two`.
#[test]
fn split_package_contents_why_program_paths_two() {
    run_case("why-program-paths-two");
}

/// Captured case `why-program-paths-three`.
#[test]
fn split_package_contents_why_program_paths_three() {
    run_case("why-program-paths-three");
}

/// Captured case `why-program-paths-four`.
#[test]
fn split_package_contents_why_program_paths_four() {
    run_case("why-program-paths-four");
}

/// Captured case `why-all-faults-in-order`.
#[test]
fn split_package_contents_why_all_faults_in_order() {
    run_case("why-all-faults-in-order");
}

/// Captured case `why-readme-and-build-missing`.
#[test]
fn split_package_contents_why_readme_and_build_missing() {
    run_case("why-readme-and-build-missing");
}
