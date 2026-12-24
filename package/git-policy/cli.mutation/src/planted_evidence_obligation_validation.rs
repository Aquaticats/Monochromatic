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

/// What:
/// `PlantedEvidenceError` is this crate's typed refusal for evidence inspection,
/// filesystem and parse failures;
/// its sibling a plain `String` would lose the error class name.
/// Why:
/// the validation answers its refusals in this error type.
use crate::planted_evidence_error::PlantedEvidenceError;
/// What:
/// `Manifested`,
/// `PASS_ONE_DIRECTORY_NAME`,
/// `PlantedObligation`,
/// `StartEvidence`,
/// `manifested_into` and `start_evidence_of`
/// are the manifest read results,
/// the pass-one folder name,
/// the obligation record,
/// the start evidence and the readers that answer them;
/// their sibling the raw manifest JSON would keep untyped fields.
/// Why:
/// the validation reads each campaign and pass-one directory's manifest and start evidence through these helpers.
use crate::planted_evidence_manifest::{
    Manifested,
    PASS_ONE_DIRECTORY_NAME,
    PlantedObligation,
    StartEvidence,
    manifested_into,
    start_evidence_of,
};
/// What:
/// `Validation` is the typed record of one directory's obligation state;
/// its sibling a bare boolean would lose which obligation failed and why.
/// Why:
/// the validation returns one of these records for each directory it checks.
use crate::planted_evidence_obligation::Validation;
/// What:
/// `passing_planted_controls_into` looks up the proof record that validated one obligation;
/// its sibling a single lookup would miss a record published just before the unit ended.
/// Why:
/// the validation looks for a proving record on each side of a unit inspection.
use crate::planted_evidence_proof::passing_planted_controls_into;
/// What:
/// `is_invocation_running` answers whether one exact invocation is still the running invocation of a unit state;
/// its sibling a state-only check would accept a different invocation of the same unit.
/// Why:
/// the validation matches its obligation against the exact running invocation through it.
use crate::planted_evidence_unit_state::is_invocation_running;
/// What:
/// `UnitState` is the reported state of one unit a proof lookup inspects;
/// its sibling a bare string would allow an unknown state.
/// Why:
/// the validation checks whether the obligation's exact invocation is still running in this state.
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;
/// What:
/// `join_path` joins two path parts the way the captured JavaScript code spells them;
/// its sibling `Path::join` would use the platform separator.
/// Why:
/// the validation builds the pass-one directory path with the captured separator.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_path::join_path;
/// What:
/// `Write` is the trait that lets a diagnostic writer take the manifest refusal text;
/// its sibling a plain return value would make every caller print itself.
/// Why:
/// the validation reads a directory's manifest and lets the reader write its refusal detail.
use std::io::Write;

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
        Manifested::Invalid {
            reason,
        } => {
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
        Manifested::Obligations {
            list,
        } => {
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
        Manifested::Invalid {
            ..
        } => Ok(true),
        Manifested::Obligations {
            list,
        } => Ok(!list.is_empty()),
        Manifested::Absent => Ok(false),
    };
}
