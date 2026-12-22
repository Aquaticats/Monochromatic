//! Finding a planted-controls record that proves the controls passed on an image.
//!
//! What:
//!  Reads candidate records in name order and accepts the first whose image,
//!  passed flag,
//!  control digest and names,
//!  harness identity and limits prove this campaign's controls.
//! Why:
//!  A record of another image,
//!  control table,
//!  judge or smaller bounds cannot pay for this campaign.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls-proof.ts: provesControls, passingPlantedControls
//! ```

/// Import the directory reading call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdir } from 'node:fs/promises';
/// ```
use std::fs;
/// Import the writer trait for proof diagnostic lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(message)
/// ```
use std::io::Write;
/// Import borrowed file paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// string file path
/// ```
use std::path::Path;
/// Import parsed JSON values for record field checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Record<string, unknown>
/// ```
use serde_json::Value;
/// Import the shared gate record reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readGateRecord(file)
/// ```
use git_policy_cli_container_tests::gate_proof::{
    ExecutionLimits,
    container_limits_of,
    limits_at_least,
    read_gate_record,
};
/// Import the captured locale comparator and UTF-16 code-unit sort.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// left.localeCompare(right); [...names].toSorted()
/// ```
use git_policy_cli_container_tests::sidecar_locks_collation::{
    compare_collated,
    sort_code_units,
};
/// Import the Node path join behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(evidenceRoot, name)
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_path::join_path;
/// Import the planted controls record name and key type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantedControlsRecordName, ControlsKey
/// ```
use crate::planted_evidence_record::{
    ControlsKey,
    PLANTED_CONTROLS_RECORD_NAME,
};
/// Import the pass-one directory name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// passOneDirectoryName
/// ```
use crate::planted_evidence_manifest::PASS_ONE_DIRECTORY_NAME;
/// Import the planted evidence refusal type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// NativeVerificationError
/// ```
use crate::planted_evidence_error::PlantedEvidenceError;

/// Write one proof log line to a sink.
///
/// What:
///  Writes the line with a trailing newline and ignores sink failure.
/// Why:
///  Production writes standard output and tests capture the same sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(message)
/// ```
fn log_line(stdout: &mut dyn Write, message: &str) {
    let _written: std::io::Result<()> = writeln!(stdout, "{message}");
}

/// Tell whether a record names the same controls as a key.
///
/// What:
///  Compares the digest and the sorted list of string control names.
/// Why:
///  A digest match with a differing list or a non-text entry is not the same control set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordIsOfControls({ record, key }): boolean
/// ```
pub fn record_is_of_controls(record: &serde_json::Map<String, Value>, key: &ControlsKey) -> bool {
    let digest: &str = match record.get("controlsSha256").and_then(Value::as_str) {
        Some(value) => value,
        None => return false,
    };
    if digest != key.sha256.as_str() {
        return false;
    }
    let entries: &Vec<Value> = match record.get("controls").and_then(Value::as_array) {
        Some(value) => value,
        None => return false,
    };
    let mut texts: Vec<String> = Vec::new();
    for entry in entries.iter() {
        match entry.as_str() {
            Some(text) => texts.push(text.to_string()),
            None => return false,
        }
    }
    texts.sort_by(|left: &String, right: &String| -> std::cmp::Ordering {
        return compare_collated(left.as_str(), right.as_str());
    });
    return texts == key.names;
}

/// Check one record file for proof that the controls passed on an image.
///
/// What:
///  Reads the record,
///  rejects every mismatch with the reference sentence and compares the bounds.
/// Why:
///  The reader is shared by campaign proof and obligation validation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// provesControls({ file, image, limits, key, harness }): Promise<boolean>
/// ```
pub fn proves_controls_into(
    file: &Path,
    image: &str,
    limits: &ExecutionLimits,
    key: &ControlsKey,
    harness: &str,
    stdout: &mut dyn Write,
) -> Result<bool, PlantedEvidenceError> {
    let file_text: String = file.to_string_lossy().into_owned();
    let record_option: Option<serde_json::Map<String, Value>> = read_gate_record(file);
    let record = match record_option {
        Some(found) => found,
        None => return Ok(false),
    };
    if record.get("plantedControls").and_then(Value::as_bool) != Some(true) {
        return Ok(false);
    }
    if record.get("image").and_then(Value::as_str) != Some(image) {
        return Ok(false);
    }
    if !record_is_of_controls(&record, key) {
        log_line(
            stdout,
            format!(
                "Planted-controls record {file_text} passed on this image, but for another set of controls than the ones this campaign has, so the controls run."
            )
            .as_str(),
        );
        return Ok(false);
    }
    if record.get("harnessId").and_then(Value::as_str) != Some(harness) {
        log_line(
            stdout,
            format!(
                "Planted-controls record {file_text} passed on this image, but another version of the code that runs and judges the controls made it (or it records none), so the controls run."
            )
            .as_str(),
        );
        return Ok(false);
    }
    let limits_value: Value = match record.get("limits") {
        Some(value) => value.clone(),
        None => Value::Null,
    };
    let recorded: ExecutionLimits = match container_limits_of(&limits_value) {
        Some(found) => found,
        None => {
            log_line(
                stdout,
                format!(
                    "Planted-controls record {file_text} passed on this image but does not record its memory and process limits, so it is not used as proof."
                )
                .as_str(),
            );
            return Ok(false);
        }
    };
    let at_least: bool = match limits_at_least(limits, &recorded) {
        Ok(value) => value,
        Err(error) => {
            return Err(PlantedEvidenceError::tooling(error.message().to_string()));
        }
    };
    if !at_least {
        log_line(
            stdout,
            format!(
                "Planted-controls record {file_text} passed on this image at --memory {} --pids-limit {}, but this campaign runs at --memory {} --pids-limit {}; with less than the controls had, a failure may be the limit and not the removed guard, so the controls run.",
                recorded.memory, recorded.pids_limit, limits.memory, limits.pids_limit
            )
            .as_str(),
        );
        return Ok(false);
    }
    return Ok(true);
}

/// List campaign evidence directory names under one prefix in UTF-16 code-unit order.
///
/// What:
///  Returns none when the evidence root does not exist and propagates other read failures.
/// Why:
///  The first proving record is chosen in name order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await readdir(evidenceRoot)).filter(n => n.startsWith(evidencePrefix)).toSorted()
/// ```
fn campaign_directory_names(
    evidence_root: &str,
    evidence_prefix: &str,
) -> Result<Vec<String>, PlantedEvidenceError> {
    let entries = match fs::read_dir(evidence_root) {
        Ok(read) => read,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Ok(Vec::new());
            }
            return Err(PlantedEvidenceError::from_io(&error));
        }
    };
    let mut names: Vec<String> = Vec::new();
    for entry_result in entries {
        let entry = match entry_result {
            Ok(found) => found,
            Err(error) => return Err(PlantedEvidenceError::from_io(&error)),
        };
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with(evidence_prefix) {
            names.push(name);
        }
    }
    sort_code_units(&mut names);
    return Ok(names);
}

/// Find a campaign whose planted controls passed on an image.
///
/// What:
///  Builds each candidate path in the campaign root and its pass-one directory,
///  checks every candidate and returns the first proving path.
/// Why:
///  A two-pass campaign keeps its record in its pass-one directory when pass one ran the controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// passingPlantedControls({ evidenceRoot, evidencePrefix, image, limits, key, harness })
/// ```
pub fn passing_planted_controls_into(
    evidence_root: &str,
    evidence_prefix: &str,
    image: &str,
    limits: &ExecutionLimits,
    key: &ControlsKey,
    harness: &str,
    stdout: &mut dyn Write,
) -> Result<Vec<String>, PlantedEvidenceError> {
    let names: Vec<String> = campaign_directory_names(evidence_root, evidence_prefix)?;
    let mut files: Vec<String> = Vec::new();
    for name in names.iter() {
        let campaign_directory: String = join_path(evidence_root, name.as_str());
        files.push(join_path(
            campaign_directory.as_str(),
            PLANTED_CONTROLS_RECORD_NAME,
        ));
        let pass_one_directory: String = join_path(
            campaign_directory.as_str(),
            PASS_ONE_DIRECTORY_NAME,
        );
        files.push(join_path(
            pass_one_directory.as_str(),
            PLANTED_CONTROLS_RECORD_NAME,
        ));
    }
    let mut proofs: Vec<bool> = Vec::new();
    for file in files.iter() {
        let proved: bool = proves_controls_into(
            Path::new(file.as_str()),
            image,
            limits,
            key,
            harness,
            stdout,
        )?;
        proofs.push(proved);
    }
    let mut index: usize = 0;
    while index < files.len() {
        if proofs[index] {
            return Ok(vec![files[index].clone()]);
        }
        index += 1;
    }
    return Ok(Vec::new());
}

/// Find a passing record and write proof diagnostics to standard output.
///
/// What:
///  Calls `passing_planted_controls_into` with the process standard output sink.
/// Why:
///  Production callers print the same refusal lines as the TypeScript reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// passingPlantedControls({ evidenceRoot, evidencePrefix, image, limits, key, harness })
/// ```
pub fn passing_planted_controls(
    evidence_root: &str,
    evidence_prefix: &str,
    image: &str,
    limits: &ExecutionLimits,
    key: &ControlsKey,
    harness: &str,
) -> Result<Vec<String>, PlantedEvidenceError> {
    let stdout_handle: std::io::Stdout = std::io::stdout();
    let mut stdout = stdout_handle.lock();
    return passing_planted_controls_into(
        evidence_root,
        evidence_prefix,
        image,
        limits,
        key,
        harness,
        &mut stdout,
    );
}

/// Check one record file and write its proof diagnostics to standard output.
///
/// What:
///  Calls `proves_controls_into` with the process standard output sink.
/// Why:
///  Callers can ask about one record without searching directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// provesControls({ file, image, limits, key, harness })
/// ```
pub fn proves_controls(
    file: &Path,
    image: &str,
    limits: &ExecutionLimits,
    key: &ControlsKey,
    harness: &str,
) -> Result<bool, PlantedEvidenceError> {
    let stdout_handle: std::io::Stdout = std::io::stdout();
    let mut stdout = stdout_handle.lock();
    return proves_controls_into(file, image, limits, key, harness, &mut stdout);
}

/// Compare control names by the captured locale order.
///
/// What:
///  Exposes the comparator for tests and callers building keys from unsorted names.
/// Why:
///  Proof compares sorted record names with the sorted key names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// left.localeCompare(right)
/// ```
pub fn compare_control_names(
    left: &str,
    right: &str,
) -> std::cmp::Ordering {
    return compare_collated(left, right);
}
