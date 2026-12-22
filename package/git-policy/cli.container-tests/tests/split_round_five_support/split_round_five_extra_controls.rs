//! What:
//!  Round five extra branch and rejection controls.
//! Why:
//!  Every captured case keeps a Rust test of its own over the durable oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // run_case(caseName);
//! ```

/// Import the reference case runner.
use super::split_round_five_runner::run_case;

/// Extra control `round-five-extra-first-few-ellipsis`.
#[test]
fn round_five_extra_first_few_ellipsis() {
    run_case("round-five-extra-first-few-ellipsis");
}

/// Extra control `round-five-extra-manifest-only-no-source`.
#[test]
fn round_five_extra_manifest_only_no_source() {
    run_case("round-five-extra-manifest-only-no-source");
}

/// Extra control `round-five-extra-rejection-invalid-placement-json`.
#[test]
fn round_five_extra_rejection_invalid_placement_json() {
    run_case("round-five-extra-rejection-invalid-placement-json");
}

/// Extra control `round-five-extra-rejection-missing-placement-data`.
#[test]
fn round_five_extra_rejection_missing_placement_data() {
    run_case("round-five-extra-rejection-missing-placement-data");
}

/// Extra control `round-five-extra-rejection-unreadable-manifest`.
#[test]
fn round_five_extra_rejection_unreadable_manifest() {
    run_case("round-five-extra-rejection-unreadable-manifest");
}

/// Extra control `round-five-extra-rejection-unreadable-source`.
#[test]
fn round_five_extra_rejection_unreadable_source() {
    run_case("round-five-extra-rejection-unreadable-source");
}
