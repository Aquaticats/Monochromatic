//! Captured TypeScript standing lifted package allow-list cases replayed against the Rust port.

use monochromatic_empty_home as _;

mod split_lifted_crate_names_fixture_support;

use split_lifted_crate_names_fixture_support::run_case;

/// Captured case:
/// standing-array-list.
#[test]
fn split_lifted_crate_names_standing_array_list() {
    run_case("standing-array-list");
}

/// Captured case:
/// standing-directory-list.
#[test]
fn split_lifted_crate_names_standing_directory_list() {
    run_case("standing-directory-list");
}

/// Captured case:
/// standing-empty-list.
#[test]
fn split_lifted_crate_names_standing_empty_list() {
    run_case("standing-empty-list");
}

/// Captured case:
/// standing-invalid-json.
#[test]
fn split_lifted_crate_names_standing_invalid_json() {
    run_case("standing-invalid-json");
}

/// Captured case:
/// standing-list-without-folded.
#[test]
fn split_lifted_crate_names_standing_list_without_folded() {
    run_case("standing-list-without-folded");
}

/// Captured case:
/// standing-missing-list.
#[test]
fn split_lifted_crate_names_standing_missing_list() {
    run_case("standing-missing-list");
}

/// Captured case:
/// standing-no-package.
#[test]
fn split_lifted_crate_names_standing_no_package() {
    run_case("standing-no-package");
}

/// Captured case:
/// standing-packages-in-lift-order.
#[test]
fn split_lifted_crate_names_standing_packages_in_lift_order() {
    run_case("standing-packages-in-lift-order");
}

/// Captured case:
/// standing-unreadable-manifest.
#[test]
fn split_lifted_crate_names_standing_unreadable_manifest() {
    run_case("standing-unreadable-manifest");
}
