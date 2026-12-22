//! Git wrapper release checks,
//! test images and gate evidence.
//!
//! Uses the same process supervisor as the Git wrapper to run verification commands.
//! See the accepted comparison and removal protocol in
//! `doc/planning/git-policy-cli-typescript-to-rust.md`.

/// Shared records and refusal errors of the sidecar lock check.
pub mod sidecar_locks_types;

/// Locale and code-unit string comparisons used by package and version sorting.
pub mod sidecar_locks_collation;

/// Cargo metadata package reading,
/// tree label reading and stale comparison.
pub mod sidecar_locks_packages;

/// Cargo query arguments,
/// refusal line selection and resolution reading.
pub mod sidecar_locks_cargo;

/// Lexical path resolution,
/// sibling sidecar discovery and manifest checks.
pub mod sidecar_locks_traversal;

/// Sidecar problem discovery,
/// repair task naming and diagnostic report lines.
pub mod sidecar_locks_problems;
