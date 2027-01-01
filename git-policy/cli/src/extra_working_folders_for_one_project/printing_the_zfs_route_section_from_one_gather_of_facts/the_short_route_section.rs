//! What:
//!  The route's section as `doctor` prints it when no word asks for every line:
//!  what needs a person,
//!  in full,
//!  and everything else counted.
//! Why:
//!  A healthy clone answers the same passes and the same two unknowns as every other,
//!  so printing each buries the few lines a person has to act on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const needs = shortRouteSection(facts, counted);
//! ```

/// The route facts and the lines of the long report,
/// which this one sorts.
use super::the_machines_route_facts::MachineRouteFacts;
use super::the_lines_of_the_route_section::{
    NO_BINDINGS,
    ROUTE_SECTION_MARKER,
    the_details_under,
    the_lines_the_section_prints,
};
/// One check's name and answer.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::{
    Check,
    CheckOutcome,
    CheckReport,
};
/// The last unmount anyone asked of a clone,
/// which is what makes a scan of its holders exist.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_facts_gathering::the_last_unmount_request;
/// The holders answer of one clone,
/// to tell its line from another's.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::holder_checks::check_holders;
/// The words that mark the slot lines which need nobody.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::identity_checks::{
    GONE_AFTER_A_CUT_OFF_ADD,
    GONE_AFTER_A_FINISHED_REMOVAL,
    GONE_WITH_NOTHING_LEFT,
    HIDDEN_BY_ITS_OWN_MOUNTED_CLONE,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks_facts::CloneFacts;

/// What a person can do about a namespace that holds a clone.
const WHAT_TO_DO_ABOUT_HOLDERS: &str = " What to do: end or restart each program named before removing this worktree, because a removal stops or waits while one holds a private copy of its mount.";

/// Where a person reads what to do about a fact of one clone that could not be read.
const WHAT_TO_DO_IS_ON_THE_STATE_LINE: &str =
    " What to do: follow the clone-state line of this slot.";

/// Whether a clone's holders are unknown only because nobody ever asked for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const routine = holders.length === 0 && incomplete.length === 1 && scanAbsent && !lastUnmount;
/// ```
fn no_scan_was_ever_asked_for(clone: &CloneFacts) -> bool {
    // What:     `as_slice` with a `[only]` pattern takes the list only when it holds exactly one
    //           entry; `let ... else` leaves the function otherwise.
    // Why:      a second failed read is something a person should see.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (incomplete.length !== 1) return false; const only = incomplete[0];
    // ```
    let [only] = clone.holders.incomplete.as_slice() else {
        return false;
    };
    return clone.holders.holders.is_empty()
        && only.contains("because the root holder scan file at `")
        && only.ends_with("` is absent")
        && the_last_unmount_request(&clone.plan, &clone.state.readings).is_none();
}

/// Whether a check is one of the checks each clone gets.
fn is_a_check_of_one_clone(check: Check) -> bool {
    // What:     `matches!` answers whether the value is one of the listed variants.
    // Why:      these follow the clone's own state line, which says what to do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [Check.Registration, Check.ManagedLock].includes(check);
    // ```
    return matches!(
        check,
        Check::Registration
            | Check::ManagedLock
            | Check::BindingRecord
            | Check::RemovalPlan
            | Check::CloneSnapshots
            | Check::CloneOrigin
            | Check::CloneRetention
            | Check::BlockedRemoval
            | Check::Holders
    );
}

/// Add one to the count filed under a name,
/// keeping the names in the order first met.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// counts.set(name, (counts.get(name) ?? 0) + 1);
/// ```
fn count(
    counts: &mut Vec<(&'static str, usize)>,
    name: &'static str,
) {
    // `iter_mut` walks the entries so that the one found can be changed in place.
    for entry in counts.iter_mut() {
        if entry.0 == name {
            entry.1 += 1;
            return;
        }
    }
    counts.push((name, 1));
}

/// The counts as `name 3, other 1`.
fn said(counts: &[(&'static str, usize)]) -> String {
    // What:     `Vec<String>` is an owned growable list of owned texts.
    // Why:      `join` needs the parts side by side.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return counts.map(([name, n]) => `${name} ${n}`).join(', ');
    // ```
    let mut parts: Vec<String> = Vec::new();
    for (name, number) in counts {
        parts.push(format!("{name} {number}"));
    }
    return parts.join(", ");
}

/// What:
///  The lines of the route section that need a person,
///  with every other answer counted into `counted`.
/// Why:
///  `doctor` prints what needs a person first,
///  so the counts are handed back apart and printed last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shortRouteSection(facts: MachineRouteFacts, counted: string[]): string
/// ```
pub(crate) fn the_short_route_section(
    facts: &MachineRouteFacts,
    counted: &mut Vec<String>,
) -> String {
    let mut needs: Vec<String> = Vec::new();
    let mut passed: Vec<(&'static str, usize)> = Vec::new();
    let mut others: Vec<(&'static str, usize)> = Vec::new();
    let mut hidden: usize = 0;
    let mut never_scanned: usize = 0;
    let mut removed: usize = 0;
    let mut cut_off: usize = 0;
    let mut nothing_left: usize = 0;
    // The holders answers that are the same for every clone nobody ever asked to unmount.
    let mut routine_holders: Vec<CheckOutcome> = Vec::new();
    for clone in &facts.route.clones {
        if no_scan_was_ever_asked_for(clone) {
            routine_holders.push(check_holders(&clone.holders));
        }
    }
    let mut this_clone_has_a_state_finding: bool = false;
    for report in the_lines_the_section_prints(facts) {
        // Each clone's lines begin with its state.
        if report.check == Check::CloneState {
            this_clone_has_a_state_finding = report.found();
        }
        // What:     `match` picks the arm for the variant of the answer and binds its fields.
        // Why:      a pass is counted, a finding needs a person, an unknown depends on its reason.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (report.outcome.kind) { case 'pass': ... }
        // ```
        let mut advice: &'static str = "";
        match &report.outcome {
            CheckOutcome::Pass {
                ..
            } => {
                count(&mut passed, report.check.name());
                continue;
            }
            CheckOutcome::Finding {
                detail,
                ..
            } => {
                if report.check == Check::SlotIdentity {
                    if detail.starts_with(GONE_AFTER_A_FINISHED_REMOVAL) {
                        removed += 1;
                        continue;
                    }
                    if detail.starts_with(GONE_AFTER_A_CUT_OFF_ADD) {
                        cut_off += 1;
                        continue;
                    }
                    if detail.starts_with(GONE_WITH_NOTHING_LEFT) {
                        nothing_left += 1;
                        continue;
                    }
                }
                if report.check == Check::Holders {
                    advice = WHAT_TO_DO_ABOUT_HOLDERS;
                }
            }
            CheckOutcome::Hint {
                ..
            } => {
                // What:     a hint advises on an optional improvement and is not a finding
                //           that needs a person; `--every-line` prints it.
                // Why:      the short report lists only what needs a person and counts the rest.
                continue;
            }
            CheckOutcome::Unknown {
                reason,
            } => {
                if report.check == Check::SlotIdentity
                    && reason.contains(HIDDEN_BY_ITS_OWN_MOUNTED_CLONE)
                {
                    hidden += 1;
                    continue;
                }
                if report.check == Check::Holders && routine_holders.contains(&report.outcome) {
                    never_scanned += 1;
                    continue;
                }
                if this_clone_has_a_state_finding && is_a_check_of_one_clone(report.check) {
                    advice = WHAT_TO_DO_IS_ON_THE_STATE_LINE;
                }
            }
        }
        // What:     `format!` builds an owned `String`.
        // Why:      the line is the long report's own, with what to do appended where it has none.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // needs.push(report.line() + advice, ...detailsUnder(facts, report.check));
        // ```
        needs.push(format!("{}{advice}", CheckReport::line(&report)));
        // `extend_from_slice` appends a copy of each detail line.
        needs.extend_from_slice(the_details_under(facts, report.check));
    }
    for line in &facts.clone_listing {
        // What:     `get` answers `Some(label)` when the map holds the line, else `None`;
        //           `if let Some` runs its block only in the first case.
        // Why:      a line with a label needs nobody and is counted under it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const label = facts.listingThatNeedsNobody.get(line);
        // ```
        if let Some(label) = facts.needing_nobody.listing.get(line) {
            count(&mut others, label);
            continue;
        }
        needs.push(format!("{ROUTE_SECTION_MARKER} {line}"));
    }
    if !passed.is_empty() {
        counted.push(format!("zfs: passed: {}", said(&passed)));
    }
    if hidden != 0 {
        counted.push(format!(
            "zfs: slot-identity: not judged for {hidden}, each hidden by its own mounted clone"
        ));
    }
    if never_scanned != 0 {
        counted.push(format!(
            "zfs: holders: not judged for {never_scanned}, because no unmount was asked for them and only that scans for holders"
        ));
    }
    if removed != 0 {
        counted.push(format!(
            "zfs: slot-identity: folders missing after a removal that finished: {removed}"
        ));
    }
    if cut_off != 0 {
        counted.push(format!(
            "zfs: slot-identity: folders missing after an add that was cut off: {cut_off}"
        ));
    }
    if nothing_left != 0 {
        counted.push(format!(
            "zfs: slot-identity: folders missing with nothing left: {nothing_left}"
        ));
    }
    if !others.is_empty() {
        counted.push(format!("zfs: clone records: {}", said(&others)));
    }
    if facts.route.clones.is_empty() && facts.clone_listing.is_empty() {
        counted.push(format!("zfs: {NO_BINDINGS}"));
    }
    if needs.is_empty() {
        // `String::new` is an empty text: the section says nothing.
        return String::new();
    }
    return format!(
        "{ROUTE_SECTION_MARKER} what needs a person, from one gather of this machine's facts\n{}\n",
        needs.join("\n")
    );
}

/// What:
///  The controls of this file,
///  in their own file.
/// Why:
///  Controls stay out of the release executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a test file beside the module.
/// ```
#[cfg(test)]
#[path = "the_short_route_section_tests.rs"]
mod tests;
