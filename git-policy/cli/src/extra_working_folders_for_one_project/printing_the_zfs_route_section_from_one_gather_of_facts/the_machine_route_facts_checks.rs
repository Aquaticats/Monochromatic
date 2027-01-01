//! What:
//!  The small readings of the machine route facts:
//!  whether the clone inventory is complete and empty,
//!  and the check one report belongs to.
//! Why:
//!  The gather asks them without naming another module,
//!  and its checks sort and deduplicate by check.

use super::the_managed_worktrees_read::WorktreesRead;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::Check;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::CheckReport;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_unresolved_requests::RequestFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_dataset_roles::DatasetFacts;

/// What:
///  The check one report belongs to.
/// Why:
///  `sort_by_key` and `dedup_by_key` ask a named function rather than a closure this crate cannot keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkOfReport(report: CheckReport): Check { return report.check; }
/// ```
pub(super) fn check_of_report(report: &CheckReport) -> Check {
    return report.check;
}

/// What:
///  The check one report belongs to,
///  read through a mutable borrow.
/// Why:
///  `dedup_by_key` hands its key function a mutable report and the sort hand function takes a shared one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkOfReportMut(report: CheckReport): Check { return report.check; }
/// ```
pub(super) fn check_of_report_mut(report: &mut CheckReport) -> Check {
    return report.check;
}

/// What:
///  Distinguish a complete empty inventory from lists that stayed empty after a failed read.
/// Why:
///  A clone can lack a binding and an unfinished add can lack a readable request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return complete && !bindings.length && !requests.length && !datasets.some(isClone);
/// ```
pub(super) fn empty_clone_inventory(
    datasets: &[DatasetFacts],
    worktrees: &WorktreesRead,
    requests: &[RequestFacts],
    unread: &[CheckReport],
) -> bool {
    // Stop on the first reason a receipt could be needed.
    if worktrees.incomplete || !worktrees.clones.is_empty() || !requests.is_empty() {
        return false;
    }
    for dataset in datasets.iter() {
        if dataset.check() == Check::CloneProperties {
            return false;
        }
    }
    for report in unread.iter() {
        if matches!(
            report.check,
            Check::CloneProperties | Check::UnresolvedRequests
        ) {
            return false;
        }
    }
    return true;
}
