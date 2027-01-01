//! What:
//!  Captured lifted package fact cases replayed against the Rust port.
//! Why:
//!  Each page,
//!  task file,
//!  dependency and program path branch keeps its own named test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // whatALiftedPackageHolds cases from the committed corpus.
//! ```

use crate::support::run_case;

/// Captured case `facts-holds-all`.
#[test]
fn split_package_contents_facts_holds_all() {
    run_case("facts-holds-all");
}

/// Captured case `facts-manifest-stays-false`.
#[test]
fn split_package_contents_facts_manifest_stays_false() {
    run_case("facts-manifest-stays-false");
}

/// Captured case `facts-no-readme`.
#[test]
fn split_package_contents_facts_no_readme() {
    run_case("facts-no-readme");
}

/// Captured case `facts-readme-is-directory`.
#[test]
fn split_package_contents_facts_readme_is_directory() {
    run_case("facts-readme-is-directory");
}

/// Captured case `facts-no-build`.
#[test]
fn split_package_contents_facts_no_build() {
    run_case("facts-no-build");
}

/// Captured case `facts-build-is-directory`.
#[test]
fn split_package_contents_facts_build_is_directory() {
    run_case("facts-build-is-directory");
}

/// Captured case `facts-no-package-folder`.
#[test]
fn split_package_contents_facts_no_package_folder() {
    run_case("facts-no-package-folder");
}

/// Captured case `facts-names-sibling-in-code-unpinned`.
#[test]
fn split_package_contents_facts_names_sibling_in_code_unpinned() {
    run_case("facts-names-sibling-in-code-unpinned");
}

/// Captured case `facts-names-sibling-in-comment-ignored`.
#[test]
fn split_package_contents_facts_names_sibling_in_comment_ignored() {
    run_case("facts-names-sibling-in-comment-ignored");
}

/// Captured case `facts-names-sibling-in-literal-ignored`.
#[test]
fn split_package_contents_facts_names_sibling_in_literal_ignored() {
    run_case("facts-names-sibling-in-literal-ignored");
}

/// Captured case `facts-unpinned-missing-path`.
#[test]
fn split_package_contents_facts_unpinned_missing_path() {
    run_case("facts-unpinned-missing-path");
}

/// Captured case `facts-unpinned-missing-pin`.
#[test]
fn split_package_contents_facts_unpinned_missing_pin() {
    run_case("facts-unpinned-missing-pin");
}

/// Captured case `facts-unpinned-version-without-equals`.
#[test]
fn split_package_contents_facts_unpinned_version_without_equals() {
    run_case("facts-unpinned-version-without-equals");
}

/// Captured case `facts-pinned-path-ok`.
#[test]
fn split_package_contents_facts_pinned_path_ok() {
    run_case("facts-pinned-path-ok");
}

/// Captured case `facts-pinned-alias-ok`.
#[test]
fn split_package_contents_facts_pinned_alias_ok() {
    run_case("facts-pinned-alias-ok");
}

/// Captured case `facts-workspace-dependency-unpinned`.
#[test]
fn split_package_contents_facts_workspace_dependency_unpinned() {
    run_case("facts-workspace-dependency-unpinned");
}

/// Captured case `facts-multiple-unpinned-order`.
#[test]
fn split_package_contents_facts_multiple_unpinned_order() {
    run_case("facts-multiple-unpinned-order");
}

/// Captured case `facts-own-crate-path-ignored`.
#[test]
fn split_package_contents_facts_own_crate_path_ignored() {
    run_case("facts-own-crate-path-ignored");
}

/// Captured case `facts-program-dependency-direct`.
#[test]
fn split_package_contents_facts_program_dependency_direct() {
    run_case("facts-program-dependency-direct");
}

/// Captured case `facts-program-dependency-folded-renamed`.
#[test]
fn split_package_contents_facts_program_dependency_folded_renamed() {
    run_case("facts-program-dependency-folded-renamed");
}

/// Captured case `facts-program-dependency-other-not-listed`.
#[test]
fn split_package_contents_facts_program_dependency_other_not_listed() {
    run_case("facts-program-dependency-other-not-listed");
}

/// Captured case `facts-program-dependency-malformed-manifest`.
#[test]
fn split_package_contents_facts_program_dependency_malformed_manifest() {
    run_case("facts-program-dependency-malformed-manifest");
}

/// Captured case `facts-program-paths-found`.
#[test]
fn split_package_contents_facts_program_paths_found() {
    run_case("facts-program-paths-found");
}

/// Captured case `facts-program-paths-crate-path-absent`.
#[test]
fn split_package_contents_facts_program_paths_crate_path_absent() {
    run_case("facts-program-paths-crate-path-absent");
}

/// Captured case `facts-program-paths-multiple-order`.
#[test]
fn split_package_contents_facts_program_paths_multiple_order() {
    run_case("facts-program-paths-multiple-order");
}

/// Captured case `facts-program-paths-substring-boundary`.
#[test]
fn split_package_contents_facts_program_paths_substring_boundary() {
    run_case("facts-program-paths-substring-boundary");
}

/// Captured case `facts-all-faults-combined`.
#[test]
fn split_package_contents_facts_all_faults_combined() {
    run_case("facts-all-faults-combined");
}
