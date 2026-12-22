//! Validating campaign obligations against records and unit state.
//!
//! What:
//!  Looks up proof twice around a unit inspection and validates both campaign and pass-one directories.
//! Why:
//!  A record published just before a unit ended must still validate,
//!  while a lost or ended obligation must fail.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls-obligation.ts: validatePlanted, earlierPassOwes
//! ```

use std::io::Write;
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_path::join_path;
use crate::planted_evidence_manifest::{
    Manifested,
    PASS_ONE_DIRECTORY_NAME,
    PlantedObligation,
    StartEvidence,
    manifested_into,
    start_evidence_of,
};
use crate::planted_evidence_proof::passing_planted_controls_into;
use crate::planted_evidence_unit_state::is_invocation_running;
use crate::planted_evidence_error::PlantedEvidenceError;
use crate::planted_evidence_obligation::Validation;

/// Look for a record that proves one obligation.
///
/// What:
///  Queries the proof lookup with the obligation's image,
///  limits,
///  controls key and harness.
/// Why:
///  An obligation is proved against the exact conditions it deferred under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// proofOf({ obligation, evidenceRoot, evidencePrefix })
/// ```
fn proof_of(
    obligation: &PlantedObligation,
    evidence_root: &str,
    evidence_prefix: &str,
    stdout: &mut dyn Write,
) -> Result<Vec<String>, PlantedEvidenceError> {
    return passing_planted_controls_into(
        evidence_root,
        evidence_prefix,
        obligation.image.as_str(),
        &obligation.limits,
        &obligation.controls,
        obligation.harness.as_str(),
        stdout,
    );
}

/// Look up one obligation against records and the unit's current state.
///
/// What:
///  Checks for proof,
///  then whether the exact invocation still runs,
///  then checks for proof once more.
/// Why:
///  A record published just before the unit ended must still validate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lookUp({ obligation, directory, evidenceRoot, evidencePrefix, inspect })
/// ```
fn look_up(
    obligation: &PlantedObligation,
    directory: &str,
    evidence_root: &str,
    evidence_prefix: &str,
    inspect: &mut dyn FnMut(&str) -> Result<UnitState, PlantedEvidenceError>,
    stdout: &mut dyn Write,
) -> Result<Validation, PlantedEvidenceError> {
    let found: Vec<String> = proof_of(obligation, evidence_root, evidence_prefix, stdout)?;
    if !found.is_empty() {
        return Ok(Validation::Validated {
            directory: directory.to_string(),
            obligation: obligation.clone(),
            record: found[0].clone(),
        });
    }
    let state: UnitState = inspect(obligation.unit.as_str())?;
    if is_invocation_running(&state, obligation.invocation.as_str()) {
        return Ok(Validation::Pending {
            directory: directory.to_string(),
            obligation: obligation.clone(),
        });
    }
    let late: Vec<String> = proof_of(obligation, evidence_root, evidence_prefix, stdout)?;
    if late.is_empty() {
        return Ok(Validation::Unvalidated {
            directory: directory.to_string(),
            obligation: obligation.clone(),
        });
    }
    return Ok(Validation::Validated {
        directory: directory.to_string(),
        obligation: obligation.clone(),
        record: late[0].clone(),
    });
}

/// Validate one directory's manifest obligations.
///
/// What:
///  Returns an invalid entry for an unusable manifest,
///  no entries for a directory that deferred nothing or has not run,
///  or one entry per obligation.
/// Why:
///  A missing manifest beside evidence of a run must not look like no obligation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// validateDirectory({ directory, evidenceRoot, evidencePrefix, inspect })
/// ```
pub fn validate_directory_into(
    directory: &str,
    evidence_root: &str,
    evidence_prefix: &str,
    inspect: &mut dyn FnMut(&str) -> Result<UnitState, PlantedEvidenceError>,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<Vec<Validation>, PlantedEvidenceError> {
    let read: Manifested = manifested_into(directory, stderr)?;
    match read {
        Manifested::Invalid { reason } => {
            return Ok(vec![Validation::Invalid {
                directory: directory.to_string(),
                reason,
            }]);
        }
        Manifested::Absent => {
            let started: StartEvidence = start_evidence_of(directory)?;
            match started {
                StartEvidence::Started => {
                    return Ok(vec![Validation::Invalid {
                        directory: directory.to_string(),
                        reason: format!(
                            "{directory} holds a campaign that started a container (container-started.json) or finished (exit.json) or scored mutants but no manifest, so what it deferred cannot be known"
                        ),
                    }]);
                }
                StartEvidence::Unknown => {
                    return Ok(vec![Validation::Invalid {
                        directory: directory.to_string(),
                        reason: format!(
                            "{directory} holds an attempt and no manifest, and no attempt record shows that its runner wrote the started marker (container-started.json) before every start (attempt-protocol.json); a run of an older runner killed before it scored anything looks the same, so whether it deferred anything cannot be known"
                        ),
                    }]);
                }
                StartEvidence::NotStarted => return Ok(Vec::new()),
            }
        }
        Manifested::Obligations { list } => {
            let mut entries: Vec<Validation> = Vec::new();
            for obligation in list.iter() {
                entries.push(look_up(
                    obligation,
                    directory,
                    evidence_root,
                    evidence_prefix,
                    inspect,
                    stdout,
                )?);
            }
            return Ok(entries);
        }
    }
}

/// Validate the obligations of one campaign and its pass-one directory.
///
/// What:
///  Validates both directories in order and writes diagnostics to chosen sinks.
/// Why:
///  Fixtures and production share one validation implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// validatePlanted({ evidence, evidenceRoot, evidencePrefix, inspect })
/// ```
pub fn validate_planted_into(
    evidence: &str,
    evidence_root: &str,
    evidence_prefix: &str,
    inspect: &mut dyn FnMut(&str) -> Result<UnitState, PlantedEvidenceError>,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<Vec<Validation>, PlantedEvidenceError> {
    let pass_one_directory: String = join_path(evidence, PASS_ONE_DIRECTORY_NAME);
    let directories: [&str; 2] = [evidence, pass_one_directory.as_str()];
    let mut all: Vec<Validation> = Vec::new();
    for directory in directories.iter() {
        let mut entries: Vec<Validation> = validate_directory_into(
            directory,
            evidence_root,
            evidence_prefix,
            inspect,
            stdout,
            stderr,
        )?;
        all.append(&mut entries);
    }
    return Ok(all);
}

/// Validate a campaign's obligations and write diagnostics to standard streams.
///
/// What:
///  Calls `validate_planted_into` with the process standard output and error sinks.
/// Why:
///  Production callers print proof and manifest diagnostics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// validatePlanted({ evidence, evidenceRoot, evidencePrefix, inspect })
/// ```
pub fn validate_planted(
    evidence: &str,
    evidence_root: &str,
    evidence_prefix: &str,
    inspect: &mut dyn FnMut(&str) -> Result<UnitState, PlantedEvidenceError>,
) -> Result<Vec<Validation>, PlantedEvidenceError> {
    let stdout_handle: std::io::Stdout = std::io::stdout();
    let mut stdout = stdout_handle.lock();
    let stderr_handle: std::io::Stderr = std::io::stderr();
    let mut stderr = stderr_handle.lock();
    return validate_planted_into(
        evidence,
        evidence_root,
        evidence_prefix,
        inspect,
        &mut stdout,
        &mut stderr,
    );
}

/// Tell whether the first pass of a two-pass campaign still owes a proof.
///
/// What:
///  True when the pass-one manifest holds an obligation or cannot be read.
/// Why:
///  A later pass must publish its record when the first pass still owes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// earlierPassOwes(evidence): Promise<boolean>
/// ```
pub fn earlier_pass_owes(evidence: &str) -> Result<bool, PlantedEvidenceError> {
    let pass_one_directory: String = join_path(evidence, PASS_ONE_DIRECTORY_NAME);
    let stderr_handle: std::io::Stderr = std::io::stderr();
    let mut stderr = stderr_handle.lock();
    let read: Manifested = manifested_into(pass_one_directory.as_str(), &mut stderr)?;
    return match read {
        Manifested::Invalid { .. } => Ok(true),
        Manifested::Obligations { list } => Ok(!list.is_empty()),
        Manifested::Absent => Ok(false),
    };
}
