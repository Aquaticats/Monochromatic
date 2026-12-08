//! What:
//!  What the waiting notice of the scratch `git commit` saw while the step ran,
//! one entry per build,
//! kept until the commit's timing record takes them.
//! Why:
//!  The record holds one figure for the step,
//! and that figure names no part of it:
//! Git and the signing program run in one process tree with no sub-step figure.
//!  So a commit whose step ran 36,651 ms under a 3,006 ms ceiling on 2026-11-08 (release 0.6.1-alpha.4,
//! landed)
//! could not be explained,
//! and neither could the 171,383 and 26,256 ms steps of the day before,
//! which the record's own steps only place on a retry.
//!  The owner's answer (2026-11-08,
//! "About 16 seconds"):
//! "If we can't figure it out,
//! then we have a defect and should log more."
//!  What is logged here is what the notice thread already reads:
//! whether a ceiling was armed at all (a commit that may open an editor keeps none,
//! and a thread the system refuses keeps none either),
//! how long the notice's own end took,
//! how long the writer spent on the lines it finished,
//! and how many lines it had to drop because the reader stopped taking them,
//! how many looks it made and how many found the step,
//! which programs other than Git ran below the step and for how long,
//! the processor time everything below had used at the last look,
//! and how many looks found one of them in uninterruptible sleep (`D`),
//! which is a stalled disk or a processor it is not given rather than work,
//! how many looks could not be made at all,
//! which is a `/proc` that refused the read rather than a step that ended,
//! and the moment a ceiling stood aside for a step the kernel held,
//! with the bound the step then ran under,
//! so a commit whose step was slow and landed is told from one whose ceiling ended it.
//!  The time a program below the step is credited is measured at the look's interval,
//! so a program that starts and ends between two looks is not seen at all:
//! the figure is a lower bound of the time it ran.
//!  Nothing here holds a message,
//! an argument,
//! a path or an environment value:
//! the names are the kernel's `comm`,
//! cut to the first 15 characters.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const facts: ScratchStepFacts[] = [];
//! export const noteScratchStep = (f) => facts.push(f);
//! export const drainScratchSteps = () => facts.splice(0);
//! ```

/// Escaping of a word inside a JSON string.
use crate::foundation::json_record::quote;
/// The shape of what one build of the scratch commit saw,
/// which this file keeps a list of.
use crate::service::service_timing_records::{
    ScratchStepFacts,
    SeenProgram,
};
/// A lock around the shared list.
use std::sync::Mutex;
/// Time spans and the ceiling of the step.
use std::time::Duration;

/// The facts of this process since a record last took them,
/// in the order the builds ended.
static FACTS: Mutex<Vec<ScratchStepFacts>> = Mutex::new(Vec::new());

/// What:
///  Keep the facts of one build of the scratch commit.
/// Why:
///   A commit whose branch moved builds again,
/// so one command can run the step more than once,
/// and the record lists them in the order they ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// noteScratchStep(facts);
/// ```
pub fn note_scratch_step(facts: ScratchStepFacts) {
    // A poisoned lock means another thread panicked while holding it; the list is still a list of facts.
    let mut kept = FACTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    kept.push(facts);
}

/// What:
///  Take every build's facts and forget them.
/// Why:
///   One record takes the builds of the command it describes;
/// the next command starts from nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = drainScratchSteps();
/// ```
pub fn drain_scratch_steps() -> Vec<ScratchStepFacts> {
    let mut kept = FACTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    return std::mem::take(&mut *kept);
}

/// One figure as the record states it:
/// a number of milliseconds,
/// or `null`.
fn millis(word: Option<Duration>) -> String {
    return match word {
        Some(span) => span.as_millis().to_string(),
        None => String::from("null"),
    };
}

/// What:
///  One program below the step as a JSON object:
/// `{"name":"ssh-keygen","seenMs":1200}`.
/// Why:
///   `scratch_steps_json` joins them into the entry's list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ name, seenMs: seen })
/// ```
fn seen_json(program: &SeenProgram) -> String {
    return format!(
        "{{\"name\":{},\"seenMs\":{}}}",
        quote(program.name.as_str()),
        program.seen.as_millis()
    );
}

/// What:
///  One build's facts as a JSON object.
/// Why:
///   The client's timing record carries one entry per build under `scratchSteps`,
/// and an entry says of every figure what it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ ceilingMs, armed, stoppedAfterMs, heldAfterCeilingMs, stallCeilingMs, noticeMs, wroteMs, linesDropped, looks, looksFound, below, belowCpuMs, belowUnlisted, belowUnended, blindLooks, blockedLooks })
/// ```
fn facts_json(facts: &ScratchStepFacts) -> String {
    let names: Vec<String> = facts.below.iter().map(seen_json).collect();
    return format!(
        "{{\"ceilingMs\":{},\"armed\":{},\"stoppedAfterMs\":{},\"heldAfterCeilingMs\":{},\"stallCeilingMs\":{},\"noticeMs\":{},\"wroteMs\":{},\"linesDropped\":{},\"looks\":{},\"looksFound\":{},\"below\":[{}],\"belowCpuMs\":{},\"belowUnlisted\":{},\"belowUnended\":{},\"blindLooks\":{},\"blockedLooks\":{}}}",
        millis(facts.ceiling),
        facts.armed,
        millis(facts.stopped_after),
        millis(facts.held_after_ceiling),
        millis(facts.stall_ceiling),
        facts.notice.as_millis(),
        facts.wrote.as_millis(),
        facts.lines_dropped,
        facts.looks,
        facts.looks_found,
        names.join(","),
        facts.below_cpu.as_millis(),
        facts.below_unlisted,
        facts.below_unended,
        facts.blind_looks,
        facts.blocked_looks,
    );
}

/// What:
///  The entries as a JSON array,
/// in the order given.
/// Why:
///   The record carries it under `scratchSteps`,
/// which is empty for a commit that ran no scratch `git commit`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(entries)
/// ```
pub fn scratch_steps_json(entries: &[ScratchStepFacts]) -> String {
    let members: Vec<String> = entries.iter().map(facts_json).collect();
    return format!("[{}]", members.join(","));
}

/// The ledger,
/// its order and its escaping are kept as controls in the test module beside it.
#[cfg(test)]
#[path = "scratch_commit_step_tests.rs"]
mod tests;
