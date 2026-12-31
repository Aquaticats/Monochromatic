//! What:
//!  Running one campaign over an immutable tested image and keeping its report.
//! Why:
//!  The campaign resolves the tested image,
//!  selects or refuses the baseline decision,
//!  dispatches one or two passes,
//!  composes the report and writes the exit record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { runCampaign } from './campaign-runner.ts';
//! ```

/// Import filesystem calls for campaign directories and exit records.
use std::fs;
/// Import shared references for the production runtime adapters.
use std::sync::Arc;

/// Import the prepared attempt input and opener.
use crate::campaign_files_attempt::{
    PrepareAttemptInput,
    prepare_attempt,
};
/// Import the campaign builders and guards shared with the one-pass path.
use crate::campaign_files_build::{
    ExitRecordInput,
    campaign_failure_message,
    exit_record,
    is_content_addressed_id,
    skip_baseline_arguments,
};
/// Import the concrete campaign file failure and attempt preparation.
use crate::campaign_files_errors::CampaignFilesError;
/// Import the concrete campaign claim lock.
use crate::campaign_files_lock::{
    CampaignLock,
    acquire_campaign_lock,
};
/// Import the record failure and report composition helpers.
use crate::campaign_record_error::CampaignRecordError;
/// Import ordered JSON values and the evidence writer.
use crate::campaign_record_json::JsValue;
/// Import the evidence JSON writer.
use crate::campaign_record_json_write::evidence_json;
/// Import the Node-compatible path join and JavaScript trim.
use crate::campaign_record_path::join_path;
/// Import the report composition and cumulative status helpers.
use crate::campaign_record_report::{
    compose_report,
    cumulative_status,
};
/// Import the runtime container pass executor.
use crate::campaign_runtime_container::execute_pass;
/// Import the runtime adapters and Podman call helper.
use crate::campaign_runtime_environment::{
    CampaignRuntime,
    DiagnosticSink,
    InstalledToolPathSource,
    ProgramRunner,
    SharedProgramRunner,
    StandardErrorDiagnostics,
    TerminationSignals,
    run_podman_with,
};
/// Import the runtime failure wrapper.
use crate::campaign_runtime_error::CampaignRuntimeError;
/// Import the production signal adapter.
use crate::campaign_runtime_process_signals::SystemTerminationSignals;
/// Import the boxed future type of the executor trait.
use crate::mutation_plan_campaign_definition::BoxFuture;
/// Import the product campaign definition.
use crate::mutation_plan_campaign_definition::CampaignDefinition;
/// Import the existing campaign lock guard trait and lock acquisition.
use crate::mutation_plan_campaign_key_parts::CampaignLockGuard;
/// Import the pass executor and lock guard trait.
use crate::mutation_plan_campaign_pass_one::PassExecutor;
/// Import the pass request and result records.
use crate::mutation_plan_campaign_pass_one::{
    PassRunRequest,
    PassRunResult,
};
/// Import the two-pass orchestrator and its integration trait.
use crate::mutation_plan_campaign_passes::{
    TwoPassesIntegration,
    run_two_passes,
};
/// Import the program failure variants for error mapping.
use crate::mutation_units_failure::MutationUnitsError;
/// Import the JavaScript-compatible output trim helper.
use monochromatic_javascript_text::trim_javascript as javascript_trim;

/// What:
///  `IMAGE_INSPECT_FORMAT` asks Podman for the full tested image ID.
/// Why:
///  The campaign binds its evidence to one content-addressed snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['image', 'inspect', definition.testImage, '--format', '{{.Id}}']
/// ```
const IMAGE_INSPECT_FORMAT: &str = "{{.Id}}";

/// What:
///  `EXIT_RECORD_FILE_NAME` is the campaign exit record written after report composition.
/// Why:
///  The next run and a person read the whole campaign status from this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(attempt.evidence, 'exit.json')
/// ```
const EXIT_RECORD_FILE_NAME: &str = "exit.json";

/// What:
///  `CONTAINER_NAME_PREFIX` starts every one-pass campaign container name.
/// Why:
///  An orphan left by a killed run carries the campaign key in this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `cargo-mutants-${attempt.key}`
/// ```
const CONTAINER_NAME_PREFIX: &str = "cargo-mutants-";

/// What:
///  `production_campaign_runtime()` builds the real program,
///  signal,
///  tool path and diagnostic adapters.
/// Why:
///  Callers without test injection run the same code path as the fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { runner: runCaptured, signals: process, toolPath: installedToolPath, diagnostics: console.error }
/// ```
pub fn production_campaign_runtime() -> CampaignRuntime {
    // What: Construct the production runtime from the installed adapters.
    // Why:  Real runs use the shared supervisor and process signals.
    return CampaignRuntime::new(
        Arc::new(SharedProgramRunner) as Arc<dyn ProgramRunner>,
        Arc::new(SystemTerminationSignals) as Arc<dyn TerminationSignals>,
        InstalledToolPathSource::Process,
        Arc::new(StandardErrorDiagnostics) as Arc<dyn DiagnosticSink>,
    );
}

/// What:
///  `run_campaign_with` runs one campaign with injected runtime adapters.
///       The disposable build context is removed when the run ends.
/// Why:
///  The runner resolves the tested image,
///  checks the baseline proof rule,
///  runs one or two passes and records the composite status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runCampaign(definition);
/// ```
pub async fn run_campaign_with(
    definition: &CampaignDefinition,
    runtime: &CampaignRuntime,
) -> Result<(), CampaignRuntimeError> {
    // What: Create the scratch base and disposable build context.
    // Why:  The context holds the tool and Containerfile until every pass ends.
    fs::create_dir_all(definition.scratch_base.as_str())?;
    let context = tempfile::Builder::new()
        .prefix(definition.context_prefix.as_str())
        .tempdir_in(definition.scratch_base.as_str())?;
    let context_path: String = context.path().to_string_lossy().into_owned();
    // What: Create the evidence root tree.
    // Why:  The first campaign can create its evidence directory below it.
    fs::create_dir_all(definition.evidence_root.as_str())?;
    // What: Inspect the tested image tag for its full content-addressed ID.
    // Why:  The ID binds the campaign key and container base to one snapshot.
    let inspect_arguments: Vec<String> = vec![
        String::from("image"),
        String::from("inspect"),
        definition.test_image.clone(),
        String::from("--format"),
        String::from(IMAGE_INSPECT_FORMAT),
    ];
    let inspected = run_podman_with(runtime, inspect_arguments.as_slice(), true, false).await?;
    let base_image: String = String::from(javascript_trim(inspected.stdout.as_str()));
    // What: Refuse a short or malformed image ID with the product hint.
    // Why:  An inexact snapshot would share evidence with another source state.
    if !is_content_addressed_id(base_image.as_str()) {
        return Err(CampaignRuntimeError::tooling(format!(
            "Test image did not resolve to a full content-addressed image ID{}.",
            definition.test_image_hint
        )));
    }
    // What: Ask the product for proof that the tested image passed the suite.
    // Why:  A proof skips the baseline run and is required for two passes.
    let baseline_proof: Option<String> = match definition.hooks.as_ref() {
        Some(hooks) => hooks
            .baseline_proof(base_image.as_str())
            .await
            .into_iter()
            .next(),
        None => None,
    };
    // What: Record the baseline decision in structured logs.
    // Why:  A person can tell whether the baseline ran or was skipped and why.
    match &baseline_proof {
        Some(proof) => {
            tracing::info!(
                proof = proof.as_str(),
                "Baseline: skipped, because the proof says this image already passed the whole suite."
            );
        }
        None => {
            if definition.hooks.is_some() {
                tracing::info!(
                    "Baseline: run, because no gate evidence proves this image already passed the whole suite."
                );
            }
        }
    }
    // What: Refuse a two-pass campaign without baseline proof.
    // Why:  Pass 1 only runs a filtered baseline and pass 2 may never run.
    if definition.pass_one.is_some() && baseline_proof.is_none() {
        return Err(CampaignRuntimeError::tooling(format!(
            "A two-pass campaign needs proof that the whole suite already passed on this image, at limits no larger than this campaign's: pass 1 runs only a filtered baseline, and pass 2 may never run, so nothing else would check the whole suite{}.",
            definition.test_image_hint
        )));
    }
    // What: Dispatch a two-pass campaign through the existing pass orchestrator.
    // Why:  Both passes share one lock,
    //  report and exit record.
    if definition.pass_one.is_some() {
        let mut integration = RuntimePassIntegration {
            runtime,
        };
        return run_two_passes(
            definition,
            context_path.as_str(),
            base_image.as_str(),
            baseline_proof.as_deref(),
            &mut integration,
        )
        .await
        .map_err(CampaignRuntimeError::from);
    }
    // What: Prepare the one-pass campaign attempt and lock it.
    // Why:  Earlier scored mutants are seeded and one live run holds the directory.
    let attempt_input: PrepareAttemptInput<'_> = PrepareAttemptInput {
        evidence_root: definition.evidence_root.as_str(),
        evidence_prefix: definition.evidence_prefix.as_str(),
        base_image: base_image.as_str(),
        command: definition.command.as_slice(),
        key_parts: definition.key_parts.as_slice(),
    };
    let prepared = prepare_attempt(&attempt_input)?;
    // What: Apply the baseline proof decision to the container command.
    // Why:  The campaign key still binds the original baseline-run command.
    let container_command: Vec<String> = match baseline_proof.as_ref() {
        Some(_proof) => skip_baseline_arguments(definition.command.as_slice())?,
        None => definition.command.clone(),
    };
    // What: Build the named request for this pass container.
    // Why:  The executor receives the attempt paths,
    //  seeded count and container name together.
    let container_name: String = format!("{CONTAINER_NAME_PREFIX}{}", prepared.key);
    let request: PassRunRequest<'_> = PassRunRequest {
        definition,
        context_path: context_path.as_str(),
        base_image: base_image.as_str(),
        baseline_proof: baseline_proof.as_deref(),
        command: container_command.as_slice(),
        evidence: prepared.evidence.as_str(),
        report_directory: prepared.report_directory.as_str(),
        seeded_mutants: prepared.seeded_mutants,
        container_name: container_name.as_str(),
        pass: None,
    };
    // What: Run the pass container through the concrete executor.
    // Why:  Its result status can mean missed mutants rather than a failure.
    let result = execute_pass(&request, runtime).await?;
    // What: Compose the report over every attempt of this campaign.
    // Why:  Earlier attempts and their outcomes decide the whole status.
    let names = compose_report(prepared.evidence.as_str(), None)?;
    let status: i32 = cumulative_status(result.status, &names);
    // What: Build the ordered exit record fields.
    // Why:  Captured records keep status,
    //  signal,
    //  copied flag,
    //  attempt and skipped count.
    let status_value: JsValue = JsValue::number_from_integer(i64::from(status));
    let signal_value: Option<JsValue> = if result.signal.is_empty() {
        None
    } else {
        Some(JsValue::string(result.signal.as_str()))
    };
    let exit_record_value = exit_record(&ExitRecordInput {
        status: Some(&status_value),
        signal: signal_value.as_ref(),
        report_copied: true,
        report_copy_error: None,
        attempt: Some(prepared.number as u64),
        skipped_mutants: Some(prepared.seeded_mutants as u64),
        passes: None,
    });
    // What: Write `exit.json` below the evidence directory.
    // Why:  Evidence is preserved even when missed mutants end the campaign nonzero.
    let exit_path: String = join_path(prepared.evidence.as_str(), EXIT_RECORD_FILE_NAME);
    let exit_text: String = evidence_json(&JsValue::object(exit_record_value));
    fs::write(exit_path.as_str(), exit_text)?;
    // What: Refuse a nonzero cumulative campaign status.
    // Why:  Missed or timed-out mutants are reported with the captured failure sentence.
    if status != 0 {
        return Err(CampaignRuntimeError::tooling(campaign_failure_message(
            status,
            true,
            prepared.evidence.as_str(),
        )));
    }
    // What: Run the product's after-report hook when one is present.
    // Why:  A product checks its evidence once the campaign passed.
    if let Some(hooks) = definition.hooks.as_ref()
        && let Err(message) = hooks.after_report(prepared.evidence.as_str()).await
    {
        return Err(CampaignRuntimeError::tooling(message));
    }
    return Ok(());
}

/// What:
///  `run_campaign(definition)` runs a campaign with production adapters.
/// Why:
///  This is the production entry point corresponding to `runCampaign`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runCampaign(definition);
/// ```
pub async fn run_campaign(definition: &CampaignDefinition) -> Result<(), CampaignRuntimeError> {
    // What: Build the real runtime adapters.
    // Why:  Production runs use the shared supervisor and process signals.
    let runtime: CampaignRuntime = production_campaign_runtime();
    // What: Delegate to the injectable campaign runner.
    // Why:  Tests and production share one implementation.
    return run_campaign_with(definition, &runtime).await;
}

/// What:
///  `RuntimePassIntegration` supplies the runtime container pass and concrete campaign lock.
/// Why:
///  The existing two-pass orchestrator takes one typed integration point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { executePass, acquireLock }
/// ```
struct RuntimePassIntegration<'runtime> {
    /// Borrowed runtime adapters.
    runtime: &'runtime CampaignRuntime,
}

/// What:
///  `impl PassExecutor for RuntimePassIntegration` runs one container pass.
/// Why:
///  Pass one and pass two both call the concrete executor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// executePass(request)
/// ```
impl PassExecutor for RuntimePassIntegration<'_> {
    /// What:
    ///  Executes one pass and maps its result to the existing pass result shape.
    /// Why:
    ///  The pass orchestrator reads status and signal only.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return await executePass(request);
    /// ```
    fn execute_pass<'future>(
        &'future mut self,
        request: &'future PassRunRequest<'_>,
    ) -> BoxFuture<'future, Result<PassRunResult, CampaignRecordError>> {
        // What: Return a future owning the borrow of the runtime and request.
        // Why:  The trait returns a boxed future with the caller's lifetime.
        return Box::pin(async move {
            // What: Run the concrete container pass.
            // Why:  Its captured streams are not needed by the pass orchestrator.
            let result = execute_pass(request, self.runtime)
                .await
                .map_err(runtime_error_to_record)?;
            // What: Keep the status and signal fields the orchestrator reads.
            // Why:  The existing pass result has only those two fields.
            return Ok(PassRunResult {
                status: result.status,
                signal: result.signal,
            });
        });
    }
}

/// What:
///  `impl TwoPassesIntegration for RuntimePassIntegration` takes the real campaign lock.
/// Why:
///  Both passes share one claim file and legacy kernel lock on the evidence directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// acquireLock(evidence)
/// ```
impl TwoPassesIntegration for RuntimePassIntegration<'_> {
    /// What:
    ///  Acquires the concrete campaign lock for one evidence directory.
    /// Why:
    ///  A second live run must be refused before any pass writes evidence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await acquireCampaignLock(evidence);
    /// ```
    fn acquire_lock(
        &mut self,
        evidence: &str,
    ) -> Result<Box<dyn CampaignLockGuard>, CampaignRecordError> {
        // What: Acquire the real numbered claim and legacy kernel lock.
        // Why:  Two-pass campaigns hold this guard across both passes.
        let lock: CampaignLock = acquire_campaign_lock(evidence).map_err(files_error_to_record)?;
        // What: Shape the lock as the orchestrator's release trait.
        // Why:  Dropping the guard also releases the lock.
        return Ok(Box::new(RuntimeCampaignLockGuard {
            lock: Some(lock),
        }));
    }
}

/// What:
///  `RuntimeCampaignLockGuard` adapts the concrete campaign lock to the existing guard trait.
/// Why:
///  The two-pass orchestrator releases the claim through this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { [Symbol.asyncDispose](): Promise<void> { return lock.dispose(); } }
/// ```
struct RuntimeCampaignLockGuard {
    /// Held concrete lock until released or dropped.
    lock: Option<CampaignLock>,
}

/// What:
///  `impl CampaignLockGuard for RuntimeCampaignLockGuard` releases the concrete lock once.
/// Why:
///  The orchestrator's guard wrapper calls release when the campaign ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await lock[Symbol.asyncDispose]();
/// ```
impl CampaignLockGuard for RuntimeCampaignLockGuard {
    /// What:
    ///  Releases the held campaign lock.
    /// Why:
    ///  A refused release reaches the orchestrator as a record error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await lock.release();
    /// ```
    fn release(&mut self) -> Result<(), CampaignRecordError> {
        // What: Take the lock out so a second release does nothing.
        // Why:  Release is idempotent.
        let Some(mut held) = self.lock.take() else {
            return Ok(());
        };
        // What: Release the claim and map its failure.
        // Why:  The orchestrator reports record errors unchanged.
        return held.release().map_err(files_error_to_record);
    }
}

/// What:
///  `files_error_to_record` maps a campaign file failure into the record error type.
/// Why:
///  The existing two-pass integration trait returns the record error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw error;
/// ```
fn files_error_to_record(error: CampaignFilesError) -> CampaignRecordError {
    // What: Match the three campaign file failure branches.
    // Why:  Record failures move unchanged while tooling and claim failures keep their sentences.
    return match error {
        CampaignFilesError::Record(record) => record,
        CampaignFilesError::Tooling(tooling) => CampaignRecordError::Tooling(tooling.to_string()),
        CampaignFilesError::Claim(claim) => {
            if claim.name() == "CargoMutantsToolingError" {
                CampaignRecordError::Tooling(claim.to_string())
            } else {
                CampaignRecordError::Io(std::io::Error::other(format!("{}: {claim}", claim.name())))
            }
        }
    };
}

/// What:
///  `runtime_error_to_record` maps a runtime failure into the existing record error type.
/// Why:
///  The pass executor trait already returns the record error for two-pass orchestration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw error;
/// ```
fn runtime_error_to_record(error: CampaignRuntimeError) -> CampaignRecordError {
    // What: Match each runtime failure branch.
    // Why:  Tooling messages stay exact while program failures name their error class.
    return match error {
        CampaignRuntimeError::Tooling(message) => CampaignRecordError::Tooling(message),
        CampaignRuntimeError::Files(files) => files_error_to_record(files),
        CampaignRuntimeError::Record(record) => record,
        CampaignRuntimeError::Unexpected {
            name,
            message,
        } => CampaignRecordError::Io(std::io::Error::other(format!("{name}: {message}"))),
        CampaignRuntimeError::Program(program) => match program {
            MutationUnitsError::Tooling(tooling) => {
                CampaignRecordError::Tooling(String::from(tooling.message()))
            }
            MutationUnitsError::Unexpected {
                name,
                message,
            } => CampaignRecordError::Io(std::io::Error::other(format!("{name}: {message}"))),
        },
    };
}
