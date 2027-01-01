//! What:
//!  What both forms of the route section are built from:
//!  the heading's marker,
//!  the lines in the checks' order with each unknown in its place,
//!  and the further lines that follow a check's own.
//! Why:
//!  The long form and the short one must answer from the same lines,
//!  and each may not use the other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = theLinesTheSectionPrints(facts);
//! ```

/// The gathered value the lines are answered from.
use super::the_machines_route_facts::MachineRouteFacts;
/// One check and its answer.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::{
    Check,
    CheckOutcome,
    CheckReport,
};
/// Every check's answer from one set of facts.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_checks::route_checks_with_inventory;

/// What:
///  The start of the ZFS heading in the report.
///  Check summaries start with `zfs:` and a repair may span several lines.
/// Why:
///  This marker identifies the section on standard error.
///  Read the following lines too so the report keeps the setting or command a finding asks the reader to use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROUTE_SECTION_MARKER = 'git monochromatic-git-policy-cli doctor: zfs route:';
/// ```
pub(crate) const ROUTE_SECTION_MARKER: &str = "git monochromatic-git-policy-cli doctor: zfs route:";

/// The account could list the records and nothing needs a per-clone check.
pub(super) const NO_BINDINGS: &str = "no managed worktree bindings were found in the checkout";

/// What:
///  The Sanoid comparison's evidence and corrections in their original order.
/// Why:
///  The summary names the affected fields.
///  Only the details name their datasets and repairs.
///  A partial comparison can prove a drift before it stops.
///  Its final reason already appears in the summary,
///  and a refused read replaces the whole comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const details = unreadSanoid ? [] : reasonAtEnd ? lines.slice(0, -1) : lines;
/// ```
fn the_sanoid_details(facts: &MachineRouteFacts) -> &[String] {
    for read in facts.unread.iter() {
        if read.check == Check::Sanoid {
            return &[];
        }
    }
    let comparison = &facts.route.sanoid;
    if let CheckOutcome::Unknown {
        reason,
    } = &comparison.outcome
        && let Some((last, findings)) = comparison.lines.split_last()
        && last.strip_prefix("unknown: ") == Some(reason.as_str())
    {
        return findings;
    }
    return &comparison.lines;
}

/// The lines that follow one check's own line:
/// Sanoid's evidence and corrections,
/// and the sweep's progress under readiness.
pub(super) fn the_details_under(
    facts: &MachineRouteFacts,
    check: Check,
) -> &[String] {
    return match check {
        Check::Sanoid => the_sanoid_details(facts),
        Check::Readiness => &facts.sweep_progress,
        // `&[]` lends an empty list: the other checks have no further lines.
        _ => &[],
    };
}

/// What:
///  Every line the section prints,
///  in the checks' order,
///  with the gather's unknown standing where its check's own line would.
/// Why:
///  A list a failed read left empty answers a pass without proving anything,
///  so the gather records the unknown beside the facts,
///  and this puts that unknown in the line's own place rather than after every check,
///  where a person would read a pass and a refusal about the same check.
///  A check the report prints no line for,
///  as a slot's identity is when no slot was listed,
///  still takes its unknown,
///  placed where the design's order puts it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = theLinesTheSectionPrints(facts); // routeChecks(facts.route) with each unread's check replaced by its unknown
/// ```
pub(super) fn the_lines_the_section_prints(facts: &MachineRouteFacts) -> Vec<CheckReport> {
    // What:     `route_checks` answers every check from the gathered facts, in the design's order.
    // Why:      The section prints that list and decides no order of its own.
    let mut lines: Vec<CheckReport> = route_checks_with_inventory(
        &facts.route,
        facts.empty_inventory,
        &facts.needing_nobody.records_left,
    );
    for unread in &facts.unread {
        // What:     `position` finds the first line of the check the failed read fed.
        // Why:      The unknown takes that line's place, so the two never stand for one check.
        let mut first: Option<usize> = None;
        for (at, report) in lines.iter().enumerate() {
            if report.check == unread.check {
                first = Some(at);
                break;
            }
        }
        // What:     `match` takes the first line's place where one stands, and otherwise the place the design orders this check at.
        // Why:      A check no line was printed for still reads where its neighbours are read.
        let at: usize = match first {
            Some(index) => index,
            None => {
                let mut after: Option<usize> = None;
                for (at, report) in lines.iter().enumerate() {
                    if report.check > unread.check {
                        after = Some(at);
                        break;
                    }
                }
                after.unwrap_or(lines.len())
            }
        };
        // What:     `retain` drops every other line of that check, and `insert` writes the unknown where the first one stood.
        // Why:      One unknown stands for the check, whatever count of slots or datasets its lines would have covered.
        let mut kept: Vec<CheckReport> = Vec::new();
        for report in lines.into_iter() {
            if report.check != unread.check {
                kept.push(report);
            }
        }
        lines = kept;
        lines.insert(at, unread.clone());
    }
    return lines;
}
