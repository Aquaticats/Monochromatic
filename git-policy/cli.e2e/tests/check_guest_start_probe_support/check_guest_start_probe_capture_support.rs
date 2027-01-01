//! Loading of the committed reference cases and sample fixtures.

use crate::support::ReferenceCase;

/// The committed cases capture.
const CASES_JSON: &str = include_str!("../../fixtures/guest-start-probe/cases.json");

/// The fixed sample Rust source materialized into the snapshot tree.
pub const SAMPLE_RUST_FIXTURE: &str =
    include_str!("../../fixtures/guest-start-probe/sample_library.rs.fixture");

/// The fixed sample manifest materialized into the snapshot tree.
pub const SAMPLE_MANIFEST_FIXTURE: &str =
    include_str!("../../fixtures/guest-start-probe/Cargo.toml.fixture");

/// Read the typed reference cases.
pub fn read_cases() -> Vec<ReferenceCase> {
    return serde_json::from_str(CASES_JSON).expect("reference cases parse");
}
