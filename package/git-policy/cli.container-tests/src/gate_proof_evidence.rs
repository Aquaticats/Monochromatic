//! Deciding whether a gate evidence directory proves a passing gate for a campaign.
//!
//! What:
//!  Lists gate evidence directories,
//!  reads each one's manifest and passed record,
//!  and accepts the first in name order whose image,
//!  passed flags and limits prove the asked image for the campaign's bounds.
//! Why:
//!  A mutation campaign may skip its own baseline only when a gate passed on the
//!  same image under limits at least as large as the campaign's.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-gate-proof.ts: passingGateEvidence
//! ```

/// What:
///  `use std::fs` imports reading the evidence directory's entry names.
/// Why:
///  Gate runs are the directories beside each other under the evidence root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdir } from 'node:fs/promises';
/// ```
use std::fs;

/// What:
///  `use std::io::Write` imports the trait used to write acceptance diagnostics.
/// Why:
///  Refusal lines go to standard output and limit diagnostics to standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(message); console.error(message);
/// ```
use std::io::Write;

/// What:
///  `use std::path::{Path, PathBuf}` imports the borrowed and owned path types.
/// Why:
///  The evidence root is read and the proving directory is returned owned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `use serde_json::Value` imports parsed JSON values for record field checks.
/// Why:
///  Manifest and passed records are validated strictly for booleans and strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // record fields are unknown until checked
/// ```
use serde_json::Value;

/// What:
///  `use crate::gate_proof_limits::{ExecutionLimits, container_limits_of_into, limits_at_least}`
///  imports the limit reader and comparison.
/// Why:
///  The acceptance decision refuses a record whose bounds cannot be established or are below the campaign's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { containerLimitsOf, limitsAtLeast } from './native-gate-proof.ts';
/// ```
use crate::gate_proof_limits::{
    ExecutionLimits,
    container_limits_of_into,
    limits_at_least,
};

/// What:
///  `use monochromatic_mutation_test_cli_cargo_mutants::container_options_errors::CargoMutantsToolingError`
///  imports the shared limit error type.
/// Why:
///  An unparseable campaign memory bound rejects the evidence query with that error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // limitsAtLeast throws CargoMutantsToolingError on invalid campaign memory
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_errors::CargoMutantsToolingError;

/// What:
///  `use crate::gate_proof_records::read_gate_record_into` imports the record reader.
/// Why:
///  The evidence directory holds one manifest and one passed record per run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readGateRecord } from './native-gate-proof.ts';
/// ```
use crate::gate_proof_records::read_gate_record_into;

/// What:
///  `const GATE_PREFIX` is the name prefix of gate evidence directories.
/// Why:
///  A directory without it is not a gate run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gatePrefix = 'native-';
/// ```
const GATE_PREFIX: &str = "native-";

/// What:
///  `CAMPAIGN_PREFIX` is the exported name prefix of mutation campaign directories.
/// Why:
///  Campaign directories start with the gate prefix but are not gate runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const campaignPrefix = 'native-mutation-';
/// ```
pub const CAMPAIGN_PREFIX: &str = "native-mutation-";

/// What:
///  `enum GateProofError` holds the errors that reject an evidence directory query.
/// Why:
///  The reference rejects when the evidence root cannot be listed or a campaign bound cannot be parsed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the async function rejects with the thrown Error
/// ```
#[derive(Debug)]
pub enum GateProofError {
    /// What:
    ///  The campaign memory bound could not be parsed while comparing limits.
    /// Why:
    ///  The reference's `limitsAtLeast` throws and the query promise rejects.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'limits', error: CargoMutantsToolingError }
    /// ```
    ContainerLimits {
        /// What:
        ///  `error: CargoMutantsToolingError` is the refused memory size error.
        /// Why:
        ///  Callers print the error name and sentence exactly as the reference does.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// error: CargoMutantsToolingError;
        /// ```
        error: CargoMutantsToolingError,
    },
    /// What:
    ///  The evidence root directory could not be listed for a reason other than absence.
    /// Why:
    ///  The reference catches only `ENOENT` when listing the evidence root.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'evidence-root', error: NodeJS.ErrnoException }
    /// ```
    EvidenceRoot {
        /// What:
        ///  `error: std::io::Error` is the failed directory read.
        /// Why:
        ///  A path that is not a directory or cannot be read rejects the query.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// error: Error;
        /// ```
        error: std::io::Error,
    },
}

/// What:
///  `Display for GateProofError` prints the underlying error's message.
/// Why:
///  A caller reporting the rejection shows the same cause the reference threw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error);
/// ```
impl std::fmt::Display for GateProofError {
    /// What:
    ///  Writes the contained error.
    /// Why:
    ///  Both variants carry a type whose display already names its refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write(String(this.cause));
    /// ```
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return match self {
            // What: `Self::ContainerLimits { error }` matches the memory bound refusal.
            // Why:  Its display carries the error name and sentence.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // formatter.write(String(error));
            // ```
            Self::ContainerLimits {
                error,
            } => write!(formatter, "{}: {error}", error.name()),
            Self::EvidenceRoot {
                error,
            } => write!(formatter, "{error}"),
        };
    }
}

/// What:
///  Marks the rejection as a standard error.
/// Why:
///  Callers can propagate it like any other error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // rejected promise carries a standard Error
/// ```
impl std::error::Error for GateProofError {}

/// What:
///  `gate_directory_names(evidence_root)` lists gate run directory names in name order.
/// Why:
///  The proof picks the first proving run in sorted name order and ignores campaign directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await readdir(root)).filter(n => n.startsWith('native-') && !n.startsWith('native-mutation-')).toSorted();
/// ```
fn gate_directory_names(evidence_root: &Path) -> Result<Vec<String>, std::io::Error> {
    let entries = match fs::read_dir(evidence_root) {
        Ok(read) => read,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Ok(Vec::new());
            }
            return Err(error);
        }
    };
    let mut names: Vec<String> = Vec::new();
    for entry_result in entries {
        // What: `?` returns the directory read error from the enclosing function.
        // Why:  The reference rejects when a directory entry cannot be read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = await entryResult;
        // ```
        let entry = entry_result?;
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(GATE_PREFIX) && !name.starts_with(CAMPAIGN_PREFIX) {
            names.push(name);
        }
    }
    names.sort();
    return Ok(names);
}

/// What:
///  `proves_image_into(directory, image, limits, stdout, stderr)` checks one evidence directory.
/// Why:
///  Every acceptance requirement is checked in one place before a directory proves the image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function provesImage({ directory, image, limits }): Promise<boolean>
/// ```
fn proves_image_into(
    directory: &Path,
    image: &str,
    limits: &ExecutionLimits,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<bool, GateProofError> {
    let manifest_option: Option<crate::gate_proof_records::GateRecord> =
        read_gate_record_into(&directory.join("manifest.json"), stderr);
    let passed_option: Option<crate::gate_proof_records::GateRecord> =
        read_gate_record_into(&directory.join("passed.json"), stderr);
    let (manifest, passed) = match (manifest_option, passed_option) {
        // What: `(Some(manifest), Some(passed))` matches both usable records.
        // Why:  A missing or malformed record gives no proof.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (manifest === undefined || passed === undefined) return false;
        // ```
        (Some(manifest_record), Some(passed_record)) => (manifest_record, passed_record),
        _ => return Ok(false),
    };
    let tests_passed: bool = matches!(passed.get("tests"), Some(Value::Bool(true)));
    let clippy_passed: bool = matches!(passed.get("clippy"), Some(Value::Bool(true)));
    if !tests_passed || !clippy_passed {
        return Ok(false);
    }
    let manifest_names_image: bool = match manifest.get("image") {
        Some(Value::String(value)) => value == image,
        _ => false,
    };
    if !manifest_names_image {
        return Ok(false);
    }
    if let Some(passed_image) = passed.get("image") {
        let passed_matches_image: bool = match passed_image {
            Value::String(value) => value == image,
            _ => false,
        };
        if !passed_matches_image {
            return Ok(false);
        }
    }
    let absent_limits = Value::Null;
    let limits_value: &Value = match manifest.get("limits") {
        Some(value) => value,
        None => &absent_limits,
    };
    let gate_limits: ExecutionLimits = match container_limits_of_into(limits_value, stderr) {
        Some(parsed) => parsed,
        None => {
            let _written: std::io::Result<()> = writeln!(
                stdout,
                "Gate evidence {} passed on this image but does not record its memory and process limits, so it is not used as proof.",
                directory.display()
            );
            return Ok(false);
        }
    };
    let at_least: bool = match limits_at_least(limits, &gate_limits) {
        Ok(value) => value,
        Err(error) => {
            return Err(GateProofError::ContainerLimits {
                error,
            });
        }
    };
    if !at_least {
        let _written: std::io::Result<()> = writeln!(
            stdout,
            "Gate evidence {} passed on this image at --memory {} --pids-limit {}, but this campaign runs at --memory {} --pids-limit {}; with less than the gate had, its failures may be limits and not mutants, so the baseline runs.",
            directory.display(),
            gate_limits.memory,
            gate_limits.pids_limit,
            limits.memory,
            limits.pids_limit
        );
        return Ok(false);
    }
    return Ok(true);
}

/// What:
///  `passing_gate_evidence(evidence_root, image, limits)` finds one gate directory that proves the image.
/// Why:
///  A campaign asks this before deciding whether its own baseline must run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// passingGateEvidence({ evidenceRoot, image, limits }): Promise<readonly string[]>
/// ```
pub fn passing_gate_evidence(
    evidence_root: &Path,
    image: &str,
    limits: &ExecutionLimits,
) -> Result<Option<PathBuf>, GateProofError> {
    let stdout_handle = std::io::stdout();
    let stderr_handle = std::io::stderr();
    let mut stdout = stdout_handle.lock();
    let mut stderr = stderr_handle.lock();
    return passing_gate_evidence_into(evidence_root, image, limits, &mut stdout, &mut stderr);
}

/// What:
///  `passing_gate_evidence_into(...)` is the acceptance query with chosen diagnostic sinks.
/// Why:
///  Tests capture the exact diagnostic lines alongside the same decisions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await passingGateEvidence({ evidenceRoot, image, limits });
/// ```
pub(crate) fn passing_gate_evidence_into(
    evidence_root: &Path,
    image: &str,
    limits: &ExecutionLimits,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<Option<PathBuf>, GateProofError> {
    let names: Vec<String> = match gate_directory_names(evidence_root) {
        Ok(found) => found,
        Err(error) => {
            return Err(GateProofError::EvidenceRoot {
                error,
            });
        }
    };
    let mut proving: Option<PathBuf> = None;
    for name in names {
        let directory: PathBuf = evidence_root.join(&name);
        let proves: bool = proves_image_into(&directory, image, limits, stdout, stderr)?;
        if proves && proving.is_none() {
            proving = Some(directory);
        }
    }
    return Ok(proving);
}
