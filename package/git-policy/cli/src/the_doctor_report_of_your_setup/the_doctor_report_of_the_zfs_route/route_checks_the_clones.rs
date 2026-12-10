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
    RemovalPlanFacts,
    check_removal_plan,
};

/// What:
///  Every fact one managed clone's report lines read,
///  lent for the length of one report.
/// Why:
///  One clone's state,
///  records,
///  snapshots,
///  origin and holders belong to one value,
///  so no line can describe one clone's plan beside another clone's pool answer,
///  and a control changes one field and sees exactly one answer move.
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
pub(super) fn clone_reports(clones: &[CloneReportFacts<'_>]) -> Vec<CheckReport> {
    let mut reports: Vec<CheckReport> = Vec::new();
    for clone in clones {
        let binding: CheckOutcome = check_binding_record(&clone.state.readings.binding);
        reports.push(CheckReport::new(
            Check::CloneState,
            check_clone_state(clone.state),
        ));
        reports.push(CheckReport::new(
            Check::Registration,
            check_registration(clone.registration),
        ));
        reports.push(CheckReport::new(
            Check::ManagedLock,
            check_managed_lock(clone.lock),
        ));
        reports.push(CheckReport::new(Check::BindingRecord, binding));
        reports.push(CheckReport::new(
            Check::RemovalPlan,
            check_removal_plan(clone.plan),
        ));
        reports.push(CheckReport::new(
            Check::CloneSnapshots,
            check_clone_snapshots(clone.snapshots),
        ));
        reports.push(CheckReport::new(
            Check::CloneOrigin,
            check_clone_origin(clone.origin),
        ));
        reports.push(CheckReport::new(
            Check::CloneRetention,
            check_clone_retention(clone.retention),
        ));
        reports.push(CheckReport::new(
            Check::BlockedRemoval,
            check_blocked_removal(clone.blocked),
        ));
        reports.push(CheckReport::new(
            Check::Holders,
            check_holders(clone.holders),
        ));
    }
    return reports;
}
