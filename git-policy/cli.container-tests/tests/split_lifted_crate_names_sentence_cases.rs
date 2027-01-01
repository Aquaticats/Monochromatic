//! Captured TypeScript lift sentence cases replayed against the Rust port.

use monochromatic_empty_home as _;

mod split_lifted_crate_names_fixture_support;

use split_lifted_crate_names_fixture_support::run_case;

/// Captured case:
/// sentence-every-library-all-lifted-none-standing.
#[test]
fn split_lifted_crate_names_every_library_all_lifted_none_standing() {
    run_case("sentence-every-library-all-lifted-none-standing");
}

/// Captured case:
/// sentence-every-library-all-lifted-some-standing.
#[test]
fn split_lifted_crate_names_every_library_all_lifted_some_standing() {
    run_case("sentence-every-library-all-lifted-some-standing");
}

/// Captured case:
/// sentence-every-library-empty.
#[test]
fn split_lifted_crate_names_every_library_empty() {
    run_case("sentence-every-library-empty");
}

/// Captured case:
/// sentence-every-library-one-not-lifted.
#[test]
fn split_lifted_crate_names_every_library_one_not_lifted() {
    run_case("sentence-every-library-one-not-lifted");
}

/// Captured case:
/// sentence-every-library-two-not-lifted.
#[test]
fn split_lifted_crate_names_every_library_two_not_lifted() {
    run_case("sentence-every-library-two-not-lifted");
}

/// Captured case:
/// sentence-one-library-lifted.
#[test]
fn split_lifted_crate_names_one_library_lifted() {
    run_case("sentence-one-library-lifted");
}

/// Captured case:
/// sentence-one-library-lifted-keeps-standing-count.
#[test]
fn split_lifted_crate_names_one_library_lifted_keeps_standing_count() {
    run_case("sentence-one-library-lifted-keeps-standing-count");
}

/// Captured case:
/// sentence-one-library-not-lifted.
#[test]
fn split_lifted_crate_names_one_library_not_lifted() {
    run_case("sentence-one-library-not-lifted");
}

/// Captured case:
/// sentence-one-library-not-lifted-no-reasons.
#[test]
fn split_lifted_crate_names_one_library_not_lifted_no_reasons() {
    run_case("sentence-one-library-not-lifted-no-reasons");
}
