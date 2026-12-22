//! What:
//!  Lifted library source captured cases,
//!  including rejection paths.
//! Why:
//!  The new split_placement_inputs-based reader must match lift order,
//!  package standing,
//!  uses filtering and file read refusals.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-sources-of-the-lifted-libraries.ts
//! ```

/// Import the reference case runner.
use super::split_library_source_rounds_runner::run_case;

/// Captured case:
/// two libraries keep lift order and their files,
/// sources and texts are sorted within each.
#[test]
fn two_libraries_keep_lift_order_and_sorted_files() {
    run_case("lifted-sources-two-libraries-ordered");
}

/// Captured case:
/// a missing package folder answers one empty library record.
#[test]
fn missing_package_folder_answers_one_empty_record() {
    run_case("lifted-sources-no-package-folder");
}

/// Captured case:
/// a manifest with no [package] answers an empty record.
#[test]
fn manifest_without_package_declaration_answers_empty_record() {
    run_case("lifted-sources-manifest-declares-no-package");
}

/// Captured case:
/// a missing decision answers no libraries.
#[test]
fn missing_decision_answers_no_libraries() {
    run_case("lifted-sources-decision-missing");
}

/// Captured case:
/// invalid decision JSON answers no libraries rather than a refusal.
#[test]
fn invalid_decision_json_answers_no_libraries() {
    run_case("lifted-sources-decision-invalid-json");
}

/// Captured case:
/// a uses symlink is not listed and never descended.
#[test]
fn uses_symlink_is_not_listed_or_descended() {
    run_case("lifted-sources-uses-symlink-not-listed");
}

/// Captured rejection:
/// an unreadable manifest is refused with its path and code.
#[test]
fn unreadable_manifest_is_refused_with_path_and_code() {
    run_case("lifted-sources-unreadable-manifest");
}

/// Captured rejection:
/// an unreadable source is refused with its path and code.
#[test]
fn unreadable_source_is_refused_with_path_and_code() {
    run_case("lifted-sources-unreadable-source");
}
