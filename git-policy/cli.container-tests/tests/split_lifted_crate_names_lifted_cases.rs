//! Captured TypeScript lifted libraries reading cases replayed against the Rust port.

use monochromatic_empty_home as _;

mod split_lifted_crate_names_fixture_support;

use split_lifted_crate_names_fixture_support::run_case;

/// Captured case:
/// lifted-libraries-array.
#[test]
fn split_lifted_crate_names_lifted_libraries_array() {
    run_case("lifted-libraries-array");
}

/// Captured case:
/// lifted-libraries-directory.
#[test]
fn split_lifted_crate_names_lifted_libraries_directory() {
    run_case("lifted-libraries-directory");
}

/// Captured case:
/// lifted-libraries-duplicate-keys.
#[test]
fn split_lifted_crate_names_lifted_libraries_duplicate_keys() {
    run_case("lifted-libraries-duplicate-keys");
}

/// Captured case:
/// lifted-libraries-empty-lifted.
#[test]
fn split_lifted_crate_names_lifted_libraries_empty_lifted() {
    run_case("lifted-libraries-empty-lifted");
}

/// Captured case:
/// lifted-libraries-good.
#[test]
fn split_lifted_crate_names_lifted_libraries_good() {
    run_case("lifted-libraries-good");
}

/// Captured case:
/// lifted-libraries-in-good.
#[test]
fn split_lifted_crate_names_lifted_libraries_in_good() {
    run_case("lifted-libraries-in-good");
}

/// Captured case:
/// lifted-libraries-in-invalid-json.
#[test]
fn split_lifted_crate_names_lifted_libraries_in_invalid_json() {
    run_case("lifted-libraries-in-invalid-json");
}

/// Captured case:
/// lifted-libraries-in-missing.
#[test]
fn split_lifted_crate_names_lifted_libraries_in_missing() {
    run_case("lifted-libraries-in-missing");
}

/// Captured case:
/// lifted-libraries-integer-keys-order.
#[test]
fn split_lifted_crate_names_lifted_libraries_integer_keys_order() {
    run_case("lifted-libraries-integer-keys-order");
}

/// Captured case:
/// lifted-libraries-invalid-json.
#[test]
fn split_lifted_crate_names_lifted_libraries_invalid_json() {
    run_case("lifted-libraries-invalid-json");
}

/// Captured case:
/// lifted-libraries-missing.
#[test]
fn split_lifted_crate_names_lifted_libraries_missing() {
    run_case("lifted-libraries-missing");
}

/// Captured case:
/// lifted-libraries-missing-folded.
#[test]
fn split_lifted_crate_names_lifted_libraries_missing_folded() {
    run_case("lifted-libraries-missing-folded");
}

/// Captured case:
/// lifted-libraries-missing-lifted.
#[test]
fn split_lifted_crate_names_lifted_libraries_missing_lifted() {
    run_case("lifted-libraries-missing-lifted");
}

/// Captured case:
/// lifted-libraries-not-object.
#[test]
fn split_lifted_crate_names_lifted_libraries_not_object() {
    run_case("lifted-libraries-not-object");
}

/// Captured case:
/// lifted-libraries-null.
#[test]
fn split_lifted_crate_names_lifted_libraries_null() {
    run_case("lifted-libraries-null");
}

/// Captured case:
/// lifted-libraries-object-values.
#[test]
fn split_lifted_crate_names_lifted_libraries_object_values() {
    run_case("lifted-libraries-object-values");
}

/// Captured case:
/// lifted-libraries-of-good.
#[test]
fn split_lifted_crate_names_lifted_libraries_of_good() {
    run_case("lifted-libraries-of-good");
}

/// Captured case:
/// lifted-libraries-of-invalid-json.
#[test]
fn split_lifted_crate_names_lifted_libraries_of_invalid_json() {
    run_case("lifted-libraries-of-invalid-json");
}

/// Captured case:
/// lifted-libraries-of-missing.
#[test]
fn split_lifted_crate_names_lifted_libraries_of_missing() {
    run_case("lifted-libraries-of-missing");
}

/// Captured case:
/// lifted-libraries-of-unreadable-file.
#[test]
fn split_lifted_crate_names_lifted_libraries_of_unreadable_file() {
    run_case("lifted-libraries-of-unreadable-file");
}

/// Captured case:
/// lifted-libraries-unreadable-file.
#[test]
fn split_lifted_crate_names_lifted_libraries_unreadable_file() {
    run_case("lifted-libraries-unreadable-file");
}
