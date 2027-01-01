//! What:
//!  Runs pass 1 of a two-pass campaign and records its exit status.
//! Why:
//!  Pass 1 is an ordinary resumable campaign in its `pass-1` directory,
//!  and pass 2 starts only when pass 1 scored every mutant it listed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { runPassOne } from './campaign-pass-one.ts';
//! ```

/// What:
///  The constants name the report directory and the missed and timeout statuses.
/// Why:
///  Finishing statuses and report paths share one spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { missedExitStatus, timeoutExitStatus } from './constants.ts';
/// ```
use crate::campaign_record_constants::{
    MISSED_EXIT_STATUS,
    TIMEOUT_EXIT_STATUS,
};
/// What:
///  `CampaignRecordError` is the shared failure type returned by record and report operations.
/// Why:
///  Filesystem and JSON failures keep the Node error names and codes captured earlier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
use crate::campaign_record_error::CampaignRecordError;
/// What:
///  `read_json_value` reads `exit.json` with the shared parse error classification.
/// Why:
///  A torn or absent exit record means the pass did not finish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(await readFile(join(evidence, 'exit.json'), 'utf8'));
/// ```
use crate::campaign_record_files::read_json_value;
/// What:
///  `JsObject`,
///  `JsValue` and `evidence_json` write the ordered exit record.
/// Why:
///  `exit.json` bytes and field order are part of the captured behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // evidenceJson(exitRecord({ status, signal, reportCopied: true, attempt, skippedMutants }));
/// ```
use crate::campaign_record_json::{
    JsObject,
    JsValue,
};
/// Import the evidence writer that adds the trailing newline.
use crate::campaign_record_json_write::evidence_json;
/// What:
///  Each pass opens the next attempt,
///  composes reports,
///  reads scored names and counts them.
/// Why:
///  Pass 1's outcome and exit record derive from those captured record operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // openAttempt, composeReport, cumulativeStatus, plannedMutantCount, readScoredNames, scoredCount
/// ```
use crate::campaign_record_ledger::read_scored_names;
/// What:
///  `CampaignPasses` names the one-pass and two-pass mode recorded in the pass request.
/// Why:
///  Pass 1 passes the one value and pass 2 the two value to execution and manifests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // pass: 1
/// ```
use crate::campaign_record_passes::CampaignPasses;
/// What:
///  `join_path` builds the `exit.json` path below a pass evidence directory.
/// Why:
///  Record paths use the captured Node path join behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // join(evidence, 'exit.json');
/// ```
use crate::campaign_record_path::join_path;
/// Import the report composition and cumulative status helpers.
use crate::campaign_record_report::{
    compose_report,
    cumulative_status,
    planned_mutant_count,
};
/// Import the already ported attempt opener.
use crate::campaign_record_resume::open_attempt;
/// Import the scored names type and their total counter.
use crate::campaign_record_scored_names::{
    ScoredNames,
    scored_count,
};
/// What:
///  `parse_js_number` and `js_number_to_text` implement JavaScript number conversion and printing.
/// Why:
///  The status check reads `Number(parsed.status)` and array elements with JavaScript rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Number(parsed.status);
/// ```
use crate::claim_identity_number_text::{
    js_number_to_text,
    parse_js_number,
};
/// What:
///  `CampaignDefinition` is the product's campaign definition passed through to execution.
/// Why:
///  The container executor reads the product's names,
///  limits and hooks from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { CampaignDefinition } from './campaign-definition.ts';
/// ```
use crate::mutation_plan_campaign_definition::{
    BoxFuture,
    CampaignDefinition,
};
/// What:
///  `std::fs` writes the pass exit record.
/// Why:
///  `exit.json` records whether pass 1 finished and how it ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { writeFile } from 'node:fs/promises';
/// ```
use std::fs;

/// What:
///  `PassExecutor` is the typed integration point for the container pass executor.
///       Its method returns a boxed future because container execution is asynchronous (sibling synchronous closure cannot await I/O).
/// Why:
///  Pass one and pass two ask the shared runner to run one container without this group implementing Podman calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassExecutor = { executePass(input: PassRunRequest): Promise<PodmanResult> };
/// ```
pub trait PassExecutor {
    /// Run one container pass for the given request.
    fn execute_pass<'future>(
        &'future mut self,
        request: &'future PassRunRequest<'_>,
    ) -> BoxFuture<'future, Result<PassRunResult, CampaignRecordError>>;
}

/// What:
///  `EXIT_RECORD_FILE_NAME` is the file recording how a pass or campaign ended.
/// Why:
///  Pass 1 checks and writes this file below its own evidence directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(evidence, 'exit.json');
/// ```
const EXIT_RECORD_FILE_NAME: &str = "exit.json";
/// What:
///  `UNFINISHED_PASS_STATUS` is recorded when a pass exited as finished but scored fewer mutants than listed.
/// Why:
///  A later run must not treat that pass as complete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unfinishedPassStatus = 1;
/// ```
const UNFINISHED_PASS_STATUS: i32 = 1;
/// What:
///  `FINISHED_PASS_STATUSES` lists the statuses cargo-mutants exits with after scoring every mutant.
/// Why:
///  Any other status (a failed baseline or signal) means the pass cannot lead to pass 2.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finishedStatuses = new Set([0, missedExitStatus, timeoutExitStatus]);
/// ```
const FINISHED_PASS_STATUSES: [i32; 3] = [0, MISSED_EXIT_STATUS, TIMEOUT_EXIT_STATUS];

/// What:
///  `PassRunRequest` holds everything one pass hands the container executor.
///       Borrowed slices and references avoid copying the campaign definition and commands (sibling owned values would),
///  and `pass` is optional because one-pass campaigns record no pass number.
/// Why:
///  The executor is a typed integration point for the container step outside this pure group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassRunRequest = {
///   definition: CampaignDefinition; contextPath: string; baseImage: string;
///   baselineProof?: string; command: readonly string[];
///   evidence: string; reportDirectory: string; seededMutants: number;
///   containerName: string; pass?: 1 | 2;
/// };
/// ```
#[derive(Clone, Copy)]
pub struct PassRunRequest<'text> {
    /// Product campaign definition.
    pub definition: &'text CampaignDefinition,
    /// Throwaway build context directory.
    pub context_path: &'text str,
    /// Full content-addressed ID of the tested image.
    pub base_image: &'text str,
    /// Product proof that the image passed the whole suite,
    /// when the baseline skips.
    pub baseline_proof: Option<&'text str>,
    /// Command the container runs with its baseline decision applied.
    pub command: &'text [String],
    /// Evidence directory of the pass.
    pub evidence: &'text str,
    /// Report directory bind-mounted into the container.
    pub report_directory: &'text str,
    /// Mutants earlier attempts scored,
    /// which this attempt leaves out.
    pub seeded_mutants: usize,
    /// Name of the container the executor creates.
    pub container_name: &'text str,
    /// Pass number,
    /// absent for a one-pass campaign.
    pub pass: Option<CampaignPasses>,
}

/// What:
///  `PassRunResult` is how the container ended.
///       `i32` holds a process status or cargo-mutants exit code (siblings `u8` and `u32` lose negative or signal-style values),
///  and `signal` owns its text because an empty string means no signal ended it.
/// Why:
///  Exit status and signal decide the recorded status and failure message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PodmanResult = { status: number; signal: string; stdout: string; stderr: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassRunResult {
    /// Exit status of the container.
    pub status: i32,
    /// Signal that ended the container,
    /// empty when none.
    pub signal: String,
}

/// What:
///  `PassFailure` records why a pass cannot lead to the next pass.
///       `i32` matches the recorded status and `String` owns the signal text.
/// Why:
///  A later run must know a stopped or unfinished pass and rerun it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassFailure = { readonly status: number; readonly signal: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassFailure {
    /// Status recorded for the failed pass.
    pub status: i32,
    /// Signal that ended the container,
    /// empty when none.
    pub signal: String,
}

/// What:
///  `PassOutcome` holds the scored names,
///  the attempt number and the optional failure of one pass.
///       `ScoredNames` owns the four outcome lists and `Option` carries absence.
/// Why:
///  Pass 2 receives pass 1's names and knows whether pass 1 finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassOutcome = {
///   readonly names: ScoredNames;
///   readonly attempt?: number;
///   readonly failure?: { readonly status: number; readonly signal: string };
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassOutcome {
    /// Names the pass scored over all its attempts.
    pub names: ScoredNames,
    /// Attempt number that ran in this invocation,
    /// none when already finished.
    pub attempt: Option<usize>,
    /// Why the pass cannot lead to pass 2,
    /// none when it finished.
    pub failure: Option<PassFailure>,
}

/// What:
///  `PassOneInput` holds the inputs of one pass-1 run.
///       `&CampaignDefinition` borrows the product definition and the other fields borrow the run's text.
/// Why:
///  Pass 1 receives the product definition and its own evidence directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassOneInput = {
///   definition: CampaignDefinition; contextPath: string; baseImage: string;
///   containerCommand: readonly string[]; baselineProof?: string;
///   containerName: string; passOneEvidence: string;
/// };
/// ```
#[derive(Clone, Copy)]
pub struct PassOneInput<'text> {
    /// Product campaign definition.
    pub definition: &'text CampaignDefinition,
    /// Throwaway build context directory.
    pub context_path: &'text str,
    /// Full content-addressed ID of the tested image.
    pub base_image: &'text str,
    /// Pass-1 command with its baseline decision applied.
    pub command: &'text [String],
    /// Product proof that the image passed the whole suite,
    /// when the baseline skips.
    pub baseline_proof: Option<&'text str>,
    /// Name of pass 1's container.
    pub container_name: &'text str,
    /// Pass 1's evidence directory.
    pub pass_one_evidence: &'text str,
}

/// What:
///  `is_finishing_status(status: i32) -> bool` reports whether cargo-mutants finished scoring every mutant.
/// Why:
///  Only statuses zero,
///  missed and timeout can lead to pass 2.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [0, missedExitStatus, timeoutExitStatus].includes(status)
/// ```
pub fn is_finishing_status(status: i32) -> bool {
    // What: Check the status against the three finishing values.
    // Why:  A failed baseline or killed pass is not a finished scoring run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return finishedStatuses.has(status);
    // ```
    return FINISHED_PASS_STATUSES.contains(&status);
}

/// What:
///  `recorded_pass_status(status: i32, finished: bool) -> i32` chooses the status written into `exit.json`.
/// Why:
///  A finishing-looking exit that scored fewer mutants than listed is recorded as unfinished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (finished || !finishedStatuses.has(status)) ? status : unfinishedPassStatus
/// ```
pub fn recorded_pass_status(
    status: i32,
    finished: bool,
) -> i32 {
    // What: Keep the status when the pass finished or the status was not a finishing one.
    // Why:  Only a finishing exit with missing mutants becomes the unfinished status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (finished || !finishedStatuses.has(status)) ? status : unfinishedPassStatus;
    // ```
    if finished || !is_finishing_status(status) {
        return status;
    }
    return UNFINISHED_PASS_STATUS;
}

/// What:
///  `js_value_to_number(value: Option<&JsValue>) -> f64` converts one JSON value as JavaScript `Number` does.
///       `Option<&JsValue>` models a missing property as absent (sibling `JsValue::Null` is a present null).
/// Why:
///  `recordsFinishingStatus` calls `Number(parsed.status)` and accepts strings and booleans too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(value)
/// ```
fn js_value_to_number(value: Option<&JsValue>) -> f64 {
    // What: Match the JSON value kind or absence.
    // Why:  JavaScript converts each kind by its own rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (value === undefined) return NaN; ...
    // ```
    return match value {
        None => f64::NAN,
        Some(JsValue::Null) => 0.0,
        Some(JsValue::Bool(truth)) => {
            if *truth {
                1.0
            } else {
                0.0
            }
        }
        Some(JsValue::Number(number)) => number.as_f64(),
        Some(JsValue::String(text)) => parse_js_number(text),
        Some(JsValue::Array(items)) => js_array_to_number(items),
        Some(JsValue::Object(_object)) => f64::NAN,
    };
}

/// What:
///  `js_array_to_number(items: &[JsValue]) -> f64` converts a JSON array by joining its elements with commas.
/// Why:
///  `Number([])` is zero and `Number(['2'])` is two under JavaScript conversion rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(items)
/// ```
fn js_array_to_number(items: &[JsValue]) -> f64 {
    // What: Build the comma-joined string JavaScript's array-to-primitive step produces.
    // Why:  Number then parses that joined text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const joined = items.map(String).join(',');
    // ```
    let mut parts: Vec<String> = Vec::new();
    for item in items {
        // What: Convert one array element to its JavaScript string spelling.
        // Why:  Null and undefined become empty text inside join.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // parts.push(item === null ? '' : String(item));
        // ```
        let part: String = match item {
            JsValue::Null => String::new(),
            JsValue::Bool(truth) => String::from(if *truth { "true" } else { "false" }),
            JsValue::Number(number) => js_number_to_text(number.as_f64()),
            JsValue::String(text) => text.clone(),
            JsValue::Array(inner) => js_number_to_text(js_array_to_number(inner)),
            JsValue::Object(_object) => String::from("[object Object]"),
        };
        parts.push(part);
    }
    let joined: String = parts.join(",");
    return parse_js_number(&joined);
}

/// What:
///  `records_finishing_status(evidence: &str) -> bool` checks whether `exit.json` holds a finishing status.
/// Why:
///  A missing,
///  torn or foreign record means the pass did not finish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { const parsed = JSON.parse(await readFile(join(evidence, 'exit.json'), 'utf8')); return isRecord(parsed) && finishedStatuses.has(Number(parsed.status)); } catch { return false; }
/// ```
fn records_finishing_status(evidence: &str) -> bool {
    let exit_path: String = join_path(evidence, EXIT_RECORD_FILE_NAME);
    // What: Read and parse the exit record.
    // Why:  An unreadable or torn record means the pass did not finish.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = JSON.parse(await readFile(exitPath, 'utf8'));
    // ```
    let parsed: JsValue = match read_json_value(&exit_path) {
        Ok(value) => value,
        Err(parse_error) => {
            // What: Log the caught record failure and treat the pass as unfinished.
            // Why:  The TypeScript reader logs why no complete exit.json was found.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(`No complete exit.json in ${evidence}: ${String(error)}`); return false;
            // ```
            tracing::debug!(
                evidence = evidence,
                error = %parse_error,
                "no complete exit.json in pass evidence"
            );
            return false;
        }
    };
    // What: Check whether the parsed value is an object with a finishing status.
    // Why:  Arrays and primitive JSON values are not records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return isRecord(parsed) && finishedStatuses.has(Number(parsed.status));
    // ```
    return match &parsed {
        JsValue::Object(object) => {
            // What: Convert the recorded status with JavaScript Number rules.
            // Why:  The captured check uses `Number(parsed.status)`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const status = Number(object.status);
            // ```
            let status: f64 = js_value_to_number(object.get("status"));
            return status == 0.0 || status == 2.0 || status == 3.0;
        }
        _other => false,
    };
}

/// What:
///  `pass_one_finished(evidence: &str) -> Result<bool, CampaignRecordError>` tells whether an earlier run finished pass 1.
/// Why:
///  A finished pass 1 scores nothing again and starts no container.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!await recordsFinishingStatus(evidence)) return false;
/// const [planned] = await plannedMutantCount(evidence);
/// return planned !== undefined && scoredCount(await readScoredNames(evidence)) >= planned;
/// ```
pub fn pass_one_finished(evidence: &str) -> Result<bool, CampaignRecordError> {
    // What: Check whether the last exit record names a finishing status.
    // Why:  Without one the pass was cut off and must run again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!await recordsFinishingStatus(evidence)) return false;
    // ```
    if !records_finishing_status(evidence) {
        return Ok(false);
    }
    // What: Read the number of mutants the first attempt listed.
    // Why:  A finishing exit with fewer scored mutants than listed is unfinished.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [planned] = await plannedMutantCount(evidence);
    // ```
    let planned: Option<usize> = planned_mutant_count(evidence);
    let planned_count: usize = match planned {
        Some(count) => count,
        None => return Ok(false),
    };
    // What: Count every mutant the attempts of this pass scored.
    // Why:  The pass finished only when the scored count reaches the planned count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return scoredCount(await readScoredNames(evidence)) >= planned;
    // ```
    let names: ScoredNames = read_scored_names(evidence)?;
    return Ok(scored_count(&names) >= planned_count);
}

/// What:
///  `write_pass_exit_record` writes the captured `exit.json` of one pass attempt.
///       Borrowed inputs are copied into the ordered JSON record before writing.
/// Why:
///  A later run reads this record to decide whether the pass finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(join(evidence, 'exit.json'), evidenceJson(exitRecord({ status, signal, reportCopied: true, attempt, skippedMutants })));
/// ```
fn write_pass_exit_record(
    evidence: &str,
    status: i32,
    signal: &str,
    attempt: usize,
    skipped_mutants: usize,
) -> Result<(), CampaignRecordError> {
    // What: Create the ordered entry record.
    // Why:  Field order and omission match the TypeScript exitRecord helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = { status, signal, reportCopied: true, attempt, skippedMutants };
    // ```
    let mut record: JsObject = JsObject::new();
    record.set(
        String::from("status"),
        JsValue::number_from_integer(i64::from(status)),
    );
    // What: Write the signal as null when empty and as a string otherwise.
    // Why:  The TypeScript helper maps an absent signal to null.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // signal: signal === '' ? null : signal
    // ```
    let signal_value: JsValue = if signal.is_empty() {
        JsValue::Null
    } else {
        JsValue::string(signal)
    };
    record.set(String::from("signal"), signal_value);
    record.set(String::from("reportCopied"), JsValue::Bool(true));
    record.set(
        String::from("attempt"),
        JsValue::number_from_integer(attempt as i64),
    );
    record.set(
        String::from("skippedMutants"),
        JsValue::number_from_integer(skipped_mutants as i64),
    );
    // What: Render and write the record below the pass evidence directory.
    // Why:  The next invocation reads this exact JSON text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(exitPath, evidenceJson(record));
    // ```
    let text: String = evidence_json(&JsValue::object(record));
    let exit_path: String = join_path(evidence, EXIT_RECORD_FILE_NAME);
    fs::write(exit_path, text).map_err(CampaignRecordError::Io)?;
    // What: Return success after the record landed.
    // Why:  The caller can now report the pass outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///  `run_pass_one` runs pass 1 unless an earlier invocation finished it,
///  then records its exit status.
///       `input` borrows the pass inputs and `execute_pass` is the typed container execution point.
/// Why:
///  Pass 1 must score every listed mutant before pass 2 can run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runPassOne({ definition, contextPath, baseImage, containerCommand, baselineProof, containerName, passOneEvidence });
/// ```
pub async fn run_pass_one<Executor>(
    input: &PassOneInput<'_>,
    executor: &mut Executor,
) -> Result<PassOutcome, CampaignRecordError>
where
    Executor: PassExecutor,
{
    // What: Check whether an earlier run already finished this pass.
    // Why:  A finished pass starts no container and scores nothing again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (await passOneFinished(passOneEvidence)) { console.log(...); return { names: await readScoredNames(passOneEvidence) }; }
    // ```
    if pass_one_finished(input.pass_one_evidence)? {
        // What: Log that an earlier run finished the pass.
        // Why:  The captured runner explains why nothing scored.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.log('Pass 1: finished by an earlier run; it scores nothing again.');
        // ```
        tracing::info!("Pass 1: finished by an earlier run; it scores nothing again.");
        let names: ScoredNames = read_scored_names(input.pass_one_evidence)?;
        return Ok(PassOutcome {
            names,
            attempt: None,
            failure: None,
        });
    }
    // What: Open the next attempt of pass 1.
    // Why:  The container writes its report into this attempt's report directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempt = await openAttempt({ evidence: passOneEvidence });
    // ```
    let attempt = open_attempt(input.pass_one_evidence, None)?;
    // What: Build the typed request for the container executor.
    // Why:  The executor starts pass 1 with its command,
    //  baseline decision,
    //  attempt directory and container name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = { definition, contextPath, baseImage, baselineProof, command: containerCommand, attempt, containerName, pass: 1 };
    // ```
    let request: PassRunRequest<'_> = PassRunRequest {
        definition: input.definition,
        context_path: input.context_path,
        base_image: input.base_image,
        baseline_proof: input.baseline_proof,
        command: input.command,
        evidence: input.pass_one_evidence,
        report_directory: &attempt.report_directory,
        seeded_mutants: attempt.seeded_mutants,
        container_name: input.container_name,
        pass: Some(CampaignPasses::One),
    };
    // What: Execute the container pass through the typed integration point.
    // Why:  Container execution is the shared runner step outside this pure group.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = await executePass(request);
    // ```
    let result: PassRunResult = executor.execute_pass(&request).await?;
    // What: Compose pass 1's report over every attempt.
    // Why:  The names and counts cover all attempts even after interruptions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = await composeReport({ evidence: passOneEvidence });
    // ```
    let names: ScoredNames = compose_report(input.pass_one_evidence, None)?;
    // What: Read the number of mutants the first attempt listed.
    // Why:  A pass that scored fewer than listed did not finish.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [planned] = await plannedMutantCount(passOneEvidence);
    // ```
    let planned: Option<usize> = planned_mutant_count(input.pass_one_evidence);
    // What: Compute the cumulative exit status from the whole report.
    // Why:  Earlier attempt timeouts or misses decide the pass status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = cumulativeStatus({ attemptStatus: result.status, names });
    // ```
    let status: i32 = cumulative_status(result.status, &names);
    // What: Check whether the pass finished every mutant it listed.
    // Why:  Only a finishing status with every planned mutant scored lets pass 2 start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const finished = finishedStatuses.has(status) && planned !== undefined && scoredCount(names) >= planned;
    // ```
    let finished: bool = match planned {
        Some(count) => is_finishing_status(status) && scored_count(&names) >= count,
        None => false,
    };
    // What: Choose the status to record for this pass.
    // Why:  A finishing-looking exit with missing mutants is recorded as unfinished.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = (finished || !finishedStatuses.has(status)) ? status : unfinishedPassStatus;
    // ```
    let recorded: i32 = recorded_pass_status(status, finished);
    // What: Write pass 1's exit record for later runs and the campaign report.
    // Why:  The record says whether pass 1 finished and how it ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(join(passOneEvidence, 'exit.json'), evidenceJson(exitRecord({ status: recorded, signal: result.signal === '' ? undefined : result.signal, reportCopied: true, attempt: attempt.number, skippedMutants: attempt.seededMutants })));
    // ```
    write_pass_exit_record(
        input.pass_one_evidence,
        recorded,
        &result.signal,
        attempt.number,
        attempt.seeded_mutants,
    )?;
    // What: Return the pass outcome with a failure record when it did not finish.
    // Why:  Pass 2 must know whether pass 1 can lead to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { names, attempt: attempt.number, ...(finished ? {} : { failure: { status: recorded, signal: result.signal } }) };
    // ```
    let failure: Option<PassFailure> = if finished {
        None
    } else {
        Some(PassFailure {
            status: recorded,
            signal: result.signal,
        })
    };
    return Ok(PassOutcome {
        names,
        attempt: Some(attempt.number),
        failure,
    });
}
