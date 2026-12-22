//! What:
//!  The published-name,
//!  module-path and lifted-library reference cases.
//! Why:
//!  These pin the exports and refusals the round eight reader stands on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import * as published from './the-crate-split-rounds-left-published-names.ts';
//! ```

/// Import the reference case runner.
use super::split_printed_manifest_names_runner::run_case;

/// Captured case:
/// moduleRootOf finds the folder of the shallowest lib.rs.
#[test]
fn module_root_with_lib() {
    run_case("module-root-with-lib");
}

/// Captured case:
/// moduleRootOf answers the source root when the tree holds no lib.rs.
#[test]
fn module_root_without_lib() {
    run_case("module-root-without-lib");
}

/// Captured case:
/// moduleNamesOf names the modules between the library root and the file item.
#[test]
fn module_names_of_shared_file() {
    run_case("module-names-of-shared-file");
}

/// Captured case:
/// moduleNamesOf leaves the index file name off.
#[test]
fn module_names_of_index_file() {
    run_case("module-names-of-index-file");
}

/// Captured case:
/// modulePathOf writes the module names joined by ::.
#[test]
fn module_path_of_shared_file() {
    run_case("module-path-of-shared-file");
}

/// Captured case:
/// modulePathOf answers crate for a file at the module root.
#[test]
fn module_path_of_root_file() {
    run_case("module-path-of-root-file");
}

/// Captured case:
/// publishedKeyOf writes the list entry a function of one file would take.
#[test]
fn published_key_of_shared_name() {
    run_case("published-key-of-shared-name");
}

/// Captured case:
/// publishedNamesOf reads the trimmed entry lines of the list.
#[test]
fn published_names_of_base() {
    run_case("published-names-of-base");
}

/// Captured case:
/// publishedNamesOf answers a refusal when no list stands in the guard folder.
#[test]
fn published_names_of_list_missing() {
    run_case("published-names-of-list-missing");
}

/// Captured case:
/// publishedNamesOf answers a refusal when the list cannot be read.
#[test]
fn published_names_of_list_unreadable() {
    run_case("published-names-of-list-unreadable");
}

/// Captured case:
/// librariesOf answers the files the placement gives a lifted library.
#[test]
fn libraries_of_base_paths() {
    run_case("libraries-of-base-paths");
}

/// Captured case:
/// librariesOf answers the lifted list refusal when the lifts file is absent.
#[test]
fn libraries_of_lifts_missing() {
    run_case("libraries-of-lifts-missing");
}
