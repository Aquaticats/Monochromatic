//! The gate proof API ported from `package/git-policy/cli/bin/native-gate-proof.ts`.
//!
//! What:
//!  Publishes the record reader,
//!  passed record shape,
//!  evidence directory decision,
//!  limit reader and limit comparison under one module path.
//! Why:
//!  The gate proof fixtures in `fixtures/gate-verdicts/proof` fix this behavior,
//!  and later gate and mutation modules call these names instead of the TypeScript.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { passingGateEvidence, containerLimitsOf, limitsAtLeast, readGateRecord, gatePassedRecord } from './native-gate-proof.ts';
//! ```

/// What:
///  Re-exports the evidence directory prefixes,
///  error type and acceptance query.
/// Why:
///  Callers of the proof ask for the first proving directory and handle its two rejection causes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { campaignPrefix, passingGateEvidence } from './native-gate-proof.ts';
/// ```
pub use crate::gate_proof_evidence::{
    CAMPAIGN_PREFIX,
    GateProofError,
    passing_gate_evidence,
};

/// What:
///  Re-exports the container limit type,
///  reader and comparison.
/// Why:
///  Callers read recorded limits and compare campaign limits through the proof module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { containerLimitsOf, limitsAtLeast } from './native-gate-proof.ts';
/// ```
pub use crate::gate_proof_limits::{
    ExecutionLimits,
    container_limits_of,
    limits_at_least,
};

/// What:
///  Re-exports the memory size error so callers can name a limits refusal.
/// Why:
///  `limits_at_least` returns the shared mutation engine error when a campaign bound cannot be parsed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CargoMutantsToolingError } from './container-limits.ts';
/// ```
pub use monochromatic_mutation_test_cli_cargo_mutants::container_options_errors::CargoMutantsToolingError;

/// What:
///  Re-exports the record type,
///  reader and passed record builder.
/// Why:
///  Gate evidence readers and writers share the one record shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { gatePassedRecord, readGateRecord } from './native-gate-proof.ts';
/// ```
pub use crate::gate_proof_records::{
    GatePassedRecord,
    GateRecord,
    gate_passed_record,
    parse_gate_record,
    read_gate_record,
};

/// What:
///  Declares the sidecar controls for the gate proof fixtures and branch guards.
/// Why:
///  Unit tests live in a sidecar file beside this module,
///  as the repository requires.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // gate_proof_tests.ts, run by the test runner only
/// ```
#[cfg(test)]
#[path = "gate_proof_tests.rs"]
mod tests;
