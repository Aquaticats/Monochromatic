//! What:
//!  The manifest inputs of the round-five lifted-library manifest controls.
//! Why:
//!  Each captured TypeScript case keeps its own named Rust test over the manifest reader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-round-five-reads-a-lifted-librarys-manifest.unit.test.ts
//! ```

use crate::support;

/// Captured case `round_five_manifest_own_name`.
#[test]
fn round_five_manifest_own_name() {
    support::check_manifest_case("round_five_manifest_own_name");
}

/// Captured case `round_five_manifest_renamed`.
#[test]
fn round_five_manifest_renamed() {
    support::check_manifest_case("round_five_manifest_renamed");
}

/// Captured case `round_five_manifest_workspace`.
#[test]
fn round_five_manifest_workspace() {
    support::check_manifest_case("round_five_manifest_workspace");
}

/// Captured case `round_five_manifest_dev`.
#[test]
fn round_five_manifest_dev() {
    support::check_manifest_case("round_five_manifest_dev");
}

/// Captured case `round_five_manifest_below`.
#[test]
fn round_five_manifest_below() {
    support::check_manifest_case("round_five_manifest_below");
}

/// Captured case `round_five_manifest_above`.
#[test]
fn round_five_manifest_above() {
    support::check_manifest_case("round_five_manifest_above");
}

/// Captured case `round_five_manifest_fuzz`.
#[test]
fn round_five_manifest_fuzz() {
    support::check_manifest_case("round_five_manifest_fuzz");
}

/// Captured case `round_five_manifest_absent` represented by empty text.
#[test]
fn round_five_manifest_absent() {
    support::check_manifest_case("round_five_manifest_absent");
}

/// Captured case `round_five_manifest_extern`.
#[test]
fn round_five_manifest_extern() {
    support::check_manifest_case("round_five_manifest_extern");
}

/// Captured case `round_five_manifest_alias`.
#[test]
fn round_five_manifest_alias() {
    support::check_manifest_case("round_five_manifest_alias");
}

/// Captured case `round_five_manifest_bare_use`.
#[test]
fn round_five_manifest_bare_use() {
    support::check_manifest_case("round_five_manifest_bare_use");
}

/// Captured case `round_five_manifest_renamed_file`.
#[test]
fn round_five_manifest_renamed_file() {
    support::check_manifest_case("round_five_manifest_renamed_file");
}

/// Captured case `round_five_manifest_spans_lines`.
#[test]
fn round_five_manifest_spans_lines() {
    support::check_manifest_case("round_five_manifest_spans_lines");
}

/// Captured case `round_five_manifest_shared_spans_lines`.
#[test]
fn round_five_manifest_shared_spans_lines() {
    support::check_manifest_case("round_five_manifest_shared_spans_lines");
}

/// Captured case `round_five_manifest_closes_on_its_line`.
#[test]
fn round_five_manifest_closes_on_its_line() {
    support::check_manifest_case("round_five_manifest_closes_on_its_line");
}
