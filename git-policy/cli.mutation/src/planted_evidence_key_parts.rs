//! Campaign key parts from controls,
//! runner identity and normalized limits.
//!
//! What:
//!  Returns the controls digest,
//!  harness identity,
//!  memory in bytes and process bound as ordered texts.
//! Why:
//!  A resume under changed controls,
//!  runner or limits belongs in another evidence directory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls-key-parts.ts: campaignKeyParts
//! ```

/// Import the controls key type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ControlsKey = { sha256: string; names: readonly string[] }
/// ```
use crate::planted_evidence_record::ControlsKey;
/// Import the shared execution limits type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExecutionLimits = { memory: string; pidsLimit: number }
/// ```
use git_policy_cli_container_tests::gate_proof::ExecutionLimits;
/// Import the shared tooling error so the Rust error keeps the same name and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// CargoMutantsToolingError
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_errors::CargoMutantsToolingError;
/// Import the shared memory size conversion and its error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { memoryBytes } from './container-limits.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::memory_bytes;

/// Build the fixed-order key parts of one campaign.
///
/// What:
///  Converts the memory limit to bytes and renders the four parts as strings.
/// Why:
///  `2g` and `2048m` are one condition while a different runner or control table changes the key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// campaignKeyParts({ controls, harness, limits }): readonly string[]
/// ```
pub fn campaign_key_parts(
    controls: &ControlsKey,
    harness: &str,
    limits: &ExecutionLimits,
) -> Result<Vec<String>, CargoMutantsToolingError> {
    let bytes: u64 = memory_bytes(limits.memory.as_str())?;
    return Ok(vec![
        controls.sha256.clone(),
        harness.to_string(),
        bytes.to_string(),
        limits.pids_limit.to_string(),
    ]);
}
