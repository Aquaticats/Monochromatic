//! What:
//!  One group of report lines per managed clone,
//!  in the order a person reads one clone's removal state.
//! Why:
//!  A repository can hold several managed clones,
//!  and a plan,
//!  a registration or a holder belongs to one of them,
//!  so the lines are grouped per clone rather than mixed by check.
//!  The group is the longest run `route_checks` adds,
//!  so it lives here,
//!  `route_checks` keeps to the order of the checks before the clones,
//!  and this file keeps the code-line budget
//!  (`doc/decision/rust-files-keep-the-300-line-budget-after-the-vertical-reformat.md`;
//!  plan step 18,
//!  "What it builds").
//!  The facts one clone's lines read are lent to this file,
//!  so it names one clone's fact sets and never the whole report's input:
//!  a file of this folder uses only the files its top doc lists before it,
//!  and `route_checks.rs` is the one of the two that names the other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = cloneReports(clones); // per clone: state, registration, … in read order
//! ```

/// The binding record one clone's state carries.
use super::binding_record_checks::check_binding_record;
/// The blocked-removal state and its check.
use super::blocked_removal_checks::{
    BlockedRemovalFacts,
    check_blocked_removal,
};
/// One check's stable name,
/// what it answered,
/// and the line it prints.
use super::check_outcome::{
    Check,
    CheckOutcome,
    CheckReport,
    finding,
    unknown,
};
/// The origin one record names,
/// with the check that judges it.
use super::clone_origin_checks::{
    CloneOriginFacts,
    check_clone_origin,
};
/// What one clone and its snapshots retain,
/// with its check.
use super::clone_retention_checks::{
    CloneRetentionFacts,
    check_clone_retention,
};
/// One clone's own snapshots beside the plan's states,
/// with its check.
use super::clone_snapshot_checks::{
    CloneSnapshotFacts,
    check_clone_snapshots,
};
/// What one slot is,
/// with the check that judges it.
use super::clone_state_checks::{
    CloneStateFacts,
    check_clone_state,
};
/// The namespaces that hold one clone,
/// with the check that names them.
use super::holder_checks::{
    HolderFacts,
    check_holders,
};
/// The managed Git lock one registration holds,
/// with its check.
use super::managed_lock_checks::{
    ManagedLockFacts,
    check_managed_lock,
};
/// The Git registration one record names,
/// with the check that judges it.
use super::registration_checks::{
    RegistrationFacts,
    check_registration,
};
/// The destruction plan that names one clone,
/// with its check.
use super::removal_plan_checks::{
    PlanFileReading,
    RemovalPlanFacts,
    check_removal_plan,
};
use super::zfs_checks_reading::Reading;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
/// Distinguish a file that failed to read from a record that has no clone yet.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_readings::BindingReading;

/// What:
///  Every fact one managed clone's report lines read,
///  lent for the length of one report.
/// Why:
///  One clone's state,
///  records,
///  snapshots,
///  origin and holders belong to one value,
///  so no line can describe one clone's plan beside another clone's pool answer,
///  and a failed binding read invalidates only the answers that need it.
///  The fields are lent rather than owned,
///  so the report keeps one owner of every fact set it was built from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CloneReportFacts = { state; registration; lock; plan; snapshots; origin; retention; blocked; holders };
/// ```
pub(super) struct CloneReportFacts<'a> {
    /// What the slot is,
    /// and every live staging row the state is read with.
    pub(super) state: &'a CloneStateFacts,
    /// The Git registration the record names and what stands there.
    pub(super) registration: &'a RegistrationFacts,
    /// The managed Git lock that registration holds,
    /// in step 13's state.
    pub(super) lock: &'a ManagedLockFacts,
    /// The destruction plan that names this clone,
    /// when one stands.
    pub(super) plan: &'a RemovalPlanFacts,
    /// The clone's own snapshots beside the plan's states.
    pub(super) snapshots: &'a CloneSnapshotFacts,
    /// The origin the record names and its deferred-destroy mark.
    pub(super) origin: &'a CloneOriginFacts,
    /// What the clone and its snapshots retain.
    pub(super) retention: &'a CloneRetentionFacts,
    /// The blocked-removal state.
    pub(super) blocked: &'a BlockedRemovalFacts,
    /// The all-namespace scan's answer for this clone.
    pub(super) holders: &'a HolderFacts,
}

impl CloneReportFacts<'_> {
    /// The binding identifies the registration,
    /// the add that wrote the lock,
    /// the origin and the clone GUID used to look up a plan or holders.
    /// An unreadable record must not look like a readable add before those steps.
    fn depending_on_the_record<Facts>(
        &self,
        check: Check,
        facts: &Facts,
        assess: fn(&Facts) -> CheckOutcome,
    ) -> CheckReport {
        let outcome: CheckOutcome = match &self.state.readings.binding {
            BindingReading::Unreadable {
                reason,
            } => unknown(format!(
                "the binding record could not be read ({reason}), so the {} check cannot identify what to inspect for this slot",
                check.name()
            )),
            BindingReading::Absent | BindingReading::Record(_) => assess(facts),
        };
        return CheckReport::new(check, outcome);
    }
}

/// What:
///  One group of lines per managed clone,
///  in the order a person reads one clone's removal state.
/// Why:
///  A repository can hold several managed clones,
///  and a plan,
///  a registration or a holder belongs to one of them,
///  so the lines are grouped per clone rather than mixed by check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = clones.flatMap((clone) => [stateLine(clone), ...]);
/// ```
/// What:
///  The plan line,
///  with the name,
///  size,
///  holders and start time when the plan
///  says a clone's destruction is owed.
/// Why:
///  A person has to know what space is still used,
///  by what name,
///  which process holds it and since when,
///  even though the folder and Git's entry
///  are already gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = owedPlanReport(clone, planReport);
/// ```
fn owed_plan_report(
    clone: &CloneReportFacts<'_>,
    mut report: CheckReport,
) -> CheckReport {
    let PlanFileReading::Standing {
        path,
        plan,
    } = &clone.plan.reading
    else {
        return report;
    };
    if plan.head != HeadWord::Owed {
        return report;
    }
    let size: String = match &clone.retention.dataset {
        Reading::Read(dataset) => match dataset.used.number() {
            Some(bytes) => format!("{bytes} bytes (`used`)"),
            None => String::from("unreadable"),
        },
        Reading::Missing {
            ..
        }
        | Reading::Unreadable {
            ..
        } => String::from("unreadable"),
    };
    let holders: String = if clone.holders.holders.is_empty() {
        if clone.holders.incomplete.is_empty() {
            String::from("no namespace the scan read holds it now")
        } else {
            format!(
                "no namespace the scan read holds it now, and {} read(s) could not be completed",
                clone.holders.incomplete.len()
            )
        }
    } else {
        clone
            .holders
            .holders
            .iter()
            .map(|holder| {
                return format!(
                    "{} at {} ({})",
                    holder.namespace,
                    holder.mount_point.display(),
                    holder.process_words
                );
            })
            .collect::<Vec<String>>()
            .join("; ")
    };
    report.outcome = finding(
        "plan",
        format!(
            "the destruction of `{}` is owed at {}: the clone `{clone_dataset}` has its folder and Git entry gone, is unmounted, has size {size}, was owed since {} (when the removal wrote the plan), and waits for: {holders}. A later command or the commit service destroys the clone once its last mount copy is gone, and nothing of the clone's own snapshots is destroyed before then.",
            clone.plan.clone,
            path.display(),
            plan.facts.started,
            clone_dataset = plan.facts.clone_dataset
        ),
    );
    return report;
}

pub(super) fn clone_reports(clones: &[CloneReportFacts<'_>]) -> Vec<CheckReport> {
    let mut reports: Vec<CheckReport> = Vec::new();
    for clone in clones {
        let binding: CheckOutcome = check_binding_record(&clone.state.readings.binding);
        reports.push(CheckReport::new(
            Check::CloneState,
            check_clone_state(clone.state),
        ));
        reports.push(clone.depending_on_the_record(
            Check::Registration,
            clone.registration,
            check_registration,
        ));
        reports.push(clone.depending_on_the_record(
            Check::ManagedLock,
            clone.lock,
            check_managed_lock,
        ));
        reports.push(CheckReport::new(Check::BindingRecord, binding));
        let plan_report: CheckReport = clone.depending_on_the_record(
            Check::RemovalPlan,
            clone.plan,
            check_removal_plan,
        );
        reports.push(owed_plan_report(clone, plan_report));
        reports.push(clone.depending_on_the_record(
            Check::CloneSnapshots,
            clone.snapshots,
            check_clone_snapshots,
        ));
        reports.push(clone.depending_on_the_record(
            Check::CloneOrigin,
            clone.origin,
            check_clone_origin,
        ));
        reports.push(clone.depending_on_the_record(
            Check::CloneRetention,
            clone.retention,
            check_clone_retention,
        ));
        reports.push(clone.depending_on_the_record(
            Check::BlockedRemoval,
            clone.blocked,
            check_blocked_removal,
        ));
        reports.push(clone.depending_on_the_record(Check::Holders, clone.holders, check_holders));
    }
    return reports;
}
