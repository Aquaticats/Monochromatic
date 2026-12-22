//! What:
//!  Shared fixture materialization,
//!  outcome normalization and index checks for the split sidecar positions
//!  corpus.
//! Why:
//!  Every case replays one committed tree against the Rust sidecar,
//!  old-index and round-seven readings and compares exact envelopes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // mod split_sidecar_positions_support;
//! ```

/// The committed fixture tree materializer.
mod split_sidecar_positions_fixture_tree;

/// Outcome envelopes and normalization.
mod split_sidecar_positions_envelopes;

/// The sidecar leftover operation over a materialized tree.
mod split_sidecar_positions_leftovers_operation;

/// Operation dispatch and comparison.
mod split_sidecar_positions_outcomes;

/// Fixture index integrity checks.
mod split_sidecar_positions_index;

/// Replay one committed case against the Rust reading.
pub use self::split_sidecar_positions_outcomes::run_case;

/// Check the fixture index against the committed files.
pub use self::split_sidecar_positions_index::fixture_index_digests_and_counts_match_the_committed_files;
