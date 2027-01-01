//! Captured TypeScript module layout cases replayed against the Rust port.

use monochromatic_empty_home as _;

mod source_layout_corpus_support;

use source_layout_corpus_support::run_case;

/// Captured case:
/// module-basic-found.
#[test]
fn source_layout_module_basic_found() {
    run_case("module-basic-found");
}

/// Captured case:
/// module-missing-refused.
#[test]
fn source_layout_module_missing_refused() {
    run_case("module-missing-refused");
}

/// Captured case:
/// module-path-attribute-found.
#[test]
fn source_layout_module_path_attribute_found() {
    run_case("module-path-attribute-found");
}

/// Captured case:
/// module-two-boxes-found.
#[test]
fn source_layout_module_two_boxes_found() {
    run_case("module-two-boxes-found");
}

/// Captured case:
/// module-two-declarers-refused.
#[test]
fn source_layout_module_two_declarers_refused() {
    run_case("module-two-declarers-refused");
}

/// Captured case:
/// module-unlisted-refused.
#[test]
fn source_layout_module_unlisted_refused() {
    run_case("module-unlisted-refused");
}
