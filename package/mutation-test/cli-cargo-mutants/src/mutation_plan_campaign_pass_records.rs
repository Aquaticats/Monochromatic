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

use crate::campaign_record_constants::TIMEOUT_EXIT_STATUS;
use crate::campaign_record_error::CampaignRecordError;
use crate::campaign_record_json::{
    JsObject,
    JsValue,
};
use crate::campaign_record_json_write::evidence_json;
use crate::campaign_record_path::join_path;
use crate::campaign_record_scored_names::ScoredNames;
use std::collections::HashSet;
use std::fs;

/// What:
///  `survivors_of(names: &ScoredNames) -> Vec<String>` lists missed mutants then timed-out mutants.
/// Why:
///  Pass 2 scores only mutants pass 1 missed or timed out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const survivors = [...one.names.missed, ...one.names.timeout];
/// ```
pub fn survivors_of(names: &ScoredNames) -> Vec<String> {
    let mut survivors: Vec<String> = Vec::new();
    for name in &names.missed {
        survivors.push(name.clone());
    }
    for name in &names.timeout {
        survivors.push(name.clone());
    }
    return survivors;
}

/// What:
///  `unscored_survivors(survivors: &[String], scored: &ScoredNames) -> Vec<String>` drops survivors already scored.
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
    let mut already_scored: HashSet<&str> = HashSet::new();
    for name in scored
        .caught
        .iter()
        .chain(scored.missed.iter())
        .chain(scored.timeout.iter())
        .chain(scored.unviable.iter())
    {
        already_scored.insert(name.as_str());
    }
    let mut unscored: Vec<String> = Vec::new();
    for name in survivors {
        if !already_scored.contains(name.as_str()) {
            unscored.push(name.clone());
        }
    }
    return unscored;
}

/// What:
///  `TwoPassExitFacts` holds the fields the campaign exit record writes.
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
    /// Signal that ended the last container, empty when none.
    pub signal: String,
    /// Pass-2 attempt number and skipped count, when pass 2 ran.
    pub attempt: Option<(usize, usize)>,
    /// Whether pass 1 finished.
    pub pass_one_finished: bool,
    /// Pass-1 attempt number, when it ran in this invocation.
    pub pass_one_attempt: Option<usize>,
    /// Mutants pass 1 scored.
    pub pass_one_scored: usize,
    /// Mutants pass 1 missed or timed out.
    pub pass_one_survivors: usize,
    /// Whether pass 2 ran.
    pub pass_two_ran: bool,
    /// Unscored survivors pass 2 had to score, absent when pass 1 did not finish.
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
    let mut record: JsObject = JsObject::new();
    record.set(
        String::from("status"),
        JsValue::number_from_integer(i64::from(facts.status)),
    );
    let signal_value: JsValue = if facts.signal.is_empty() {
        JsValue::Null
    } else {
        JsValue::string(&facts.signal)
    };
    record.set(String::from("signal"), signal_value);
    record.set(String::from("reportCopied"), JsValue::Bool(true));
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
    let mut pass_two: JsObject = JsObject::new();
    pass_two.set(String::from("ran"), JsValue::Bool(facts.pass_two_ran));
    let unscored_value: JsValue = match facts.unscored_survivors {
        Some(count) => JsValue::number_from_integer(count as i64),
        None => JsValue::Null,
    };
    pass_two.set(String::from("unscoredSurvivors"), unscored_value);
    let mut passes: JsObject = JsObject::new();
    passes.set(String::from("passOne"), JsValue::object(pass_one));
    passes.set(String::from("passTwo"), JsValue::object(pass_two));
    record.set(String::from("passes"), JsValue::object(passes));
    let text: String = evidence_json(&JsValue::object(record));
    let exit_path: String = join_path(evidence, "exit.json");
    fs::write(exit_path, text).map_err(CampaignRecordError::Io)?;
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
    let timeout_hint: &str = if status == TIMEOUT_EXIT_STATUS {
        " (a mutant timed out in its build or in its tests; the TIMEOUT lines name the phase, and --build-timeout or --timeout raises the limit)"
    } else {
        ""
    };
    let report_state: &str = if report_copied {
        "copied"
    } else {
        "not generated or not copied"
    };
    return format!(
        "Mutation campaign exited {status}{timeout_hint}; report {report_state}; inspect {evidence}."
    );
}
