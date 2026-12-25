//! What:
//!  Runs a two-pass campaign in one evidence directory and keeps one composed report.
//! Why:
//!  Pass 1 runs only tests reaching the mutated files,
//!  and pass 2 runs the whole suite only on the survivors pass 1 missed or timed out.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { runTwoPasses } from './campaign-passes.ts';
//! ```

/// What:
///  `CampaignRecordError` is the shared failure type returned by this orchestration.
/// Why:
///  Record and filesystem failures keep their captured error classes and codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
use crate::campaign_record_error::CampaignRecordError;
/// What:
///  The ledger reader lists scored names,
///  and the report reader composes pass reports.
/// Why:
///  Pass 2 skips names pass 2 already scored and composes one report over both passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // readScoredNames, composeReport, cumulativeStatus
/// ```
use crate::campaign_record_ledger::read_scored_names;
/// What:
///  The pass-one directory name and pass mode are shared with pass execution and identity records.
/// Why:
///  Both passes share the campaign evidence directory and its two-pass identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // passOneDirectoryName, passes: 2
/// ```
use crate::campaign_record_passes::CampaignPasses;
/// What:
///  `open_attempt` creates pass 2's next attempt,
///  and `open_campaign` holds the one campaign lock,
///  `join_path` builds the pass-1 directory path.
/// Why:
///  One claim covers both passes and pass 2 seeds the next attempt directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // openCampaign, openAttempt, join
/// ```
use crate::campaign_record_path::join_path;
/// Import the report composition and cumulative status helpers.
use crate::campaign_record_report::{
    compose_report,
    cumulative_status,
};
/// Import the already ported attempt opener.
use crate::campaign_record_resume::open_attempt;
/// What:
///  `ScoredNames` and `scored_count` are the typed outcome lists and their total.
/// Why:
///  Pass 2 inherits pass 1's caught and unviable names and reports scored counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type ScoredNames, scoredCount
/// ```
use crate::campaign_record_scored_names::{
    ScoredNames,
    scored_count,
};
/// What:
///  `CargoMutantsToolingError` is the error returned by the baseline command rewrite.
/// Why:
///  Its message becomes the shared record error when the rewrite refuses a command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // CargoMutantsToolingError
/// ```
use crate::mutation_arguments_error::CargoMutantsToolingError;
/// What:
///  `BoxFuture` and `CampaignDefinition` carry the product definition and asynchronous hooks.
/// Why:
///  The campaign's names,
///  commands,
///  key parts and post-report hook come from the definition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type CampaignDefinition
/// ```
use crate::mutation_plan_campaign_definition::CampaignDefinition;
/// What:
///  `CampaignLockGuard` is the guard returned by the injected campaign lock.
/// Why:
///  The shared campaign lock helper is outside this pure group and is supplied through the integration trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type CampaignLockGuard
/// ```
use crate::mutation_plan_campaign_key_parts::{
    CampaignLockGuard,
    OpenCampaignInput,
    open_campaign,
};
/// What:
///  `with_baseline` applies the baseline proof decision to each pass's command.
/// Why:
///  With a proof both passes run `--baseline skip`;
///  without one they keep the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // withBaseline(command)
/// ```
use crate::mutation_plan_campaign_pass_commands::with_baseline;
/// What:
///  The pass record helpers build survivors,
///  two-pass exit records and failure text.
/// Why:
///  The orchestrator uses these pure builders instead of repeating record layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // survivorsOf, unscoredSurvivors, writeTwoPassExitRecord, campaignFailureMessage
/// ```
use crate::mutation_plan_campaign_pass_records::{
    TwoPassExitFacts,
    campaign_failure_message,
    survivors_of,
    unscored_survivors,
    write_two_pass_exit_record,
};
/// What:
///  The pass-one runner returns pass 1's names,
///  attempt and optional failure.
/// Why:
///  Pass 2 starts only after pass 1 finished and scores its missed or timed-out survivors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // runPassOne
/// ```
use crate::mutation_plan_campaign_pass_one::{
    PassExecutor,
    PassOneInput,
    PassOutcome,
    PassRunRequest,
    PassRunResult,
    run_pass_one,
};
/// What:
///  `std::fs` creates pass 1's evidence directory.
/// Why:
///  Pass 1 lives in its own `pass-1` directory below the campaign evidence directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { mkdir, writeFile } from 'node:fs/promises';
/// ```
use std::fs;

/// What:
///  `PASS_ONE_DIRECTORY_NAME` is the directory below campaign evidence that holds pass 1.
/// Why:
///  Pass 1 is an ordinary campaign in its own directory and container name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const passOneDirectoryName = 'pass-1';
/// ```
pub const PASS_ONE_DIRECTORY_NAME: &str = "pass-1";

/// What:
///  `TwoPassesIntegration` supplies the shared campaign lock and container executor to `run_two_passes`.
///       Its methods box futures because execution and lock release are asynchronous in the full runner
///  (sibling concrete executor types would tie every caller to one implementation).
/// Why:
///  The campaign lock and container calls are shared helpers outside this pure group,
///  so the orchestrator takes them through one typed integration point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TwoPassesIntegration = {
///   acquireLock(evidence: string): Promise<CampaignLockGuard>;
///   executePass(request): Promise<PodmanResult>;
/// };
/// ```
pub trait TwoPassesIntegration: PassExecutor {
    /// Take the campaign lock for an evidence directory.
    fn acquire_lock(
        &mut self,
        evidence: &str,
    ) -> Result<Box<dyn CampaignLockGuard>, CampaignRecordError>;
}

/// What:
///  `PassTwoOutcome` records what pass 2 did in this invocation.
///       `Option` marks absent result and attempt when pass 2 did not run.
/// Why:
///  The exit record reports whether pass 2 ran and which attempt it used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassTwoOutcome = { result?: PodmanResult; attempt?: { number: number; seededMutants: number } };
/// ```
#[derive(Default)]
struct PassTwoOutcome {
    /// Container result when pass 2 ran.
    result: Option<PassRunResult>,
    /// Attempt number and seeded count when pass 2 ran.
    attempt: Option<(usize, usize)>,
}

/// What:
///  `map_rewrite_error` converts a command rewrite refusal into the shared record error.
/// Why:
///  `run_two_passes` reports baseline rewrite failures as tooling errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // catch (error) { throw new CargoMutantsToolingError(error.message); }
/// ```
fn map_rewrite_error(error: CargoMutantsToolingError) -> CampaignRecordError {
    // What: Wrap the message in the shared tooling variant.
    // Why:  The record error keeps the tooling class name and exact sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new CargoMutantsToolingError(error.message);
    // ```
    return CampaignRecordError::Tooling(String::from(error.message()));
}

/// What:
///  `run_pass_two` opens pass 2's attempt and asks the integration to execute pass 2.
///       `definition` and commands are borrowed and inputs copied into the request.
/// Why:
///  Pass 2 runs the whole suite on pass 1's survivors and seeds pass 1's caught and unviable names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attempt = await openAttempt({ evidence, inherited: { caught: passOneNames.caught, missed: [], timeout: [], unviable: passOneNames.unviable } });
/// const result = await executePass({ ..., pass: 2 });
/// ```
async fn run_pass_two<Integration>(
    definition: &CampaignDefinition,
    context_path: &str,
    base_image: &str,
    command: &[String],
    baseline_proof: Option<&str>,
    key: &str,
    evidence: &str,
    pass_one_names: &ScoredNames,
    integration: &mut Integration,
) -> Result<PassTwoOutcome, CampaignRecordError>
where
    Integration: TwoPassesIntegration,
{
    // What: Build the inherited names pass 2 leaves out.
    // Why:  Pass 2 skips pass 1's caught and unviable mutants and its own earlier scored names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inherited = { caught: passOneNames.caught, missed: [], timeout: [], unviable: passOneNames.unviable };
    // ```
    let inherited: ScoredNames = ScoredNames {
        caught: pass_one_names.caught.clone(),
        missed: Vec::new(),
        timeout: Vec::new(),
        unviable: pass_one_names.unviable.clone(),
    };
    // What: Open pass 2's next attempt under the campaign evidence directory.
    // Why:  The attempt seeds every earlier scored name and supplies the report directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempt = await openAttempt({ evidence, inherited });
    // ```
    let attempt = open_attempt(evidence, Some(&inherited))?;
    // What: Build the container name for pass 2.
    // Why:  Pass 2's container name has no pass-one suffix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const containerName = `cargo-mutants-${key}`;
    // ```
    let container_name: String = format!("cargo-mutants-{key}");
    // What: Build the typed request for pass 2's container.
    // Why:  The executor receives the whole-suite command,
    //  baseline decision,
    //  attempt directory and pass number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = { definition, contextPath, baseImage, baselineProof, command, evidence, reportDirectory: attempt.reportDirectory, seededMutants: attempt.seededMutants, containerName, pass: 2 };
    // ```
    let request: PassRunRequest<'_> = PassRunRequest {
        definition,
        context_path,
        base_image,
        baseline_proof,
        command,
        evidence,
        report_directory: &attempt.report_directory,
        seeded_mutants: attempt.seeded_mutants,
        container_name: &container_name,
        pass: Some(CampaignPasses::Two),
    };
    // What: Execute pass 2 through the typed integration point.
    // Why:  The container step runs outside this pure group.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = await executePass(request);
    // ```
    let result: PassRunResult = integration.execute_pass(&request).await?;
    // What: Return pass 2's container result and attempt record.
    // Why:  The campaign exit record reports both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { attempt: { number: attempt.number, seededMutants: attempt.seededMutants }, result };
    // ```
    return Ok(PassTwoOutcome {
        result: Some(result),
        attempt: Some((attempt.number, attempt.seeded_mutants)),
    });
}

/// What:
///  `run_two_passes` runs both passes of a two-pass campaign and keeps one report and exit record.
///       Borrowed definition and paths avoid owning the product definition;
///  `integration` supplies lock and container execution.
/// Why:
///  Pass 1 catches or finds unviable mutants and pass 2 sees only the survivors,
///  with the report and exit status covering both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runTwoPasses({ definition, contextPath, baseImage, baselineProof });
/// ```
pub async fn run_two_passes<Integration>(
    definition: &CampaignDefinition,
    context_path: &str,
    base_image: &str,
    baseline_proof: Option<&str>,
    integration: &mut Integration,
) -> Result<(), CampaignRecordError>
where
    Integration: TwoPassesIntegration,
{
    // What: Read pass 1's command from the definition or refuse its absence.
    // Why:  A two-pass campaign needs a filtered command for pass 1.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (definition.passOne === undefined) throw new CargoMutantsToolingError('runTwoPasses needs a pass-1 command in the campaign definition.');
    // ```
    let pass_one_definition = match &definition.pass_one {
        Some(pass_one) => pass_one,
        None => {
            return Err(CampaignRecordError::Tooling(String::from(
                "runTwoPasses needs a pass-1 command in the campaign definition.",
            )));
        }
    };
    // What: Apply the baseline decision to pass 1's command.
    // Why:  A proof skips the baseline in pass 1 as well as pass 2.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const passOneCommand = withBaseline(definition.passOne.command);
    // ```
    let pass_one_command: Vec<String> =
        with_baseline(&pass_one_definition.command, baseline_proof).map_err(map_rewrite_error)?;
    // What: Apply the baseline decision to pass 2's command.
    // Why:  Both passes share the product's proof decision.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const passTwoCommand = withBaseline(definition.command);
    // ```
    let pass_two_command: Vec<String> =
        with_baseline(&definition.command, baseline_proof).map_err(map_rewrite_error)?;
    // What: Open the campaign evidence directory and hold its one claim for both passes.
    // Why:  Both passes share the identity,
    //  key and lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await using campaign = await openCampaign({ evidenceRoot, evidencePrefix, baseImage, command, keyParts, passes: 2 });
    // ```
    let open_input: OpenCampaignInput<'_> = OpenCampaignInput {
        evidence_root: &definition.evidence_root,
        evidence_prefix: &definition.evidence_prefix,
        base_image,
        command: &definition.command,
        key_parts: &definition.key_parts,
        passes: CampaignPasses::Two,
    };
    let campaign = open_campaign(&open_input, |evidence| {
        return integration.acquire_lock(evidence);
    })?;
    // What: Build pass 1's evidence directory below the campaign directory.
    // Why:  Pass 1 is an ordinary campaign in the `pass-1` directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const passOneEvidence = join(campaign.evidence, passOneDirectoryName);
    // ```
    let pass_one_evidence: String = join_path(&campaign.evidence, PASS_ONE_DIRECTORY_NAME);
    // What: Create pass 1's evidence directory tree.
    // Why:  Its first attempt needs the directory to exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(passOneEvidence, { recursive: true });
    // ```
    fs::create_dir_all(&pass_one_evidence).map_err(CampaignRecordError::Io)?;
    // What: Build pass 1's container name with the pass-one suffix.
    // Why:  Pass 1's container is named by the campaign key and the pass-one directory name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const passOneContainerName = `cargo-mutants-${campaign.key}-pass-1`;
    // ```
    let pass_one_container_name: String =
        format!("cargo-mutants-{}-{PASS_ONE_DIRECTORY_NAME}", campaign.key);
    // What: Run pass 1 unless an earlier invocation finished it.
    // Why:  It scores the filtered suite and reports its survivors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const one = await runPassOne({ ..., containerName: `cargo-mutants-${campaign.key}-${passOneDirectoryName}`, passOneEvidence });
    // ```
    let one: PassOutcome = run_pass_one(
        &PassOneInput {
            definition,
            context_path,
            base_image,
            command: &pass_one_command,
            baseline_proof,
            container_name: &pass_one_container_name,
            pass_one_evidence: &pass_one_evidence,
        },
        integration,
    )
    .await?;
    // What: List pass 1's missed then timed-out mutants.
    // Why:  Those are the only mutants pass 2 scores.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const survivors = [...one.names.missed, ...one.names.timeout];
    // ```
    let survivors: Vec<String> = survivors_of(&one.names);
    // What: Read every name pass 2 scored in earlier invocations.
    // Why:  A rerun of pass 2 leaves out what it already scored.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const twoBefore = await readScoredNames(campaign.evidence);
    // ```
    let two_before: ScoredNames = read_scored_names(&campaign.evidence)?;
    // What: Filter survivors no pass-2 attempt scored, none when pass 1 did not finish.
    // Why:  Pass 2 starts only when pass 1 finished and new survivors remain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unscored = one.failure === undefined ? survivors.filter((name) => !twoScored.has(name)) : [];
    // ```
    let unscored: Vec<String> = if one.failure.is_none() {
        unscored_survivors(&survivors, &two_before)
    } else {
        Vec::new()
    };
    // What: Log how many mutants each pass handles.
    // Why:  The captured runner prints one summary line per invocation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(`Pass 1: ...`);
    // ```
    tracing::info!(
        "Pass 1: {} mutants scored, {} missed or timed out; pass 2 scores {} of them with the whole suite.",
        scored_count(&one.names),
        survivors.len(),
        unscored.len()
    );
    // What: Run pass 2 when pass 1 finished and unscored survivors remain.
    // Why:  No survivor means no pass-2 container starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const two = unscored.length === 0 ? {} : await runPassTwo({ ... });
    // ```
    let two: PassTwoOutcome = if unscored.is_empty() {
        PassTwoOutcome::default()
    } else {
        run_pass_two(
            definition,
            context_path,
            base_image,
            &pass_two_command,
            baseline_proof,
            &campaign.key,
            &campaign.evidence,
            &one.names,
            integration,
        )
        .await?
    };
    // What: Compose the campaign report over pass 1 and pass 2 attempts.
    // Why:  The report lists every mutant with the later pass's outcome where scored.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = await composeReport({ evidence: campaign.evidence, earlier: passOneEvidence });
    // ```
    let names: ScoredNames = compose_report(&campaign.evidence, Some(&pass_one_evidence))?;
    // What: Compute the campaign exit status or keep pass 1's failure status.
    // Why:  A timeout in either pass wins over missed mutants,
    //  while a stopped pass 1 keeps its own status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = one.failure === undefined ? cumulativeStatus({ attemptStatus: two.result?.status ?? 0, names }) : one.failure.status;
    // ```
    let status: i32 = match &one.failure {
        Some(failure) => failure.status,
        None => {
            let attempt_status: i32 = match &two.result {
                Some(result) => result.status,
                None => 0,
            };
            cumulative_status(attempt_status, &names)
        }
    };
    // What: Choose the signal that ended the last container.
    // Why:  Pass 2's signal wins when pass 2 ran; otherwise pass 1's failure signal applies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const signal = two.result?.signal ?? one.failure?.signal ?? '';
    // ```
    let signal: String = match (&two.result, &one.failure) {
        (Some(result), _) => result.signal.clone(),
        (None, Some(failure)) => failure.signal.clone(),
        (None, None) => String::new(),
    };
    // What: Record pass counts before moving the outcome structures.
    // Why:  The exit record needs both pass summaries and the whole status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // counts already read from one.names and survivors
    // ```
    let facts: TwoPassExitFacts = TwoPassExitFacts {
        status,
        signal,
        attempt: two.attempt,
        pass_one_finished: one.failure.is_none(),
        pass_one_attempt: one.attempt,
        pass_one_scored: scored_count(&one.names),
        pass_one_survivors: survivors.len(),
        pass_two_ran: two.result.is_some(),
        unscored_survivors: if one.failure.is_none() {
            Some(unscored.len())
        } else {
            None
        },
    };
    // What: Write the campaign exit record even when mutants were missed.
    // Why:  Evidence and status stay readable after a nonzero campaign.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(join(campaign.evidence, 'exit.json'), evidenceJson(exitRecord({ status, signal, reportCopied: true, ... })));
    // ```
    write_two_pass_exit_record(&campaign.evidence, &facts)?;
    // What: Refuse a nonzero campaign status with the captured failure message.
    // Why:  Missed or timed-out mutants and a stopped pass 1 end the campaign nonzero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (status !== 0) throw new CargoMutantsToolingError(one.failure === undefined ? campaignFailureMessage({...}) : `Pass 1 ...`);
    // ```
    if status != 0 {
        let message: String = match &one.failure {
            None => campaign_failure_message(status, true, &campaign.evidence),
            Some(_failure) => format!(
                "Pass 1 of the mutation campaign did not finish (status {status}); {}",
                campaign_failure_message(status, true, &pass_one_evidence)
            ),
        };
        return Err(CampaignRecordError::Tooling(message));
    }
    // What: Call the product's after-report hook when one is supplied.
    // Why:  A product checks its evidence directory once the campaign passed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await definition.afterReport?.(campaign.evidence);
    // ```
    if let Some(hooks) = &definition.hooks {
        // What: Await the product hook's result.
        // Why:  A hook failure becomes the campaign's tooling error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await definition.afterReport?.(campaign.evidence);
        // ```
        match hooks.after_report(&campaign.evidence).await {
            Ok(()) => {}
            Err(message) => return Err(CampaignRecordError::Tooling(message)),
        }
    }
    // What: Return success after both passes and any hook completed.
    // Why:  Callers see no error only when the whole campaign passed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}
