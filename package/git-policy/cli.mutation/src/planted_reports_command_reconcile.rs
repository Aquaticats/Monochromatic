//! What:
//!  The reusable operation behind the planted-controls report command.
//! Why:
//!  It lists the campaign evidence directories under one root,
//!  validates each through the planted-evidence layer,
//!  and renders one description line per validation with the exit status rule.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls-reconcile.ts
//! ```

/// Import the directory reader that enumerates campaign evidence directories.
///
/// What:
///  `std::fs::read_dir` lists one directory's entries and reports missing or unreadable roots.
///  Its sibling `std::fs::read_dir` yields owned directory entries,
///  while `std::path::Path` only names a path.
/// Why:
///  The reference calls `readdir(evidenceRoot)` and fails when the verdict directory is absent or unreadable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdir } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the standard input and output error type and write trait.
///
/// What:
///  `io::Error` is the borrowed error a write or directory read returns,
///  and `io::Result` is its alias;
///  `Write` is the method set that writes lines to a sink.
///  Its sibling `fmt::Write` only formats text and cannot write bytes to a file descriptor.
/// Why:
///  Line output and file-system failures must cross the reusable operation as values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import: throwing errors and console.log are built in.
/// ```
use std::io::{
    self,
    Write,
};

/// Import the shared UTF-16 code-unit sort used by JavaScript's `toSorted()`.
///
/// What:
///  `sort_code_units` sorts owned strings in the order `Array.prototype.toSorted` uses by default.
/// Why:
///  Campaign directory lines must follow the same name order as the TypeScript command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// names.toSorted();
/// ```
use git_policy_cli_container_tests::sidecar_locks_collation::sort_code_units;

/// Import the shared unit state record the injected inspector returns.
///
/// What:
///  `UnitState` owns the active state and invocation identifier of one systemd unit.
/// Why:
///  The validation layer asks the inspector whether a deferred obligation still runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { UnitState } from './native-planted-controls-unit.ts';
/// ```
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;

/// Import the Node-compatible path join used for campaign and report paths.
///
/// What:
///  `join_path` joins two text paths with the reference separator rules.
/// Why:
///  Evidence and record paths in diagnostics must match the TypeScript spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_path::join_path;

/// Import the planted-evidence refusal type.
///
/// What:
///  `PlantedEvidenceError` keeps the refusal name,
///  message and optional Node code the reference throws.
/// Why:
///  Evidence-root failures and validation failures share one error channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // NativeVerificationError and Node fs errors are ordinary Error values.
/// ```
use crate::planted_evidence_error::PlantedEvidenceError;

/// Import the validation description renderer.
///
/// What:
///  `describe_validation` renders the exact one-line report for one validation state.
/// Why:
///  The command's stdout wording comes from that shared renderer and never drifts here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { describeValidation } from './native-planted-controls-obligation.ts';
/// ```
use crate::planted_evidence_obligation::{
    Validation,
    describe_validation,
};

/// Import the shared campaign and pass-one validator with chosen sinks.
///
/// What:
///  `validate_planted_into` validates a campaign's root and pass-one directories,
///  writing proof diagnostics to the chosen streams and returning typed validations.
///  Its sibling `validate_planted` writes directly to the process streams.
/// Why:
///  The reusable operation must accept injected streams for deterministic fixture replay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { validatePlanted } from './native-planted-controls-obligation.ts';
/// ```
use crate::planted_evidence_obligation_validation::validate_planted_into;

/// What:
///  `NO_CAMPAIGN_DEFERRED_MESSAGE` is the fixed sentence printed when no validation exists.
/// Why:
///  The reference command always names `target/verification` in this line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const message = 'No campaign under target/verification deferred its planted controls.';
/// ```
pub const NO_CAMPAIGN_DEFERRED_MESSAGE: &str =
    "No campaign under target/verification deferred its planted controls.";

/// What:
///  `ReconcilePlantedControlsOutcome` owns every validation produced by one reconciliation run.
/// Why:
///  Callers inspect the typed states,
///  while the command only needs whether every one is validated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Outcome = { readonly validations: readonly Validation[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReconcilePlantedControlsOutcome {
    /// Validations in the order their description lines were written.
    pub validations: Vec<Validation>,
}

/// Methods that derive the status rule from the validations.
impl ReconcilePlantedControlsOutcome {
    /// Tell whether every validation is in the validated state.
    ///
    /// What:
    ///  Returns true for an empty list and for a list whose every entry is validated.
    /// Why:
    ///  The reference exits zero only when no entry is provisional,
    ///  unvalidated or invalid.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// !validations.some((validation) => validation.state !== 'validated');
    /// ```
    pub fn all_validated(&self) -> bool {
        for validation in self.validations.iter() {
            if validation.state_name() != "validated" {
                return false;
            }
        }
        return true;
    }

    /// Answer the command's exit code.
    ///
    /// What:
    ///  Returns zero when every validation is validated and one otherwise.
    /// Why:
    ///  Scripts read this status to separate proved results from provisional ones.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.exitCode = validations.some((validation) => validation.state !== 'validated') ? 1 : 0;
    /// ```
    pub fn exit_code(&self) -> i32 {
        if self.all_validated() {
            return 0;
        }
        return 1;
    }
}

/// Build the refusal for an evidence-root listing failure while naming the root.
///
/// What:
///  Wraps the operating-system failure in the planted-evidence IO variant and appends the scanned path.
/// Why:
///  A user needs the missing or unreadable evidence root named in the refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's scandir error already carries code, syscall and path.
/// ```
fn evidence_root_listing_error(
    evidence_root: &str,
    error: &io::Error,
) -> PlantedEvidenceError {
    let wrapped: PlantedEvidenceError = PlantedEvidenceError::from_io(error);
    match wrapped {
        PlantedEvidenceError::Io {
            code,
            ..
        } => {
            let code_text: &str = match code {
                Some(found) => found,
                None => "EIO",
            };
            return PlantedEvidenceError::Io {
                code,
                message: format!("{code_text}: {error}, scandir '{evidence_root}'"),
            };
        }
        other => return other,
    }
}

/// List the campaign directory names under one evidence root in reference order.
///
/// What:
///  Reads every entry name,
///  keeps names that start with the campaign prefix,
///  and sorts them by UTF-16 code units.
/// Why:
///  The command validates only recognized campaign directories and prints them in name order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = (await readdir(evidenceRoot)).filter((name) => name.startsWith(campaignPrefix)).toSorted();
/// ```
fn campaign_directory_names(
    evidence_root: &str,
    evidence_prefix: &str,
) -> Result<Vec<String>, PlantedEvidenceError> {
    let entries = match fs::read_dir(evidence_root) {
        Ok(read) => read,
        Err(error) => return Err(evidence_root_listing_error(evidence_root, &error)),
    };
    let mut names: Vec<String> = Vec::new();
    for entry_result in entries {
        let entry = match entry_result {
            Ok(found) => found,
            Err(error) => return Err(evidence_root_listing_error(evidence_root, &error)),
        };
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(evidence_prefix) {
            names.push(name);
        }
    }
    sort_code_units(&mut names);
    return Ok(names);
}

/// Reconcile every recognized campaign under one evidence root through chosen sinks.
///
/// What:
///  Validates each campaign in sorted name order,
///  writes one description line per validation or the empty-root sentence,
///  and returns the typed validations.
/// Why:
///  Tests and production share this operation while the command supplies process streams and its inspector.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = (await readdir(evidenceRoot)).filter((name) => name.startsWith(campaignPrefix)).toSorted();
/// const validations = (await Promise.all(names.map((name) => validatePlanted({ evidence: join(evidenceRoot, name), evidenceRoot, evidencePrefix })))).flat();
/// for (const validation of validations) console.log(describeValidation(validation));
/// if (validations.length === 0) console.log('No campaign under target/verification deferred its planted controls.');
/// ```
pub fn reconcile_planted_controls_into(
    evidence_root: &str,
    evidence_prefix: &str,
    inspect: &mut dyn FnMut(&str) -> Result<UnitState, PlantedEvidenceError>,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<ReconcilePlantedControlsOutcome, PlantedEvidenceError> {
    let names: Vec<String> = campaign_directory_names(evidence_root, evidence_prefix)?;
    let mut validations: Vec<Validation> = Vec::new();
    for name in names.iter() {
        let evidence: String = join_path(evidence_root, name.as_str());
        let mut found: Vec<Validation> = validate_planted_into(
            evidence.as_str(),
            evidence_root,
            evidence_prefix,
            inspect,
            stdout,
            stderr,
        )?;
        validations.append(&mut found);
    }
    let report: ReconcilePlantedControlsOutcome = ReconcilePlantedControlsOutcome {
        validations,
    };
    if report.validations.is_empty() {
        let _written: io::Result<()> = writeln!(stdout, "{NO_CAMPAIGN_DEFERRED_MESSAGE}");
        return Ok(report);
    }
    for validation in report.validations.iter() {
        let line: String = describe_validation(validation);
        let _written: io::Result<()> = writeln!(stdout, "{line}");
    }
    return Ok(report);
}
