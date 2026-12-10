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

/// The shape of what one build of the scratch commit saw,
/// which this file keeps a list of.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::ScratchStepFacts;
/// A lock around the shared list.
use std::sync::Mutex;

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

/// The ledger,
/// its order and its escaping are kept as controls in the test module beside it.
#[cfg(test)]
#[path = "scratch_commit_step_tests.rs"]
mod tests;
