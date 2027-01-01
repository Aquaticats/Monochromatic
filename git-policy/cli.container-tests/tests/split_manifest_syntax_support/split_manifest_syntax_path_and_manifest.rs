//! What:
//!  Captured manifest dependency lines,
//!  package names,
//!  path dependency facts and materialized fixtures.
//! Why:
//!  The full manifest grammar and its file inputs are checked against the deterministic corpus.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // dependencyLinesIn, packageNameOf, pathDependencyOf
//! ```

use crate::support;

/// Every captured `dependencyLinesIn` case.
#[test]
fn dependency_lines_vectors_match_capture() {
    support::check_all_dependency_lines();
}

/// Every captured `packageNameOf` case.
#[test]
fn package_name_vectors_match_capture() {
    support::check_all_package_names();
}

/// Every captured `pathDependencyOf` case.
#[test]
fn path_dependency_vectors_match_capture() {
    support::check_all_path_dependencies();
}

/// Captured manifest fixtures materialize without byte changes in a disposable folder.
#[test]
fn manifest_fixtures_materialize_in_a_disposable_folder() {
    support::check_manifest_fixtures_materialize();
}
