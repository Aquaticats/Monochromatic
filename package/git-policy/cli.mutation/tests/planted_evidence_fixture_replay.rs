//! Replay the captured planted-evidence fixtures against the Rust port.
//!
//! What:
//!  Loads each committed case file,
//!  runs the ported reader or writer on its materialized input and compares the normalized answer.
//! Why:
//!  The captured TypeScript behavior is the durable oracle for the port.

use monochromatic_empty_home as _;

#[path = "planted_evidence_test_support/planted_evidence_test_support.rs"]
mod planted_evidence_support;

#[path = "planted_evidence_cases/planted_evidence_outcome_cases.rs"]
mod planted_evidence_outcome_cases;

#[path = "planted_evidence_cases/planted_evidence_key_parts_cases.rs"]
mod planted_evidence_key_parts_cases;

#[path = "planted_evidence_cases/planted_evidence_record_cases.rs"]
mod planted_evidence_record_cases;

#[path = "planted_evidence_cases/planted_evidence_manifest_cases.rs"]
mod planted_evidence_manifest_cases;

#[path = "planted_evidence_cases/planted_evidence_proof_cases.rs"]
mod planted_evidence_proof_cases;

#[path = "planted_evidence_cases/planted_evidence_obligation_cases.rs"]
mod planted_evidence_obligation_cases;

#[path = "planted_evidence_cases/planted_evidence_ensure_cases.rs"]
mod planted_evidence_ensure_cases;

#[path = "planted_evidence_cases/planted_evidence_ensure_concurrent_cases.rs"]
mod planted_evidence_ensure_concurrent_cases;
