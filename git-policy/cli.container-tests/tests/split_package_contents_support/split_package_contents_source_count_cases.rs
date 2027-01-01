//! What:
//!  Captured package source count cases replayed against the Rust port.
//! Why:
//!  Missing,
//!  file,
//!  empty,
//!  nested and unreadable folder shapes keep their own named tests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // packageSourceCountOf cases from the committed corpus.
//! ```

use crate::support::run_case;

/// Captured case `source-count-missing-folder`.
#[test]
fn split_package_contents_source_count_missing_folder() {
    run_case("source-count-missing-folder");
}

/// Captured case `source-count-folder-is-file`.
#[test]
fn split_package_contents_source_count_folder_is_file() {
    run_case("source-count-folder-is-file");
}

/// Captured case `source-count-folder-without-rust`.
#[test]
fn split_package_contents_source_count_folder_without_rust() {
    run_case("source-count-folder-without-rust");
}

/// Captured case `source-count-rust-sources`.
#[test]
fn split_package_contents_source_count_rust_sources() {
    run_case("source-count-rust-sources");
}

/// Captured case `source-count-unreadable-folder`.
#[test]
fn split_package_contents_source_count_unreadable_folder() {
    run_case("source-count-unreadable-folder");
}
