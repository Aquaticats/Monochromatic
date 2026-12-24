//! Deciding whether a campaign skips,
//! defers or runs and records its planted controls.
//!
//! What:
//!  Checks the requested skip,
//!  an existing proof,
//!  a beside controls unit and then runs the controls and publishes the record.
//! Why:
//!  A deferral is not a pass and a failed or unrecorded run must never look like proof.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls-ensure.ts: ensurePlantedControls
//! ```

/// Import the planted evidence refusal type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// NativeVerificationError
/// ```
use crate::planted_evidence_error::PlantedEvidenceError;
/// Import the obligation record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedObligation = { image, unit, log, invocation, limits, controls, harness }
/// ```
use crate::planted_evidence_manifest::PlantedObligation;
/// Import the proof lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// passingPlantedControls({ ... })
/// ```
use crate::planted_evidence_proof::passing_planted_controls_into;
/// Import the controls key and its builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// controlsKeyOf(controls)
/// ```
use crate::planted_evidence_record::{
    ControlsKey,
    PlantedControl,
    controls_key_of,
    planted_controls_passed_record,
};
/// Import the record writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writePlantedControlsRecord({ evidence, record })
/// ```
use crate::planted_evidence_record_write::write_planted_controls_record;
/// Import the invocation-running check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isInvocationRunning({ state, invocation })
/// ```
use crate::planted_evidence_unit_state::is_invocation_running;
/// Import the shared limits reader and record type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// containerLimitsOf(setting.limits): readonly ExecutionLimits[]
/// ```
use git_policy_cli_container_tests::gate_proof::{
    ExecutionLimits,
    container_limits_of,
};
/// Import the shared unit state record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnitState = { state: string; invocation: string }
/// ```
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;
/// Import the shared ordered JSON value type for the built record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Record<string, unknown>
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::JsValue;
/// Import JSON values to pass the recorded container argument list to the shared reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setting.limits as unknown
/// ```
use serde_json::Value;
/// Import the writer trait for proof diagnostic lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(message)
/// ```
use std::io::Write;
/// Import the owned path type for the record writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(setting.evidence, plantedControlsRecordName)
/// ```
use std::path::Path;

/// A controls unit the launcher started beside a campaign.
///
/// What:
///  Owns the image,
///  unit name,
///  log path and exact systemd invocation.
/// Why:
///  A reused unit name under another invocation must not keep a deferral alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedUnit = { image: string; unit: string; log: string; invocation: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlantedUnit {
    /// Full image ID the controls unit runs over.
    pub image: String,
    /// Systemd unit name.
    pub unit: String,
    /// Path of the unit's log.
    pub log: String,
    /// Invocation the launcher started.
    pub invocation: String,
}

/// Inputs every planted control run shares.
///
/// What:
///  Holds the tested image,
///  container arguments,
///  scratch context and evidence directory.
/// Why:
///  The controls,
///  record and proof all read the same run conditions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedControlSetting = { base: string; limits: readonly string[]; context: string; evidence: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlantedControlSetting {
    /// Full image ID under test.
    pub base: String,
    /// Container arguments the campaign runs under.
    pub limits: Vec<String>,
    /// Scratch directory that receives planted source.
    pub context: String,
    /// Evidence directory that receives the record and logs.
    pub evidence: String,
}

/// What the decision step decided and did.
///
/// What:
///  One typed variant for requested skip,
///  proof,
///  deferral and a completed run with an optional record path.
/// Why:
///  Callers act on the decision without parsing log text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedDecision =
///   | { kind: 'requested' }
///   | { kind: 'proved'; record: string }
///   | { kind: 'deferred'; obligation: PlantedObligation }
///   | { kind: 'ran'; record?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlantedDecision {
    /// A person requested the skip through the environment switch.
    Requested,
    /// An existing record proved the controls passed on this image.
    Proved {
        /// Path of the proving record.
        record: String,
    },
    /// A beside controls unit runs them and leaves an obligation.
    Deferred {
        /// The obligation the manifest keeps.
        obligation: PlantedObligation,
    },
    /// This campaign ran the controls,
    /// writing a record when its limits and directory allowed it.
    Ran {
        /// Path of the record written,
        /// absent when no record could be written.
        record: Option<String>,
    },
}

/// The inputs and injected effects of one decision step.
///
/// What:
///  Holds the setting,
///  evidence search paths,
///  controls,
///  harness identity,
///  optional beside unit and callbacks for running controls,
///  logging and inspecting a unit.
/// Why:
///  Tests inject every external effect while production supplies concrete callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedControlsCall = {
///   setting, evidenceRoot, evidencePrefix, skipRequested, beside?, run,
///   controls, log, harness, inspect, requirePublished?, proofStdout
/// }
/// ```
pub struct EnsurePlantedControlsCall<'a> {
    /// Tested image,
    /// container arguments and evidence directory.
    pub setting: PlantedControlSetting,
    /// Directory that keeps all campaign evidence directories.
    pub evidence_root: &'a str,
    /// Name prefix of campaign evidence directories.
    pub evidence_prefix: &'a str,
    /// Whether a person asked to skip the controls.
    pub skip_requested: bool,
    /// A controls unit running beside this campaign,
    /// when one started.
    pub beside: Option<&'a PlantedUnit>,
    /// Runner of the controls.
    pub run: &'a mut dyn FnMut(&PlantedControlSetting) -> Result<(), PlantedEvidenceError>,
    /// Controls the campaign would plant.
    pub controls: &'a [PlantedControl],
    /// Receiver of decision log lines.
    pub log: &'a mut dyn FnMut(&str),
    /// Receiver of proof diagnostic lines written while looking for a proving record.
    pub proof_stdout: &'a mut dyn Write,
    /// Identity of the runner and judge.
    pub harness: &'a str,
    /// Asks what systemd reports about one unit.
    pub inspect: &'a mut dyn FnMut(&str) -> Result<UnitState, PlantedEvidenceError>,
    /// Makes a missing published record an error when set.
    pub require_published: bool,
    /// Receiver of non-throwing error lines.
    pub error_log: &'a mut dyn FnMut(&str),
}

/// Convert the recorded container argument list into a JSON value for the shared reader.
///
/// What:
///  Builds a JSON array of the argument texts.
/// Why:
///  The shared limit reader validates and extracts the recorded bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setting.limits
/// ```
fn limits_value_of(limits: &[String]) -> Value {
    let mut items: Vec<Value> = Vec::new();
    for limit in limits.iter() {
        items.push(Value::String(limit.clone()));
    }
    return Value::Array(items);
}

/// Decide whether a campaign runs the planted controls and record a pass.
///
/// What:
///  Skips on a requested skip,
///  a matching record or a running beside unit,
///  otherwise runs the controls and writes the record when the bounds are readable.
/// Why:
///  A resumed campaign is held to the same proof rule as a new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ensurePlantedControls(call): Promise<PlantedDecision>
/// ```
pub fn ensure_planted_controls(
    call: &mut EnsurePlantedControlsCall<'_>
) -> Result<PlantedDecision, PlantedEvidenceError> {
    if call.skip_requested {
        (call.log)("Planted controls skipped: another campaign over this snapshot ran them.");
        return Ok(PlantedDecision::Requested);
    }
    let limits_json: Value = limits_value_of(call.setting.limits.as_slice());
    let limits: Option<ExecutionLimits> = container_limits_of(&limits_json);
    if let Some(parsed_limits) = limits.as_ref() {
        let key: ControlsKey = controls_key_of(call.controls);
        let proof: Vec<String> = passing_planted_controls_into(
            call.evidence_root,
            call.evidence_prefix,
            call.setting.base.as_str(),
            parsed_limits,
            &key,
            call.harness,
            &mut *call.proof_stdout,
        )?;
        if !proof.is_empty() {
            (call.log)(
                format!(
                    "Planted controls skipped, because {} proves they already passed on this image.",
                    proof[0]
                )
                .as_str(),
            );
            return Ok(PlantedDecision::Proved {
                record: proof[0].clone(),
            });
        }
        if let Some(beside) = call.beside {
            let state: UnitState = (call.inspect)(beside.unit.as_str())?;
            if is_invocation_running(&state, beside.invocation.as_str()) {
                (call.log)(
                    format!(
                        "Planted controls skipped here, without proof: unit {} (invocation {}) runs them for image {} beside this campaign and has not recorded a pass. The results of this campaign hold only once that unit leaves a planted-controls-passed.json for this image; its log {} ends with the record path or with the control that was not noticed. This campaign's manifest keeps the obligation, and finalization and native:mutation:reconcile look for the record and fail when that invocation ended without one.",
                        beside.unit, beside.invocation, call.setting.base, beside.log
                    )
                    .as_str(),
                );
                return Ok(PlantedDecision::Deferred {
                    obligation: PlantedObligation {
                        image: call.setting.base.clone(),
                        unit: beside.unit.clone(),
                        log: beside.log.clone(),
                        invocation: beside.invocation.clone(),
                        limits: parsed_limits.clone(),
                        controls: key,
                        harness: call.harness.to_string(),
                    },
                });
            }
            (call.log)(
                format!(
                    "Planted controls: unit {} is no longer running and left no record for this image, so this campaign runs them itself.",
                    beside.unit
                )
                .as_str(),
            );
        } else {
            (call.log)(
                "Planted controls: run, because no campaign evidence proves they already passed on this image.",
            );
        }
    }
    (call.run)(&call.setting)?;
    if limits.is_none() {
        if call.require_published {
            return Err(PlantedEvidenceError::verification(
                "The planted controls passed, but their container arguments hold no readable --memory and --pids-limit, so no record could be written.",
            ));
        }
        (call.error_log)(
            "The planted controls passed, but their container arguments hold no readable --memory and --pids-limit, so no record was written.",
        );
        return Ok(PlantedDecision::Ran {
            record: None,
        });
    }
    let record: JsValue = planted_controls_passed_record(
        call.setting.base.as_str(),
        call.setting.limits.as_slice(),
        call.controls,
        call.harness,
    );
    match write_planted_controls_record(Path::new(call.setting.evidence.as_str()), &record) {
        Ok(path) => {
            let record_path: String = path.to_string_lossy().into_owned();
            (call.log)(format!("Planted controls passed; recorded in {record_path}.").as_str());
            return Ok(PlantedDecision::Ran {
                record: Some(record_path),
            });
        }
        Err(error) => {
            let detail: String = error.js_string();
            if call.require_published {
                return Err(PlantedEvidenceError::verification(format!(
                    "The planted controls passed, but their record could not be written, so the campaigns that wait for it never get it: {detail}"
                )));
            }
            (call.error_log)(
                format!(
                    "The planted controls passed, but their record could not be written, so a later campaign runs them again: {detail}"
                )
                .as_str(),
            );
            return Ok(PlantedDecision::Ran {
                record: None,
            });
        }
    }
}
