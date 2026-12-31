//! Captured TypeScript lifted package naming cases replayed against the Rust port.

use monochromatic_empty_home as _;

mod split_lifted_crate_names_fixture_support;

use split_lifted_crate_names_fixture_support::run_case;

/// Captured case:
/// names-crate-name-of-a-library.
#[test]
fn split_lifted_crate_names_crate_name_of_a_library() {
    run_case("names-crate-name-of-a-library");
}

/// Captured case:
/// names-crate-path-of-a-library.
#[test]
fn split_lifted_crate_names_crate_path_of_a_library() {
    run_case("names-crate-path-of-a-library");
}

/// Captured case:
/// names-empty-library.
#[test]
fn split_lifted_crate_names_empty_library() {
    run_case("names-empty-library");
}

/// Captured case:
/// names-manifest-path-joins-dot-segments.
#[test]
fn split_lifted_crate_names_manifest_path_joins_dot_segments() {
    run_case("names-manifest-path-joins-dot-segments");
}

/// Captured case:
/// names-manifest-path-of-a-library.
#[test]
fn split_lifted_crate_names_manifest_path_of_a_library() {
    run_case("names-manifest-path-of-a-library");
}

/// Captured case:
/// names-package-folder-of-a-library.
#[test]
fn split_lifted_crate_names_package_folder_of_a_library() {
    run_case("names-package-folder-of-a-library");
}

/// Captured case:
/// names-paths-join-dot-segments.
#[test]
fn split_lifted_crate_names_paths_join_dot_segments() {
    run_case("names-paths-join-dot-segments");
}
