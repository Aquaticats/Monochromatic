//! What:
//!  Replay the committed mutation process identity fixtures against the Rust modules.
//! Why:
//!  Every captured accepted and rejected input from the TypeScript source is a durable oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

use monochromatic_empty_home as _;

/// Replay of the claim liveness corpus.
#[path = "claim_identity_fixture_cases/claim_liveness.rs"]
mod claim_liveness;
/// Replay of the claim record corpus.
#[path = "claim_identity_fixture_cases/claim_record.rs"]
mod claim_record;
/// Shared outcome comparison and JSON value helpers.
#[path = "claim_identity_fixture_cases/comparison.rs"]
mod comparison;
/// Replay of the foreign process scan corpus.
#[path = "claim_identity_fixture_cases/foreign_process_scan.rs"]
mod foreign_process_scan;
/// Replay of the process identity corpus.
#[path = "claim_identity_fixture_cases/process_identity.rs"]
mod process_identity;
/// Replay of the process limits corpus.
#[path = "claim_identity_fixture_cases/process_limits.rs"]
mod process_limits;
/// Shared fixture reading,
///  materialization and token expansion helpers.
#[path = "claim_identity_fixture_cases/support.rs"]
mod support;
