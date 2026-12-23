//! What:
//!  One event-driven pass with the route-wide run claim,
//!  the mark and the one-extra-pass cap around it.
//! Why:
//!  Two triggers about one clone need one pass that reads the clone after both writes,
//!  so a pass runs under one claim and a contender marks instead of running:
//!  `run.<generation>`,
//!  then `another-pass-is-due`,
//!  then a second claim attempt that never waits.
//!  A trigger that stepped aside while its own clone had an unanswered request
//!  writes the waiting-request mark before `another-pass-is-due`,
//!  and the taker treats that mark as an unanswered request for admission and for a further pass
//!  (`doc/planning/cli-git-zfs-lost-last-event-triggers-design.md`,
//!  "What a taker does",
//!  and "What the marks guarantee,
//! and what they do not";
//!  veto entries V4 and V12,
//!  and the seventeen choices as the project was shown them,
//!  choices 8 and 17,
//!  in `doc/decision/cli-git-zfs-lost-event-triggers-hook-nudge-and-cost-cap.md`).
//!  The pass itself is the caller's:
//!  this device decides how many passes run and who runs them,
//!  never what a pass reads or writes,
//!  which is why one closure is the whole of its dependency on the sweep.
//!  Only a holder reads the budget before removing the mark.
//!  It charges each completed pass before releasing the claim.
//!  A hold saves the mark and never supplies its own extra pass.
//!  Everything the device could not read is a line its answer carries and never a refusal (V7's first option),
//! because the per-slot claim is what keeps two passes safe and the device only decides how many run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = runAMergePass(folder, () => sweep()); // { line, refused }
//! ```

use super::pass_budget::{Admission,PassBudget};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::merge_lines::{
    claim_not_released_line,
    device_unreadable_line,
    extra_pass_line,
    held_line,
    mark_left_standing_line,
    mark_left_with_no_pass_line,
    mark_not_removed_line,
    mark_unreadable_line,
    waiting_request_pass_line,
    waiting_request_unreadable_line,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::pass_mark::{
    MarkReading,
    remove_the_mark,
    remove_the_waiting_request_mark,
    the_mark_is_there,
    the_waiting_request_mark_is_there,
    write_the_mark,
    write_the_waiting_request_mark,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::run_claim::{
    ClaimAnswer,
    HeldRunClaim,
    take_the_run_claim,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweeps_folder::SweepsFolder;

/// The most passes one invocation runs for idle work:
/// the pass it was started for and one more for a mark.
/// Value:
///  the design's own count of one extra pass per admitted run,
///  adopted with the project's veto open (V12's first option),
///  and not a measurement:
///  measurement M4 reports whether the device earns that cost.
///  A further pass for a waiting request is allowed beyond this cap,
///  because each one needs a new trigger with a new waiting request.
pub const MOST_PASSES: usize = 2;

/// What:
///  Run one event-driven pass under the merge device.
/// Why:
///   This is the taker the design states for a handler that may pass,
///  with the caller's own entry order already done:
///  the prerequisite checks and the filter run before this call,
///  because a prerequisite that refused must release no claim it never took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = runAMergePass(folder, () => sweep());
/// ```
pub fn run_a_merge_pass<F>(
    folder: &SweepsFolder,
    pass: F,
) -> Result<String, String>
where
    F: FnMut() -> Result<String, String>,
{
    return run_for_event(folder, None, pass);
}

/// What:
///  Run a delivery with the cost rule chosen for this build.
/// Why:
///  A build without a threshold is also the control for the measurement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = runForEvent(folder, budget, enumerate);
/// ```
pub(crate) fn run_for_event<F>(
    folder: &SweepsFolder,
    budget: Option<&PassBudget<'_>>,
    pass: F,
) -> Result<String, String>
where
    F: FnMut() -> Result<String, String>,
{
    return run_with_a_claim(folder, budget, pass, &mut no_call, &mut no_call);
}

/// What:
///  Run one event-driven pass under the merge device with a budget and two seams.
/// Why:
///   A control of the waiting-request race must hold a spent budget and still answer the two windows
///  the contended paths need.
///  The budget travels beside the seams here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = runForEventSeamed(folder, budget, () => sweep(), () => releaseTheHold(), () => writeTheMark());
/// ```
#[cfg(test)]
pub(crate) fn run_for_event_seamed<F>(
    folder: &SweepsFolder,
    budget: Option<&PassBudget<'_>>,
    pass: F,
    after_the_first_attempt: &mut dyn FnMut(),
    after_the_first_pass_release: &mut dyn FnMut(),
) -> Result<String, String>
where
    F: FnMut() -> Result<String, String>,
{
    return run_with_a_claim(
        folder,
        budget,
        pass,
        after_the_first_attempt,
        after_the_first_pass_release,
    );
}

/// The call a taker makes where no seam was asked for:
/// none.
fn no_call() {}

/// What:
///  Leave the marks a trigger that found the run claim held is due.
/// Why:
///   A trigger whose own clone has an unanswered request writes the waiting-request mark first,
///  then `another-pass-is-due`,
///  so a taker that sees the pass mark has seen the waiting request mark too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if ((budget?.eventHasUnansweredRequest().unwrapOr(true))) writeWaitingMark(folder);
/// writeMark(folder);
/// ```
fn mark_for_this_trigger(
    folder: &SweepsFolder,
    budget: Option<&PassBudget<'_>>,
    lines: &mut Vec<String>,
) {
    let waiting: bool = match budget {
        None => false,
        Some(rule) => match rule.event_has_unanswered_request() {
            Ok(pending) => pending,
            Err(reason) => {
                // A request whose read failed is treated as waiting so it cannot be held.
                lines.push(waiting_request_unreadable_line(reason.as_str()));
                true
            }
        },
    };
    if waiting && let Err(reason) = write_the_waiting_request_mark(folder) {
        lines.push(reason);
    }
    if let Err(reason) = write_the_mark(folder) {
        lines.push(reason);
    }
}

/// What:
///  Run one event-driven pass under the merge device,
///  with two calls a control may answer.
/// Why:
///   The two windows this device has are the ones a control must not have to win by timing:
///  one between the mark a held trigger writes and the claim's second attempt,
///  where a control lets the hold go,
///  and one between the first pass's release and the look for the mark,
///  where a control writes the mark itself.
///  The design asks for the second one by name (its test 4),
///  and the first is the same race read from the other side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = runAMergePassSeamed(folder, () => sweep(), () => releaseTheHold(), () => writeTheMark());
/// ```
pub fn run_a_merge_pass_seamed<F>(
    folder: &SweepsFolder,
    pass: F,
    after_the_first_attempt: &mut dyn FnMut(),
    after_the_first_pass_release: &mut dyn FnMut(),
) -> Result<String, String>
where
    F: FnMut() -> Result<String, String>,
{
    return run_with_a_claim(
        folder,
        None,
        pass,
        after_the_first_attempt,
        after_the_first_pass_release,
    );
}

/// The run claim encloses both the admission decision and the charge.
fn run_with_a_claim<F>(
    folder: &SweepsFolder,
    budget: Option<&PassBudget<'_>>,
    mut pass: F,
    after_the_first_attempt: &mut dyn FnMut(),
    after_the_first_pass_release: &mut dyn FnMut(),
) -> Result<String, String>
where
    F: FnMut() -> Result<String, String>,
{
    let mut lines: Vec<String> = Vec::new();
    let first_claim: HeldRunClaim = match take_the_run_claim(folder) {
        ClaimAnswer::Unreadable {
            reason,
        } => {
            // V7's first option: a cost record that cannot be read is reported and the pass runs.
            lines.push(device_unreadable_line(reason.as_str()));
            return answered(lines, pass());
        }
        ClaimAnswer::Held(claim) => claim,
        ClaimAnswer::HeldByAnother(_owner) => {
            mark_for_this_trigger(folder, budget, &mut lines);
            after_the_first_attempt();
            match take_the_run_claim(folder) {
                ClaimAnswer::Held(claim) => claim,
                ClaimAnswer::HeldByAnother(again) => {
                    lines.push(mark_left_with_no_pass_line(&again));
                    return Err(every_line(lines, String::new()));
                }
                ClaimAnswer::Unreadable {
                    reason,
                } => {
                    lines.push(device_unreadable_line(reason.as_str()));
                    return answered(lines, pass());
                }
            }
        }
    };
    let first = run_the_pass(folder, budget, first_claim, &mut pass, &mut lines);
    after_the_first_pass_release();
    let mut waiting_mark_can_be_new: bool = match &first {
        Some(ran) => ran.waiting_request_mark_was_removed,
        None => true,
    };
    let mut outcome: Option<Result<String, String>> = match first {
        Some(ran) => Some(ran.outcome),
        None => None,
    };
    let mut passes_run: usize = if outcome.is_some() { 1 } else { 0 };
    loop {
        let waiting: MarkReading = the_waiting_request_mark_is_there(folder);
        if let MarkReading::Unreadable {
            reason,
        } = &waiting
        {
            lines.push(mark_unreadable_line(reason.as_str()));
        }
        let reading: MarkReading = the_mark_is_there(folder);
        if let MarkReading::Unreadable {
            reason,
        } = &reading
        {
            lines.push(mark_unreadable_line(reason.as_str()));
        }
        let waiting_asks: bool = waiting.asks_for_a_pass();
        let reading_asks: bool = reading.asks_for_a_pass();
        let wants_waiting_pass: bool = waiting_asks && waiting_mark_can_be_new;
        // A hold supplies no idle extra pass: idle work needs a pass that already ran.
        let wants_idle_pass: bool =
            !wants_waiting_pass && reading_asks && (1..MOST_PASSES).contains(&passes_run);
        if !wants_waiting_pass && !wants_idle_pass {
            if reading_asks && passes_run >= 1 {
                lines.push(mark_left_standing_line());
            }
            return match outcome {
                Some(result) => answered(lines, result),
                None => Err(every_line(lines, String::new())),
            };
        }
        match take_the_run_claim(folder) {
            ClaimAnswer::Held(claim) => {
                let Some(next) = run_the_pass(folder, budget, claim, &mut pass, &mut lines) else {
                    return match outcome {
                        Some(result) => answered(lines, result),
                        None => Err(every_line(lines, String::new())),
                    };
                };
                passes_run += 1;
                outcome = Some(next.outcome);
                waiting_mark_can_be_new = next.waiting_request_mark_was_removed;
                if wants_waiting_pass {
                    lines.push(waiting_request_pass_line());
                } else {
                    lines.push(extra_pass_line());
                }
            }
            ClaimAnswer::HeldByAnother(owner) => {
                // The pass that holds the claim answers this trigger; this invocation's pass already ran.
                lines.push(held_line(&owner));
                lines.push(mark_left_standing_line());
                return match outcome {
                    Some(result) => answered(lines, result),
                    None => Err(every_line(lines, String::new())),
                };
            }
            ClaimAnswer::Unreadable {
                reason,
            } => {
                lines.push(device_unreadable_line(reason.as_str()));
                if wants_waiting_pass {
                    lines.push(waiting_request_pass_line());
                } else {
                    lines.push(extra_pass_line());
                }
                return answered(lines, pass());
            }
        }
    }
}

/// What:
///  One pass that ran and whether its removal dropped the waiting-request mark.
/// Why:
///   A waiting mark seen after a pass is a new request only when the pass removed the old one,
///  so a mark that cannot be removed never makes this invocation loop forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassRun = { outcome: Result; waitingRequestMarkWasRemoved: boolean };
/// ```
struct PassRun {
    /// The pass's own answer.
    outcome: Result<String, String>,
    /// Whether the waiting-request mark was absent or unlinked before enumeration.
    waiting_request_mark_was_removed: bool,
}


/// What:
///  One pass under the claim this invocation holds:
///  the mark goes because this pass enumerates,
///  the pass runs,
///  and the claim is given back.
/// Why:
///   The order is the taker's steps 3 to 6,
///  and the release is reported rather than logged,
///  because a claim that could not be given back is a line the answer carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = runThePass(folder, claim, pass, lines);
/// ```
fn run_the_pass<F>(
    folder: &SweepsFolder,
    budget: Option<&PassBudget<'_>>,
    claim: HeldRunClaim,
    pass: &mut F,
    lines: &mut Vec<String>,
) -> Option<PassRun>
where
    F: FnMut() -> Result<String, String>,
{
    let decision = match budget {
        Some(rule) => rule.admit(folder, lines),
        None => Admission::Uncharged,
    };
    let outcome = match decision {
        Admission::Held(reason) => {
            lines.push(reason);
            None
        }
        Admission::ChargeFrom(_) | Admission::Uncharged => {
            let mut waiting_request_mark_was_removed: bool = true;
            if let Err(reason) = remove_the_waiting_request_mark(folder) {
                lines.push(mark_not_removed_line(reason.as_str()));
                waiting_request_mark_was_removed = false;
            }
            if let Err(reason) = remove_the_mark(folder) {
                lines.push(mark_not_removed_line(reason.as_str()));
            }
            let report = pass();
            if let (Some(rule), Admission::ChargeFrom(started)) = (budget, decision) {
                rule.finish(folder, started, lines);
            }
            Some(PassRun {
                outcome: report,
                waiting_request_mark_was_removed,
            })
        }
    };
    if let Err(reason) = claim.release() {
        lines.push(claim_not_released_line(reason.as_str()));
    }
    return outcome;
}

/// What:
///  One invocation's answer:
///  the device's own lines,
///  then the pass's own answer,
///  with the pass's status deciding the status.
/// Why:
///   The device adds lines and never a status of its own,
///  except when it ran no pass at all:
///  a refusal is what a pass's own answer earns,
///  and the device's reports are lines beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = answered(lines, passOutcome);
/// ```
fn answered(
    lines: Vec<String>,
    outcome: Result<String, String>,
) -> Result<String, String> {
    return match outcome {
        Ok(report) => Ok(every_line(lines, report)),
        Err(refusal) => Err(every_line(lines, refusal)),
    };
}

/// What:
///  Every line,
/// each on its own,
///  with an empty last one left out.
/// Why:
///   A report ends the answer and a refusal ends it too,
///  so a pass that answered nothing must not add a blank line a journal would keep as part of the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = everyLine(['a'], ''); // 'a'
/// ```
fn every_line(
    lines: Vec<String>,
    last: String,
) -> String {
    let mut all: Vec<String> = lines;
    if !last.is_empty() {
        all.push(last);
    }
    return all.join("\n");
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "merge_pass_tests.rs"]
mod tests;

/// The contended paths of the taker stay out of the release executable.
#[cfg(test)]
#[path = "merge_pass_contention_tests.rs"]
mod contention_tests;
