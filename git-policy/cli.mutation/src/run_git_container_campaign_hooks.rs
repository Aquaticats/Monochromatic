//! Campaign hooks and deferral validation of the Git container mutation workflow.
//!
//! What:
//!  Composes the planted controls decision,
//!  gate baseline proof,
//!  deferral validation and manifest record over the existing modules.
//! Why:
//!  The shared campaign runner calls these hooks while the wrapper owns its names,
//!  manifest fields and refusal sentences.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // baselineProof, beforeBuild, afterReport, manifest of mutate-native-container.ts
//! ```

/// Import the campaign preparation the manifest summarizes.
use crate::git_mutation_container_campaign::GitMutationCampaignPreparation;
/// Import the planted decision and its input call record.
use crate::planted_evidence_ensure::{
    EnsurePlantedControlsCall,
    PlantedControlSetting,
    PlantedDecision,
    ensure_planted_controls,
};
/// Import the planted evidence refusal type.
use crate::planted_evidence_error::PlantedEvidenceError;
/// Import the obligation record.
use crate::planted_evidence_manifest::PlantedObligation;
/// Import the obligation validation and description helpers.
use crate::planted_evidence_obligation::{
    Validation,
    assert_not_unmet,
    describe_validation,
};
/// Import the chosen-sink validation and earlier pass check.
use crate::planted_evidence_obligation_validation::{
    earlier_pass_owes,
    validate_planted_into,
};
/// Import the planted controls unit state record.
use crate::planted_units_control_unit::UnitState;
/// Import the coordination variable name and reader.
use crate::planted_units_control_units::{
    PLANTED_UNITS_ENVIRONMENT_VARIABLE,
    planted_unit_for_into,
};
/// Import the production effects seam.
use crate::run_git_container_campaign_effects::GitContainerCampaignEffects;
/// Import the line buffer delivered to effects output.
use crate::run_git_container_campaign_lines::GitContainerCampaignLines;
/// Import the ordered manifest builder.
use crate::run_git_container_campaign_manifest::manifest_value;
/// Import the shared container limit for the baseline proof.
use git_policy_cli_container_tests::gate_proof::ExecutionLimits;
/// Import the ordered JSON value type.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::JsValue;
/// Import the shared campaign hook trait and its records.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_campaign_definition::{
    BeforeBuildContext,
    BoxFuture,
    CampaignHooks,
    ManifestFacts,
};
/// Import the sorted environment map and shared references.
use std::collections::BTreeMap;
/// Import the writer trait for proof diagnostic lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(message)
/// ```
use std::io::Write;
/// What:
/// `Arc` is the shared-ownership pointer that lets the hooks and effects share one record,
/// and `Mutex` is the mutual-exclusion lock guarding their shared state;
/// their sibling `Rc` and `RefCell` are single-threaded.
/// Why:
/// the campaign hooks share their effects and lines across threads.
use std::sync::{
    Arc,
    Mutex,
};

/// Environment variable that requests skipping the planted controls.
const SKIP_PLANTED_VARIABLE: &str = "NATIVE_MUTATION_SKIP_PLANTED";
/// Value of the skip variable that requests the skip.
const SKIP_PLANTED_VALUE: &str = "1";

/// Forwards proof diagnostic text to the campaign's chosen console line sink.
///
/// What:
///  Splits bytes into complete lines and delivers each through effects output.
/// Why:
///  Proof diagnostics use a writer while campaign output uses line callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(message)
/// ```
struct ProofLogWriter<'effects> {
    /// Effects sink that receives complete output lines.
    effects: &'effects dyn GitContainerCampaignEffects,
    /// Text written since the last newline.
    partial: String,
}

/// Implement line-buffered forwarding to the campaign's output callback.
impl Write for ProofLogWriter<'_> {
    /// Append bytes and emit every completed line.
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> std::io::Result<usize> {
        let text: String = String::from_utf8_lossy(bytes).into_owned();
        let pieces: Vec<&str> = text.split('\n').collect();
        for (index, piece) in pieces.iter().enumerate() {
            self.partial.push_str(piece);
            if index + 1 < pieces.len() {
                let complete: String = std::mem::take(&mut self.partial);
                self.effects.log_line(complete.as_str());
            }
        }
        return Ok(bytes.len());
    }

    /// Accept already flushed text.
    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// Deliver any trailing partial line when the writer leaves scope.
impl Drop for ProofLogWriter<'_> {
    /// Emit text written without a final newline.
    fn drop(&mut self) {
        if !self.partial.is_empty() {
            let tail: String = std::mem::take(&mut self.partial);
            self.effects.log_line(tail.as_str());
        }
    }
}

/// What:
///  The Git container campaign's hooks over one preparation,
///  environment and effects seam.
/// Why:
///  The shared runner calls baseline,
///  before-build and after-report through one object while the manifest reads the deferral.
pub struct GitContainerCampaignHooks {
    /// Preparation whose limits,
    /// pass-one summary,
    /// scopes and paths the hooks read.
    preparation: GitMutationCampaignPreparation,
    /// Environment variables the wrapper reads.
    environment: BTreeMap<String, String>,
    /// Effects used for controls,
    /// harness,
    /// inspection,
    /// runs,
    /// proofs and output.
    effects: Arc<dyn GitContainerCampaignEffects>,
    /// Obligation the latest before-build deferral kept.
    outstanding: Mutex<Option<PlantedObligation>>,
    /// Baseline proof failure the value-only shared hook could not return.
    baseline_error: Mutex<Option<PlantedEvidenceError>>,
}

/// Methods that run the hooks and render the manifest.
impl GitContainerCampaignHooks {
    /// Build hooks over one preparation,
    /// effects seam and environment.
    pub fn new(
        preparation: GitMutationCampaignPreparation,
        environment: BTreeMap<String, String>,
        effects: Arc<dyn GitContainerCampaignEffects>,
    ) -> GitContainerCampaignHooks {
        return GitContainerCampaignHooks {
            preparation,
            environment,
            effects,
            outstanding: Mutex::new(None),
            baseline_error: Mutex::new(None),
        };
    }

    /// Ask the effects seam for gate proof under the campaign's limits.
    pub fn baseline_proof_decision(
        &self,
        base_image: &str,
    ) -> Result<Vec<String>, PlantedEvidenceError> {
        let limits: ExecutionLimits = ExecutionLimits {
            memory: self.preparation.limits.memory.clone(),
            pids_limit: self.preparation.limits.pids_limit,
        };
        return self.effects.gate_proof(
            self.preparation.evidence_root.as_str(),
            base_image,
            &limits,
        );
    }

    /// Decide and perform the planted controls before the build,
    /// keeping only a deferral obligation.
    pub fn before_build_decision(
        &self,
        context: &BeforeBuildContext,
    ) -> Result<PlantedDecision, PlantedEvidenceError> {
        let stored_error: Option<PlantedEvidenceError> = self
            .baseline_error
            .lock()
            .expect("baseline error lock")
            .clone();
        if let Some(error) = stored_error {
            return Err(error);
        }
        let beside_text: &str = self
            .environment
            .get(PLANTED_UNITS_ENVIRONMENT_VARIABLE)
            .map(String::as_str)
            .unwrap_or("");
        let mut parse_lines: GitContainerCampaignLines = GitContainerCampaignLines::new();
        let units =
            planted_unit_for_into(context.base_image.as_str(), beside_text, &mut parse_lines);
        parse_lines.flush_to(self.effects.as_ref(), true);
        let beside = units.into_iter().next();
        let skip_requested: bool = self
            .environment
            .get(SKIP_PLANTED_VARIABLE)
            .map(String::as_str)
            == Some(SKIP_PLANTED_VALUE);
        let require_published: bool = earlier_pass_owes(context.evidence.as_str())?;
        let controls = self.effects.controls();
        let harness: String = self.effects.harness();
        let setting: PlantedControlSetting = PlantedControlSetting {
            base: context.base_image.clone(),
            limits: context.container_arguments.clone(),
            context: context.context_path.clone(),
            evidence: context.evidence.clone(),
        };
        let effects = self.effects.as_ref();
        let mut run = |candidate: &PlantedControlSetting| -> Result<(), PlantedEvidenceError> {
            return effects.run_planted_controls(candidate);
        };
        let mut log = |message: &str| {
            effects.log_line(message);
        };
        let mut inspect = |unit: &str| -> Result<UnitState, PlantedEvidenceError> {
            return effects.inspect_unit(unit);
        };
        let mut error_log = |message: &str| {
            effects.error_line(message);
        };
        let mut proof_stdout: ProofLogWriter<'_> = ProofLogWriter {
            effects,
            partial: String::new(),
        };
        let mut call: EnsurePlantedControlsCall<'_> = EnsurePlantedControlsCall {
            setting,
            evidence_root: self.preparation.evidence_root.as_str(),
            evidence_prefix: self.preparation.evidence_prefix.as_str(),
            skip_requested,
            beside: beside.as_ref(),
            run: &mut run,
            controls: controls.as_slice(),
            log: &mut log,
            proof_stdout: &mut proof_stdout,
            harness: harness.as_str(),
            inspect: &mut inspect,
            require_published,
            error_log: &mut error_log,
        };
        let decision: PlantedDecision = ensure_planted_controls(&mut call)?;
        let deferred: Option<PlantedObligation> = match &decision {
            PlantedDecision::Deferred {
                obligation,
            } => Some(obligation.clone()),
            PlantedDecision::Requested
            | PlantedDecision::Proved {
                ..
            }
            | PlantedDecision::Ran {
                ..
            } => None,
        };
        *self
            .outstanding
            .lock()
            .expect("outstanding obligation lock") = deferred;
        return Ok(decision);
    }

    /// Validate the deferred obligations after the report and refuse an unmet or lost one.
    pub fn after_report_check(
        &self,
        evidence: &str,
    ) -> Result<Vec<Validation>, PlantedEvidenceError> {
        let expected: Vec<PlantedObligation> = {
            let guard = self
                .outstanding
                .lock()
                .expect("outstanding obligation lock");
            match guard.as_ref() {
                Some(obligation) => vec![obligation.clone()],
                None => Vec::new(),
            }
        };
        let effects = self.effects.as_ref();
        let mut inspect = |unit: &str| -> Result<UnitState, PlantedEvidenceError> {
            return effects.inspect_unit(unit);
        };
        let mut out_lines: GitContainerCampaignLines = GitContainerCampaignLines::new();
        let mut err_lines: GitContainerCampaignLines = GitContainerCampaignLines::new();
        let validations: Vec<Validation> = validate_planted_into(
            evidence,
            self.preparation.evidence_root.as_str(),
            self.preparation.evidence_prefix.as_str(),
            &mut inspect,
            &mut out_lines,
            &mut err_lines,
        )?;
        out_lines.flush_to(effects, false);
        err_lines.flush_to(effects, true);
        for validation in validations.iter() {
            effects.log_line(describe_validation(validation).as_str());
        }
        assert_not_unmet(validations.as_slice(), expected.as_slice())?;
        return Ok(validations);
    }

    /// Build the ordered manifest record the shared runner writes for one pass.
    pub fn manifest_value(
        &self,
        facts: &ManifestFacts,
    ) -> JsValue {
        let outstanding = self
            .outstanding
            .lock()
            .expect("outstanding obligation lock");
        return manifest_value(&self.preparation, outstanding.as_ref(), facts);
    }
}

/// Implement the shared campaign hooks over the concrete methods.
impl CampaignHooks for GitContainerCampaignHooks {
    /// Answer the gate proof,
    /// storing a refusal because the shared hook cannot carry one.
    fn baseline_proof<'future>(
        &'future self,
        base_image: &'future str,
    ) -> BoxFuture<'future, Vec<String>> {
        return Box::pin(async move {
            return match self.baseline_proof_decision(base_image) {
                Ok(found) => found,
                Err(error) => {
                    let mut guard = self.baseline_error.lock().expect("baseline error lock");
                    *guard = Some(error);
                    Vec::new()
                }
            };
        });
    }

    /// Run the planted controls decision before the build.
    fn before_build<'future>(
        &'future self,
        context: &'future BeforeBuildContext,
    ) -> BoxFuture<'future, Result<(), String>> {
        return Box::pin(async move {
            return match self.before_build_decision(context) {
                Ok(_decision) => Ok(()),
                Err(error) => Err(error.js_string()),
            };
        });
    }

    /// Return the ordered product manifest.
    fn manifest(
        &self,
        facts: &ManifestFacts,
    ) -> JsValue {
        return self.manifest_value(facts);
    }

    /// Validate deferred obligations after the report.
    fn after_report<'future>(
        &'future self,
        evidence: &'future str,
    ) -> BoxFuture<'future, Result<(), String>> {
        return Box::pin(async move {
            return match self.after_report_check(evidence) {
                Ok(_validations) => Ok(()),
                Err(error) => Err(error.js_string()),
            };
        });
    }
}
