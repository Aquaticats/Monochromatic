//! What:
//!  The composed campaign report:
//!  list overlay,
//!  planned mutant count,
//!  cumulative exit status and the report writer.
//! Why:
//!  Callers read one complete report and one status after any number of interrupted attempts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import * as report from './campaign-report.ts';
//! ```

/// What:
///  The constants name the report directory,
///  outcome lists,
///  outcome file,
///  log and diff subdirectories,
///  and the missed and timeout exit statuses.
/// Why:
///  Report composition writes and classifies all of them with one set of names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { missedExitStatus, timeoutExitStatus, ... } from './constants.ts';
/// ```
use crate::campaign_record_constants::{
    CAUGHT_LIST_NAME,
    DIFF_DIRECTORY_NAME,
    LOG_DIRECTORY_NAME,
    MISSED_EXIT_STATUS,
    MISSED_LIST_NAME,
    OUTCOMES_FILE_NAME,
    REPORT_DIRECTORY_NAME,
    TIMEOUT_EXIT_STATUS,
    TIMEOUT_LIST_NAME,
    UNVIABLE_LIST_NAME,
};
/// What:
///  `CampaignRecordError` is the shared failure type returned by report composition.
/// Why:
///  A missing earlier directory or stale attempt entry must keep its Node error code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
use crate::campaign_record_error::CampaignRecordError;
/// What:
///  `read_json_value` reads the plan list and treats any failure as an unknown plan.
/// Why:
///  A kill can tear or remove `mutants.json`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // try { JSON.parse(await readFile(...)); } catch { return []; }
/// ```
use crate::campaign_record_files::read_json_value;
/// What:
///  `JsObject`,
///  `JsValue` and `evidence_json` build and render the composed outcomes record.
/// Why:
///  The composed `outcomes.json` must preserve the last outcome's key order and print like JavaScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify(record, null, 2) + '\n'
/// ```
use crate::campaign_record_json::{
    JsObject,
    JsValue,
};
/// Import the evidence writer that appends one final newline.
use crate::campaign_record_json_write::evidence_json;
/// What:
///  The ledger functions list attempts and read their scored lists.
/// Why:
///  A report unions every attempt and overlays an earlier pass's names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // attemptDirectories, mergeScoredNames, readScoredNames, scoredCount
/// ```
use crate::campaign_record_ledger::{
    attempt_directories,
    read_scored_names,
};
/// What:
///  `join_path` builds paths below a campaign's evidence directory.
/// Why:
///  Attempt directories and report files are joined from evidence roots and fixed names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // join(evidence, reportDirectoryName)
/// ```
use crate::campaign_record_path::join_path;
/// What:
///  The attempt readers and copiers supply outcome entries and report files.
/// Why:
///  The composed report counts outcomes and copies logs,
///  diffs and the mutant list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // copyMutantList, copySubdirectory, mutantNameOf, outcomeEntries, readAttemptOutcomes, succeededCount
/// ```
use crate::campaign_record_report_attempts::{
    copy_mutant_list,
    copy_subdirectory,
    mutant_name_of,
    outcome_entries,
    read_attempt_outcomes,
    succeeded_count,
};
/// What:
///  `ScoredNames` and `scored_count` are the scored name record and its total.
/// Why:
///  Lists,
///  counts and overlay work on the typed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type ScoredNames
/// ```
use crate::campaign_record_scored_names::{
    ScoredNames,
    merge_scored_names,
    scored_count,
};
/// What:
///  `HashSet` is a hash table that reports whether a name was rescored.
///  Its sibling `BTreeSet` sorts names,
///  which lookup does not need.
/// Why:
///  Overlay and earlier-entry filtering drop names the later pass scored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rescored = new Set<string>();
/// ```
use std::collections::HashSet;
/// What:
///  `std::fs` supplies directory creation and file writing for the composed report.
/// Why:
///  Composition writes the four lists,
///  outcomes and copied report files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { mkdir, writeFile } from 'node:fs/promises';
/// ```
use std::fs;

/// What:
///  `overlay_scored_names(earlier: &ScoredNames, later: &ScoredNames) -> ScoredNames` lays a later pass over an earlier one.
///       `&ScoredNames` borrows both records and the returned record owns the combined lists.
/// Why:
///  A mutant the later pass scored takes the later outcome,
///  while a mutant it did not score keeps the earlier one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// overlayScoredNames({ earlier, later });
/// ```
pub fn overlay_scored_names(
    earlier: &ScoredNames,
    later: &ScoredNames,
) -> ScoredNames {
    // What: Create the set of every name the later pass scored.
    // Why:  Earlier outcome lists drop exactly these names before merging.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rescored = new Set([...later.caught, ...later.missed, ...later.timeout, ...later.unviable]);
    // ```
    let mut rescored: HashSet<String> = HashSet::new();
    // What: Walk all four later outcome lists.
    // Why:  A name scored under any later outcome replaces its earlier outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of [...later.caught, ...later.missed, ...later.timeout, ...later.unviable]) rescored.add(name);
    // ```
    for name in later
        .caught
        .iter()
        .chain(later.missed.iter())
        .chain(later.timeout.iter())
        .chain(later.unviable.iter())
    {
        // What: `name.clone()` allocates the set's owned copy of the name.
        // Why:  The later record stays borrowed while the set owns its lookup keys.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rescored.add(String(name));
        // ```
        rescored.insert(name.clone());
    }
    // What: Build the earlier record with every rescored name removed.
    // Why:  The later pass decides the outcome of each mutant it scored.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const untouched = { caught: untouched(earlier.caught), ... };
    // ```
    let untouched = ScoredNames {
        caught: names_not_rescored(&earlier.caught, &rescored),
        missed: names_not_rescored(&earlier.missed, &rescored),
        timeout: names_not_rescored(&earlier.timeout, &rescored),
        unviable: names_not_rescored(&earlier.unviable, &rescored),
    };
    // What: Clone the later record so it can join an owned slice of parts.
    // Why:  `merge_scored_names` takes a slice of owned records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = [untouched, later];
    // ```
    let later_owned = later.clone();
    // What: Build the two-part slice for the union helper.
    // Why:  Merging keeps caught and other outcomes together in the typed record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return mergeScoredNames([untouched, later]);
    // ```
    let parts: [ScoredNames; 2] = [untouched, later_owned];
    // What: Return the merged record with the later pass laid over the earlier one.
    // Why:  Every mutant in the campaign keeps its latest outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return mergeScoredNames(parts);
    // ```
    return merge_scored_names(&parts);
}

/// What:
///  `names_not_rescored(names: &[String], rescored: &HashSet<String>) -> Vec<String>` keeps names the later pass left alone.
///       `&[String]` and `&HashSet<String>` borrow the inputs and `Vec<String>` owns the filtered copy.
/// Why:
///  Earlier outcome lists keep their order and lose only names present in the later pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// names.filter((name) => !rescored.has(name));
/// ```
fn names_not_rescored(
    names: &[String],
    rescored: &HashSet<String>,
) -> Vec<String> {
    // What: Create the output list of earlier names the later pass did not score.
    // Why:  Order from the earlier pass is preserved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = [];
    // ```
    let mut kept: Vec<String> = Vec::new();
    // What: Walk each name in the earlier list.
    // Why:  Filtering keeps the surviving names in scored order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of names) if (!rescored.has(name)) kept.push(name);
    // ```
    for name in names {
        if !rescored.contains(name) {
            kept.push(name.clone());
        }
    }
    // What: Return the filtered owned list.
    // Why:  The caller stores it in the earlier record copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return kept;
    // ```
    return kept;
}

/// What:
///  `planned_mutant_count(evidence: &str) -> Option<usize>` reads the length of the composed `mutants.json` list.
///       `&str` borrows the evidence directory and `Option<usize>` borrows the absence of a known plan.
/// Why:
///  Pass one counts whether it scored every mutant its first attempt listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { const parsed = JSON.parse(await readFile(join(evidence, reportDirectoryName, 'mutants.json'), 'utf8')); return Array.isArray(parsed) ? [parsed.length] : []; } catch { return []; }
/// ```
pub fn planned_mutant_count(evidence: &str) -> Option<usize> {
    // What: Build the path of the composed mutant list below the evidence directory.
    // Why:  The composed report holds the first attempt's full mutant list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(evidence, reportDirectoryName, 'mutants.json');
    // ```
    let report_directory = join_path(evidence, REPORT_DIRECTORY_NAME);
    let path = join_path(
        &report_directory,
        crate::campaign_record_constants::MUTANTS_FILE_NAME,
    );
    // What: Read and parse the list,
    //  swallowing any failure as an unknown plan.
    // Why:  A kill can leave the list absent or torn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = JSON.parse(await readFile(path, 'utf8'));
    // ```
    match read_json_value(&path) {
        Ok(JsValue::Array(items)) => {
            // What: `Some(items.len())` reports the list length as the known plan.
            // Why:  A JSON list is the only shape that spells a plan.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [parsed.length];
            // ```
            return Some(items.len());
        }
        Ok(_other) => {
            // What: `None` reports an unknown plan for a non-list document.
            // Why:  An object or primitive is not a mutant list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [];
            // ```
            return None;
        }
        Err(_error) => {
            // What: `None` reports an unknown plan for a missing or torn file.
            // Why:  A kill can remove or tear the list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [];
            // ```
            return None;
        }
    }
}

/// What:
///  `cumulative_status(attempt_status: i32, names: &ScoredNames) -> i32` computes the campaign exit status from the whole report.
///       `i32` matches process exit statuses (siblings `u8`,
///  `u32`) and `&ScoredNames` borrows the scored lists.
/// Why:
///  A finished attempt reports only its own run;
///  a timeout in an earlier attempt still decides the whole campaign's status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (![0, missedExitStatus, timeoutExitStatus].includes(attemptStatus)) return attemptStatus;
/// if (names.timeout.length > 0) return timeoutExitStatus;
/// return names.missed.length > 0 ? missedExitStatus : 0;
/// ```
pub fn cumulative_status(
    attempt_status: i32,
    names: &ScoredNames,
) -> i32 {
    // What: Check whether the last attempt ended with a finishing status.
    // Why:  Other statuses such as a failed baseline or a signal stay unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (![0, 2, 3].includes(attemptStatus)) return attemptStatus;
    // ```
    if attempt_status != 0
        && attempt_status != MISSED_EXIT_STATUS
        && attempt_status != TIMEOUT_EXIT_STATUS
    {
        return attempt_status;
    }
    // What: Check whether any mutant timed out over all attempts.
    // Why:  A timeout wins over missed mutants,
    //  as in cargo-mutants.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (names.timeout.length > 0) return timeoutExitStatus;
    // ```
    if !names.timeout.is_empty() {
        return TIMEOUT_EXIT_STATUS;
    }
    // What: Check whether any mutant was missed over all attempts.
    // Why:  Missed mutants end the campaign with the missed status.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (names.missed.length > 0) return missedExitStatus;
    // ```
    if !names.missed.is_empty() {
        return MISSED_EXIT_STATUS;
    }
    // What: Return zero when every mutant was caught or unviable.
    // Why:  A finished campaign with no survivors succeeds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 0;
    // ```
    return 0;
}

/// What:
///  `compose_report(evidence: &str, earlier: Option<&str>) -> Result<ScoredNames, CampaignRecordError>` writes `<evidence>/mutants.out` from every attempt.
///       `&str` borrows the evidence path and optional earlier pass directory;
///  the returned `Result` owns the scored names or a filesystem failure.
/// Why:
///  Callers read a finished campaign's report and status after any number of attempts or two passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await composeReport({ evidence, earlier });
/// ```
pub fn compose_report(
    evidence: &str,
    earlier: Option<&str>,
) -> Result<ScoredNames, CampaignRecordError> {
    // What: List the attempts of the earlier pass when one is given.
    // Why:  Their attempts come before this directory's attempts in the report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const earlierAttempts = earlier === undefined ? [] : await attemptDirectories(earlier);
    // ```
    let earlier_attempts: Vec<String> = match earlier {
        Some(earlier_path) => attempt_directories(earlier_path)?,
        None => Vec::new(),
    };
    // What: Clone the earlier attempt paths before appending this directory's attempts.
    // Why:  Both the combined attempt list and the earlier-attempt count are needed later.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempts = [...earlierAttempts, ...(await attemptDirectories(evidence))];
    // ```
    let mut attempts: Vec<String> = earlier_attempts.clone();
    // What: List this directory's attempts and append them after the earlier pass's.
    // Why:  Report composition walks every attempt in that order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // attempts.push(...await attemptDirectories(evidence));
    // ```
    let own_attempts = attempt_directories(evidence)?;
    attempts.extend(own_attempts);
    // What: Read the names this directory's attempts scored.
    // Why:  They decide both the overlay and which earlier entries are dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const own = await readScoredNames(evidence);
    // ```
    let own = read_scored_names(evidence)?;
    // What: Compute the campaign names,
    //  overlaying an earlier pass when one is given.
    // Why:  Each mutant counts as the latest pass that scored it left it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = earlier === undefined ? own : overlayScoredNames({ earlier: await readScoredNames(earlier), later: own });
    // ```
    let names = match earlier {
        Some(earlier_path) => {
            // What: Read the earlier pass's scored names.
            // Why:  Earlier outcomes fill the names the later pass did not score.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const earlierNames = await readScoredNames(earlier);
            // ```
            let earlier_names = read_scored_names(earlier_path)?;
            overlay_scored_names(&earlier_names, &own)
        }
        None => own.clone(),
    };
    // What: Create the set of every name this directory's attempts scored.
    // Why:  Earlier attempts' outcome entries for these names are replaced by the later ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rescored = new Set([...own.caught, ...own.missed, ...own.timeout, ...own.unviable]);
    // ```
    let mut rescored: HashSet<String> = HashSet::new();
    for name in own
        .caught
        .iter()
        .chain(own.missed.iter())
        .chain(own.timeout.iter())
        .chain(own.unviable.iter())
    {
        rescored.insert(name.clone());
    }
    // What: Build the composed report directory path below the evidence directory.
    // Why:  Callers read the finished report from `mutants.out`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composed = join(evidence, reportDirectoryName);
    // ```
    let composed = join_path(evidence, REPORT_DIRECTORY_NAME);
    // What: Create the composed report directory recursively.
    // Why:  The first composed report writes into a new directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(composed, { recursive: true });
    // ```
    fs::create_dir_all(&composed)?;
    // What: Walk the four outcome lists with their file names.
    // Why:  Each union is written as one newline-terminated name per line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const byList = { 'caught.txt': names.caught, ... };
    // ```
    let lists: [(&str, &Vec<String>); 4] = [
        (CAUGHT_LIST_NAME, &names.caught),
        (MISSED_LIST_NAME, &names.missed),
        (TIMEOUT_LIST_NAME, &names.timeout),
        (UNVIABLE_LIST_NAME, &names.unviable),
    ];
    for (list_name, names_for_list) in lists {
        // What: Create the text of one list file.
        // Why:  Every name ends in a newline so a later reader keeps it complete.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = names.map((name) => `${name}\n`).join('');
        // ```
        let mut text = String::new();
        for name in names_for_list {
            text.push_str(name);
            text.push('\n');
        }
        // What: Build the list file path and write its text.
        // Why:  The four lists are the report's scored-name union.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await writeFile(join(composed, listName), text);
        // ```
        let list_path = join_path(&composed, list_name);
        fs::write(list_path, text)?;
    }
    // What: Read every attempt's readable outcome files in attempt order.
    // Why:  Outcomes supply entries,
    //  success counts and start and end times.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcomesByAttempt = await Promise.all(attempts.map((attempt) => readAttemptOutcomes(attempt)));
    // ```
    let mut outcomes_by_attempt: Vec<Vec<JsObject>> = Vec::new();
    for attempt in &attempts {
        // What: Read and keep this attempt's readable outcomes.
        // Why:  Missing and torn outcome files yield an empty list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // outcomesByAttempt.push(await readAttemptOutcomes(attempt));
        // ```
        outcomes_by_attempt.push(read_attempt_outcomes(attempt));
    }
    // What: Create the entry list of the composed outcomes record.
    // Why:  The entry order and earlier-entry filtering follow the two-pass rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = [];
    // ```
    let mut entries: Vec<JsValue> = Vec::new();
    // What: Walk each attempt and whether it belongs to the earlier pass.
    // Why:  Earlier entries for rescored mutants are dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < outcomesByAttempt.length; index++) { ... }
    // ```
    let mut attempt_index: usize = 0;
    while attempt_index < outcomes_by_attempt.len() {
        // What: Check whether this attempt came from the earlier pass.
        // Why:  Only earlier entries are filtered by the rescored set.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fromEarlier = index < earlierAttempts.length;
        // ```
        let from_earlier = attempt_index < earlier_attempts.len();
        // What: Walk the readable outcome files of this attempt.
        // Why:  Each outcome file contributes its `outcomes` entries in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const outcomeFile of outcomesByAttempt[index]) { ... }
        // ```
        for outcome_file in &outcomes_by_attempt[attempt_index] {
            // What: Read the entry list of this outcome file.
            // Why:  The composed report keeps the entries in report order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const outcomeEntries = outcomeEntries(outcomeFile);
            // ```
            let file_entries = outcome_entries(outcome_file);
            // What: Walk each entry of this outcome file.
            // Why:  Earlier entries for rescored mutants must be skipped.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const entry of outcomeEntries) { ... }
            // ```
            for entry in file_entries {
                if from_earlier {
                    // What: Read the mutant name this entry scored.
                    // Why:  The filter matches entries by mutant name.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const name = mutantNameOf(entry);
                    // ```
                    let name = mutant_name_of(&entry);
                    if rescored.contains(&name) {
                        continue;
                    }
                }
                entries.push(entry);
            }
        }
        attempt_index += 1;
    }
    // What: Sum the succeeded counts over every readable outcome file.
    // Why:  `total_mutants` adds the check-only successes to the scored list total.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const success = outcomes.reduce((total, outcome) => total + succeededCount(outcome), 0);
    // ```
    let mut success: f64 = 0.0;
    // What: Remember the first and last readable outcome file.
    // Why:  The composed record takes `start_time` from the first and copies the last.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let firstOutcome; let lastOutcome;
    // ```
    let mut first_outcome: Option<&JsObject> = None;
    let mut last_outcome: Option<&JsObject> = None;
    for per_attempt in &outcomes_by_attempt {
        for outcome in per_attempt {
            success += succeeded_count(outcome);
            if first_outcome.is_none() {
                first_outcome = Some(outcome);
            }
            last_outcome = Some(outcome);
        }
    }
    // What: Start the composed record from a copy of the last readable outcome file.
    // Why:  JavaScript spreads its fields first,
    //  then overwrites the report fields below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = { ...outcomes.at(-1) };
    // ```
    let mut record: JsObject = match last_outcome {
        Some(outcome) => outcome.clone(),
        None => JsObject::new(),
    };
    // What: Store the composed outcome entries under `outcomes`.
    // Why:  The composed record lists every kept entry in report order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record.outcomes = entries;
    // ```
    record.set("outcomes".to_string(), JsValue::array(entries));
    // What: Convert the scored name count to a double before adding success.
    // Why:  JavaScript adds these as double-precision numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const totalMutants = scoredCount(names) + success;
    // ```
    let total_mutants = (scored_count(&names) as f64) + success;
    // What: Store the recomputed total mutant count.
    // Why:  Counts come from the composed lists and the success sum,
    //  which a kill cannot tear.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record.total_mutants = totalMutants;
    // ```
    record.set(
        "total_mutants".to_string(),
        JsValue::number_from_f64(total_mutants),
    );
    // What: Store the missed list count.
    // Why:  Callers read per-outcome totals from the composed record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record.missed = names.missed.length;
    // ```
    record.set(
        "missed".to_string(),
        JsValue::number_from_integer(names.missed.len() as i64),
    );
    // What: Store the caught list count.
    // Why:  Callers read per-outcome totals from the composed record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record.caught = names.caught.length;
    // ```
    record.set(
        "caught".to_string(),
        JsValue::number_from_integer(names.caught.len() as i64),
    );
    // What: Store the timeout list count.
    // Why:  Callers read per-outcome totals from the composed record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record.timeout = names.timeout.length;
    // ```
    record.set(
        "timeout".to_string(),
        JsValue::number_from_integer(names.timeout.len() as i64),
    );
    // What: Store the unviable list count.
    // Why:  Callers read per-outcome totals from the composed record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record.unviable = names.unviable.length;
    // ```
    record.set(
        "unviable".to_string(),
        JsValue::number_from_integer(names.unviable.len() as i64),
    );
    // What: Store the summed succeeded count.
    // Why:  A check-only run counts its successes separately from the lists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record.success = success;
    // ```
    record.set("success".to_string(), JsValue::number_from_f64(success));
    // What: Store the first readable outcome's `start_time`,
    //  or remove the spread key when it has none.
    // Why:  JavaScript writes an undefined value as an omitted property.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record.start_time = outcomes.at(0)?.start_time;
    // ```
    match first_outcome.and_then(|outcome| return outcome.get("start_time")) {
        Some(start_time) => {
            record.set("start_time".to_string(), start_time.clone());
        }
        None => {
            record.remove("start_time");
        }
    }
    // What: Store the last readable outcome's `end_time`,
    //  or remove the spread key when it has none.
    // Why:  JavaScript writes an undefined value as an omitted property.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record.end_time = outcomes.at(-1)?.end_time;
    // ```
    match last_outcome.and_then(|outcome| return outcome.get("end_time")) {
        Some(end_time) => {
            record.set("end_time".to_string(), end_time.clone());
        }
        None => {
            record.remove("end_time");
        }
    }
    // What: Render the composed outcomes record as evidence JSON.
    // Why:  The composed file uses two-space indentation and one final newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = evidenceJson(record);
    // ```
    let text = evidence_json(&JsValue::object(record));
    // What: Build the composed outcomes file path and write its text.
    // Why:  Callers read the composed outcome counts here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(join(composed, 'outcomes.json'), text);
    // ```
    let outcomes_path = join_path(&composed, OUTCOMES_FILE_NAME);
    fs::write(outcomes_path, text)?;
    // What: Copy the log subdirectory from every attempt.
    // Why:  The composed report keeps every attempt's logs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await copySubdirectory({ attempts, composed, name: 'log' });
    // ```
    copy_subdirectory(&attempts, &composed, LOG_DIRECTORY_NAME)?;
    // What: Copy the diff subdirectory from every attempt.
    // Why:  The composed report keeps every attempt's diffs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await copySubdirectory({ attempts, composed, name: 'diff' });
    // ```
    copy_subdirectory(&attempts, &composed, DIFF_DIRECTORY_NAME)?;
    // What: Copy the first written mutant list into the composed report.
    // Why:  Callers read the scope's full mutant list beside the composed lists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await copyMutantList({ attempts, composed });
    // ```
    copy_mutant_list(&attempts, &composed)?;
    // What: `Ok(names)` returns the scored names the composed report holds.
    // Why:  The caller computes the cumulative exit status from these names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return names;
    // ```
    return Ok(names);
}
