//! Git wrapper release checks,
//! test images and gate evidence.
//!
//! Uses the same process supervisor as the Git wrapper to run verification commands.
//! See the accepted comparison and removal protocol in `doc/planning/git-policy-cli-typescript-to-rust.md`.

/// The accepted gate proof record validation,
/// evidence decision and limit comparison.
pub mod gate_proof;

/// Memory size validation and byte conversion used by gate limit comparison.
pub(crate) mod gate_proof_memory_size;

/// Container limit extraction and comparison for gate proof records.
pub(crate) mod gate_proof_limits;

/// Gate evidence JSON record reading and passed record shape.
pub(crate) mod gate_proof_records;

/// Gate evidence directory listing and accepted evidence decision.
pub(crate) mod gate_proof_evidence;
