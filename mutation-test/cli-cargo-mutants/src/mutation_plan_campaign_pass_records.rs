//! What:
//!  Survivor selection,
//!  two-pass exit records and campaign failure text.
//! Why:
//!  Pass orchestration and its captured results share these pure record builders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // survivorsOf, unscoredSurvivors, writeTwoPassExitRecord, campaignFailureMessage
//! ```

/// What:
///  `TIMEOUT_EXIT_STATUS` is cargo-mutants' exit status when at least one mutant timed out.
///       `i32` matches process exit statuses (siblings `u8` and `u32`).
/// Why:
///  The failure sentence adds its timeout hint only for this status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { timeoutExitStatus } from './constants.ts';
/// ```
use crate::campaign_record_constants::TIMEOUT_EXIT_STATUS;
/// What:
///  `CampaignRecordError` is the shared failure type returned by the exit record writer.
/// Why:
///  A directory or permission failure keeps its Node error class and code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
use crate::campaign_record_error::CampaignRecordError;
/// What:
///  `JsObject` and `JsValue` build the ordered two-pass exit record.
/// Why:
///  `exit.json` field order and nested pass keys are captured behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // evidenceJson(exitRecord({ status, signal, reportCopied: true, passes }));
/// ```
use crate::campaign_record_json::{
    JsObject,
    JsValue,
};
/// What:
///  `evidence_json` renders a record with two-space indentation and one trailing newline.
/// Why:
///  The written `exit.json` bytes must match the TypeScript writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify(record, null, 2) + '\n'
/// ```
use crate::campaign_record_json_write::evidence_json;
/// What:
///  `join_path` joins the evidence directory and `exit.json`.
/// Why:
///  Record paths follow Node's path join behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // join(evidence, 'exit.json');
/// ```
use crate::campaign_record_path::join_path;
/// What:
///  `ScoredNames` owns the four outcome lists survivor selection reads.
/// Why:
///  Pass two receives missed and timed-out names and skips already scored names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScoredNames = { caught: string[]; missed: string[]; timeout: string[]; unviable: string[] };
/// ```
use crate::campaign_record_scored_names::ScoredNames;
/// What:
///  `HashSet` remembers scored names for lookup.
///       Its sibling `BTreeSet` sorts names,
///  which membership filtering does not need.
/// Why:
///  Pass two filters survivors without linear scans over every scored list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const twoScored = new Set<string>();
/// ```
use std::collections::HashSet;
/// What:
///  `std::fs` writes the exit record file.
/// Why:
///  The campaign and later runs read this persistent record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { writeFile } from 'node:fs/promises';
/// ```
use std::fs;

/// What:
///  `survivors_of(names: &ScoredNames) -> Vec<String>` lists missed mutants then timed-out mutants.
///       Owned `Vec<String>` clones names (sibling borrowed `Vec<&str>` would tie to names).
/// Why:
///  Pass 2 scores only mutants pass 1 missed or timed out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const survivors = [...one.names.missed, ...one.names.timeout];
/// ```
pub fn survivors_of(names: &ScoredNames) -> Vec<String> {
    // What: Create the survivor list preserving missed-then-timeout order.
    // Why:  Pass 2 reports the same order the captured logs use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const survivors = [];
    // ```
    let mut survivors: Vec<String> = Vec::new();
    for name in &names.missed {
        // What: Clone one missed name into the survivor list.
        // Why:  The pass outcome stays owned by the caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // survivors.push(name);
        // ```
        survivors.push(name.clone());
    }
    for name in &names.timeout {
        // What: Clone one timed-out name into the survivor list.
        // Why:  Timeouts are pass 2's survivors as well.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // survivors.push(name);
        // ```
        survivors.push(name.clone());
    }
    // What: Return the ordered survivors.
    // Why:  Pass 2's unscored filter reads this list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return survivors;
    // ```
    return survivors;
}

/// What:
///  `unscored_survivors(survivors: &[String], scored: &ScoredNames) -> Vec<String>` drops survivors already scored.
///       Borrowed inputs avoid cloning skipped names and the result owns kept names.
/// Why:
///  Re-running a killed pass 2 scores no survivor twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// survivors.filter((name) => !twoScored.has(name));
/// ```
pub fn unscored_survivors(
    survivors: &[String],
    scored: &ScoredNames,
) -> Vec<String> {
    // What: Collect every name any earlier pass-2 attempt scored.
    // Why:  A survivor in any outcome is already scored and must be left out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const twoScored = new Set([...scored.caught, ...scored.missed, ...scored.timeout, ...scored.unviable]);
    // ```
    let mut already_scored: HashSet<&str> = HashSet::new();
    for name in scored
        .caught
        .iter()
        .chain(scored.missed.iter())
        .chain(scored.timeout.iter())
        .chain(scored.unviable.iter())
    {
        // What: Borrow the scored name as a set key.
        // Why:  The lookup does not need owned strings.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // twoScored.add(name);
        // ```
        already_scored.insert(name.as_str());
    }
    // What: Keep survivors whose names are absent from the scored set.
    // Why:  Only new survivors need a pass-2 container.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return survivors.filter((name) => !twoScored.has(name));
    // ```
    let mut unscored: Vec<String> = Vec::new();
    for name in survivors {
        if !already_scored.contains(name.as_str()) {
            // What: Clone one unscored survivor into the result.
            // Why:  The returned list decides whether pass 2 runs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // unscored.push(name);
            // ```
            unscored.push(name.clone());
        }
    }
    // What: Return the filtered survivor list.
    // Why:  The caller reports its count and decides whether pass 2 runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return unscored;
    // ```
    return unscored;
}

/// What:
///  `TwoPassExitFacts` holds the fields the campaign exit record writes.
///       Owned and copyable fields keep the values after composition.
/// Why:
///  `exit.json` names both passes' counts and whether pass 2 ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TwoPassExitFacts = { status, signal, attempt?, skippedMutants?, passes };
/// ```
pub struct TwoPassExitFacts {
    /// Exit status of the whole campaign.
    pub status: i32,
    /// Signal that ended the last container,
    /// empty when none.
    pub signal: String,
    /// Pass-2 attempt number and skipped count,
    /// when pass 2 ran.
    pub attempt: Option<(usize, usize)>,
    /// Whether pass 1 finished.
    pub pass_one_finished: bool,
    /// Pass-1 attempt number,
    /// when it ran in this invocation.
    pub pass_one_attempt: Option<usize>,
    /// Mutants pass 1 scored.
    pub pass_one_scored: usize,
    /// Mutants pass 1 missed or timed out.
    pub pass_one_survivors: usize,
    /// Whether pass 2 ran.
    pub pass_two_ran: bool,
    /// Unscored survivors pass 2 had to score,
    /// absent when pass 1 did not finish.
    pub unscored_survivors: Option<usize>,
}

/// What:
///  `write_two_pass_exit_record` writes the two-pass campaign `exit.json`.
/// Why:
///  Callers and later runs read one record naming both passes and the campaign status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(join(evidence, 'exit.json'), evidenceJson(exitRecord({ status, signal, reportCopied: true, attempt, skippedMutants, passes })));
/// ```
pub fn write_two_pass_exit_record(
    evidence: &str,
    facts: &TwoPassExitFacts,
) -> Result<(), CampaignRecordError> {
    // What: Create the ordered top-level exit record.
    // Why:  Fields are set in the exact order the TypeScript helper builds them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = {};
    // ```
    let mut record: JsObject = JsObject::new();
    // What: Store the campaign status as a JSON integer.
    // Why:  The captured record prints the status without decimals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record.status = status;
    // ```
    record.set(
        String::from("status"),
        JsValue::number_from_integer(i64::from(facts.status)),
    );
    // What: Store the ending signal as null when empty.
    // Why:  `exitRecord` writes null for an absent signal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record.signal = signal === '' ? null : signal;
    // ```
    let signal_value: JsValue = if facts.signal.is_empty() {
        JsValue::Null
    } else {
        JsValue::string(&facts.signal)
    };
    record.set(String::from("signal"), signal_value);
    record.set(String::from("reportCopied"), JsValue::Bool(true));
    // What: Add pass 2's attempt and skipped count only when pass 2 ran.
    // Why:  A campaign with no pass-2 container writes neither field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (two.attempt !== undefined) { record.attempt = two.attempt.number; record.skippedMutants = two.attempt.seededMutants; }
    // ```
    if let Some((attempt_number, seeded_mutants)) = facts.attempt {
        record.set(
            String::from("attempt"),
            JsValue::number_from_integer(attempt_number as i64),
        );
        record.set(
            String::from("skippedMutants"),
            JsValue::number_from_integer(seeded_mutants as i64),
        );
    }
    // What: Build the pass-one summary in captured key order.
    // Why:  It reports completion, attempt, scored count and survivor count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const passOne = { finished, attempt: one.attempt ?? null, scored: scoredCount(one.names), survivors: survivors.length };
    // ```
    let mut pass_one: JsObject = JsObject::new();
    pass_one.set(
        String::from("finished"),
        JsValue::Bool(facts.pass_one_finished),
    );
    let pass_one_attempt_value: JsValue = match facts.pass_one_attempt {
        Some(number) => JsValue::number_from_integer(number as i64),
        None => JsValue::Null,
    };
    pass_one.set(String::from("attempt"), pass_one_attempt_value);
    pass_one.set(
        String::from("scored"),
        JsValue::number_from_integer(facts.pass_one_scored as i64),
    );
    pass_one.set(
        String::from("survivors"),
        JsValue::number_from_integer(facts.pass_one_survivors as i64),
    );
    // What: Build the pass-two summary in captured key order.
    // Why:  It reports whether pass 2 ran and its unscored survivor count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const passTwo = { ran, unscoredSurvivors: one.failure === undefined ? unscored.length : null };
    // ```
    let mut pass_two: JsObject = JsObject::new();
    pass_two.set(String::from("ran"), JsValue::Bool(facts.pass_two_ran));
    let unscored_value: JsValue = match facts.unscored_survivors {
        Some(count) => JsValue::number_from_integer(count as i64),
        None => JsValue::Null,
    };
    pass_two.set(String::from("unscoredSurvivors"), unscored_value);
    // What: Nest both pass summaries under the passes key.
    // Why:  The captured record groups both under one object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record.passes = { passOne, passTwo };
    // ```
    let mut passes: JsObject = JsObject::new();
    passes.set(String::from("passOne"), JsValue::object(pass_one));
    passes.set(String::from("passTwo"), JsValue::object(pass_two));
    record.set(String::from("passes"), JsValue::object(passes));
    // What: Render the record and write it below the evidence directory.
    // Why:  Later readers find the campaign status in this file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(join(evidence, 'exit.json'), evidenceJson(record));
    // ```
    let text: String = evidence_json(&JsValue::object(record));
    let exit_path: String = join_path(evidence, "exit.json");
    fs::write(exit_path, text).map_err(CampaignRecordError::Io)?;
    // What: Return success after the record landed.
    // Why:  Callers can now report the campaign status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///  `campaign_failure_message(status: i32, report_copied: bool, evidence: &str) -> String` renders the failure sentence.
/// Why:
///  A nonzero campaign status names the status,
///  the timeout hint and where to inspect evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// campaignFailureMessage({ status, reportCopied, evidence });
/// ```
pub fn campaign_failure_message(
    status: i32,
    report_copied: bool,
    evidence: &str,
) -> String {
    // What: Choose the timeout hint only for the timeout exit status.
    // Why:  cargo-mutants reports build and test timeouts with the same status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // status === timeoutExitStatus ? ' (a mutant timed out ...)' : ''
    // ```
    let timeout_hint: &str = if status == TIMEOUT_EXIT_STATUS {
        " (a mutant timed out in its build or in its tests; the TIMEOUT lines name the phase, and --build-timeout or --timeout raises the limit)"
    } else {
        ""
    };
    // What: Choose the report clause from whether the report was copied.
    // Why:  The sentence says whether evidence can be inspected.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reportCopied ? 'copied' : 'not generated or not copied'
    // ```
    let report_state: &str = if report_copied {
        "copied"
    } else {
        "not generated or not copied"
    };
    // What: Assemble and return the complete failure sentence.
    // Why:  Callers include this text in their tooling error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `Mutation campaign exited ${status}${timeoutHint}; report ${reportState}; inspect ${evidence}.`;
    // ```
    return format!(
        "Mutation campaign exited {status}{timeout_hint}; report {report_state}; inspect {evidence}."
    );
}
