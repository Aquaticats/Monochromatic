//! What:
//!  Every check plan step 18 adds,
//!  answered once from one set of facts and returned in report order.
//! Why:
//!  The wiring run gathers the facts once and prints one list,
//!  so a check cannot judge a state another check has already changed,
//!  and the order is the design's:
//!  the device and datasets first,
//!  then the checkout's mount,
//!  the recorded identities and the store,
//!  the delegation,
//!  the handler and its records,
//!  the staging folder,
//!  its bind's propagation,
//!  the repository's staging claims,
//!  and then one group per managed clone:
//!  its state,
//!  its Git registration,
//!  its managed Git lock,
//!  its binding record,
//!  its destruction plan,
//!  its own snapshots,
//!  its origin,
//!  its retention,
//!  its blocked-removal state and the namespaces that hold it,
//!  the boot setup and the covered entry plan step 19 installs,
//!  the cancel command this build carries,
//!  the saved Kopia job and its mount check,
//!  and Sanoid's coverage step 20 decides
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "What doctor checks and prints";
//!  plan step 18,
//!  "What it builds").
//!  One clone's group follows the order a person reads the removal's own refusals in:
//!  what the slot is,
//!  what Git and the records say about it,
//!  what the plan did,
//!  what the pool holds,
//!  what it retains,
//!  and what stops a removal.
//!  Nothing here removes a staging form:
//!  the report reads first and the wiring run calls the removal after the report is written,
//!  which is why that one call is a separate function.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const reports = route_checks(facts); // one CheckReport per check, in print order
//! ```

use super::backup_coverage_checks::BackupJobFacts;
use super::blocked_removal_checks::BlockedRemovalFacts;
use super::boot_protection_checks::BootProtectionFacts;
use super::boot_setup_facts::BootSetupFacts;
use super::cancel_command_checks::CancelCommandFacts;
use super::check_outcome::{
    Check,
    CheckOutcome,
    CheckReport,
};
/// The checkout record the route's boot gate reads,
/// and the read of it the gather made.
use super::checkout_record_checks::CheckoutRecordFacts;
use super::clone_origin_checks::CloneOriginFacts;
use super::clone_retention_checks::CloneRetentionFacts;
use super::clone_snapshot_checks::CloneSnapshotFacts;
use super::clone_state_checks::CloneStateFacts;
use super::delegation_checks::check_delegation;
use super::diff_permission_hint::check_diff_permission;
use super::delegation_reply::DelegationFacts;
use super::holder_checks::HolderFacts;
use super::identity_checks::{
    ParentIdentityFacts,
    RecordsLeft,
    SlotIdentityFacts,
    check_parent_identity,
    check_slot_identity,
    recorded_slot_explanation,
};
use super::later_checks_report_lines::{
    LaterCheckFacts,
    later_checks_reports,
};
use super::managed_lock_checks::ManagedLockFacts;
use super::mount_checks::{
    MountCheckFacts,
    check_checkout_mount,
    check_checkout_propagation,
    check_nested_reachability,
};
use super::registration_checks::RegistrationFacts;
use super::removal_plan_checks::RemovalPlanFacts;
use super::route_checks_the_clones::{
    CloneReportFacts,
    clone_reports,
};
use super::sanoid_report::SanoidReport;
use super::settling_clone_checks::{
    SettlingClonesFacts,
    check_settling_clones,
};
use super::snapshot_directory_checks::snapdir_report;
use super::staging_claim_checks::{
    StagingClaimFacts,
    check_staging_claims,
};
use super::staging_folder_checks::{
    StagingBind,
    StagingFolderFacts,
    check_staging_bind_propagation,
    check_staging_folder,
};
use super::store_listing::{
    StoreListingFacts,
    check_staging_forms,
    check_store_entries,
    check_unknown_dot_entries,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_configuration::{
    HandlerConfigurationFacts,
    check_handler_configuration,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_folder_modes::{
    FolderFacts,
    check_folders_for_boot,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_installation::{
    HandlerInstallationFacts,
    check_handler_installation,
    check_root_modes,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_readiness::{
    ReadinessFacts,
    check_readiness,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_unresolved_requests::{
    RequestFacts,
    check_unresolved_requests,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_zed_wiring::{
    HandlerWiringFacts,
    check_zed_wiring,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_dataset_properties::check_dataset;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_dataset_roles::{
    DatasetFacts,
    DatasetRole,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_key_and_clones::{
    check_clone_properties,
    check_key,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_machine_prerequisites::{
    AbiFacts,
    DeviceFacts,
    PoolFacts,
    check_abi,
    check_device,
    check_pool,
};

/// What:
///  Every removal-side fact one managed clone's checks read,
///  gathered once.
/// Why:
///  One clone's state,
///  records,
///  snapshots,
///  origin and holders belong to one value,
///  so no line can describe one clone's plan beside another clone's pool answer,
///  and a control changes one field and sees exactly one answer move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CloneFacts = { state; registration; plan; snapshots; origin; retention; blocked };
/// ```
pub struct CloneFacts {
    /// What the slot is,
    /// and every live staging row the state is read with.
    pub state: CloneStateFacts,
    /// The Git registration the record names and what stands there.
    pub registration: RegistrationFacts,
    /// The managed Git lock that registration holds,
    /// in step 13's state.
    pub lock: ManagedLockFacts,
    /// The destruction plan that names this clone,
    /// when one stands.
    pub plan: RemovalPlanFacts,
    /// The clone's own snapshots beside the plan's states.
    pub snapshots: CloneSnapshotFacts,
    /// The origin the record names and its deferred-destroy mark.
    pub origin: CloneOriginFacts,
    /// What the clone and its snapshots retain.
    pub retention: CloneRetentionFacts,
    /// The blocked-removal state.
    pub blocked: BlockedRemovalFacts,
    /// The all-namespace scan's answer for this clone.
    pub holders: HolderFacts,
}

/// What:
///  Every fact plan step 18's checks read,
///  gathered once.
/// Why:
///  One value is the whole report's input,
///  so a control builds the healthy set,
///  changes one field and sees exactly one answer move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RouteFacts = { device; abi; pool; datasets; mounts; parent; slots; store; delegation; installation; configuration; folders; wiring; readiness; liveBoot; requests; noCloneMayAsk; staging; stagingBinds; clones };
/// ```
pub struct RouteFacts {
    /// `/dev/zfs` and this account's open of it.
    pub device: DeviceFacts,
    /// The layout gate's answer.
    pub abi: AbiFacts,
    /// The pool the checkout dataset names.
    pub pool: PoolFacts,
    /// The checkout,
    /// the container and each clone.
    pub datasets: Vec<DatasetFacts>,
    /// The caller's mount table.
    pub mounts: MountCheckFacts,
    /// The recorded and live parent identities.
    pub parent_identity: ParentIdentityFacts,
    /// Each listed slot's recorded identity against its live folder.
    pub slots: Vec<SlotIdentityFacts>,
    /// The store folder's listing.
    pub store: StoreListingFacts,
    /// The account's effective delegation.
    pub delegation: DelegationFacts,
    /// The handler's two installed halves.
    pub installation: HandlerInstallationFacts,
    /// The handler's configuration.
    pub configuration: HandlerConfigurationFacts,
    /// The readiness and results folders.
    pub folders: FolderFacts,
    /// ZED and the service wiring.
    pub wiring: HandlerWiringFacts,
    /// The latest readiness record.
    pub readiness: ReadinessFacts,
    /// This boot's identifier,
    /// which a record must match.
    pub live_boot: String,
    /// Each clone's request and the receipt that answers it.
    pub requests: Vec<RequestFacts>,
    /// The cache and the staging folders under it.
    pub staging: StagingFolderFacts,
    /// The repository's staging claims and the staged forms no claim describes.
    pub staging_claims: StagingClaimFacts,
    /// Every live mount under the cache with a staging name.
    pub staging_binds: Vec<StagingBind>,
    /// One group per managed clone the store lists.
    pub clones: Vec<CloneFacts>,
    /// The checkout's covered entry and the account that must own it,
    /// which plan step 19's protection is read from.
    pub boot_protection: BootProtectionFacts,
    /// The boot setup's plan,
    /// the files installed from it and the datasets measured under the checkout.
    pub boot_setup: BootSetupFacts,
    /// The checkout record the route's boot gate reads,
    /// as the gather read it at its own path.
    pub checkout_record: CheckoutRecordFacts,
    /// The cancel command this build carries,
    /// as its own grammar states it.
    pub cancel_command: CancelCommandFacts,
    /// The saved Kopia job and any local evidence for its mount check.
    /// Absent when the caller has no absolute home directory.
    pub backup: Option<BackupJobFacts>,
    /// Sanoid's coverage comparison as the coverage folder answered it,
    /// with the corrections below its line.
    pub sanoid: SanoidReport,
    /// The clones whose records say they are settling.
    pub settling: SettlingClonesFacts,
    /// What the root handler's origin snapshot mount records say.
    pub origin_snapshot_mounts: Vec<String>,
}

/// What:
///  Every report plan step 18's checks produce,
///  in print order.
/// Why:
///  The wiring run prints this list and nothing else decides the order,
///  so two runs of one machine are comparable and a control can find a line by its check's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reports = route_checks(facts); // [{ check, outcome }, ...]
/// ```
pub fn route_checks(facts: &RouteFacts) -> Vec<CheckReport> {
    // Raw facts do not say whether the machine could list every clone.
    return route_checks_with_inventory(facts, false, &RecordsLeft::default());
}

/// Only the live reader has evidence that the complete clone inventory is empty.
pub(crate) fn route_checks_with_inventory(
    facts: &RouteFacts,
    empty_inventory: bool,
    records_left: &RecordsLeft,
) -> Vec<CheckReport> {
    let mut reports: Vec<CheckReport> = Vec::new();
    reports.push(CheckReport::new(Check::Device, check_device(&facts.device)));
    reports.push(CheckReport::new(Check::Abi, check_abi(&facts.abi)));
    reports.push(CheckReport::new(Check::Pool, check_pool(&facts.pool)));
    for dataset in &facts.datasets {
        if matches!(dataset.role, DatasetRole::Clone) {
            continue;
        }
        reports.push(CheckReport::new(dataset.check(), check_dataset(dataset)));
        if let Some(report) = snapdir_report(dataset) {
            reports.push(report);
        }
    }
    reports.push(CheckReport::new(Check::Key, check_key(&facts.datasets)));
    let mut clones: Vec<DatasetFacts> = Vec::new();
    for dataset in &facts.datasets {
        if matches!(dataset.role, DatasetRole::Clone) {
            clones.push(dataset.clone());
        }
    }
    reports.push(CheckReport::new(
        Check::CloneProperties,
        check_clone_properties(&clones),
    ));
    reports.push(CheckReport::new(
        Check::CheckoutMount,
        check_checkout_mount(&facts.mounts),
    ));
    reports.push(CheckReport::new(
        Check::CheckoutPropagation,
        check_checkout_propagation(&facts.mounts),
    ));
    reports.push(CheckReport::new(
        Check::NestedReachability,
        check_nested_reachability(&facts.mounts),
    ));
    reports.push(CheckReport::new(
        Check::ParentIdentity,
        check_parent_identity(&facts.parent_identity),
    ));
    let mut give_missing_slot_advice = true;
    for slot in &facts.slots {
        let outcome = match recorded_slot_explanation(
            slot,
            &facts.store,
            &facts.mounts,
            &facts.datasets,
            &mut give_missing_slot_advice,
            records_left,
        ) {
            Some(outcome) => outcome,
            None => check_slot_identity(slot),
        };
        reports.push(CheckReport::new(Check::SlotIdentity, outcome));
    }
    reports.push(CheckReport::new(
        Check::StoreEntries,
        check_store_entries(&facts.store),
    ));
    reports.push(CheckReport::new(
        Check::StagingForms,
        check_staging_forms(&facts.store),
    ));
    reports.push(CheckReport::new(
        Check::UnknownDotEntry,
        check_unknown_dot_entries(&facts.store),
    ));
    reports.push(CheckReport::new(
        Check::Delegation,
        check_delegation(&facts.delegation),
    ));
    reports.push(CheckReport::new(
        Check::DiffPermission,
        check_diff_permission(&facts.delegation),
    ));
    reports.push(CheckReport::new(
        Check::HandlerInstallation,
        check_handler_installation(&facts.installation),
    ));
    reports.push(CheckReport::new(Check::RootModes, check_root_modes()));
    reports.push(CheckReport::new(
        Check::HandlerConfiguration,
        check_handler_configuration(&facts.configuration),
    ));
    // Both checks use the same readiness decision for this boot.
    let readiness_outcome: CheckOutcome =
        check_readiness(&facts.readiness, facts.live_boot.as_str());
    reports.push(CheckReport::new(
        Check::HandlerFolders,
        check_folders_for_boot(&facts.folders, &readiness_outcome, empty_inventory),
    ));
    reports.push(CheckReport::new(
        Check::ZedWiring,
        check_zed_wiring(&facts.wiring),
    ));
    reports.push(CheckReport::new(Check::Readiness, readiness_outcome));
    reports.push(CheckReport::new(
        Check::UnresolvedRequests,
        check_unresolved_requests(&facts.requests, facts.live_boot.as_str()),
    ));
    let snapshot_mount_outcome: CheckOutcome = if facts.origin_snapshot_mounts.is_empty() {
        CheckOutcome::Pass {
            detail: String::from("no origin snapshot mount stands"),
        }
    } else {
        CheckOutcome::Finding {
            field: String::from("mount"),
            detail: facts.origin_snapshot_mounts.join("; "),
        }
    };
    reports.push(CheckReport::new(
        Check::OriginSnapshotMount,
        snapshot_mount_outcome,
    ));
    reports.push(CheckReport::new(
        Check::StagingFolder,
        check_staging_folder(&facts.staging),
    ));
    reports.push(CheckReport::new(
        Check::StagingBindPropagation,
        check_staging_bind_propagation(&facts.staging_binds),
    ));
    reports.push(CheckReport::new(
        Check::StagingClaims,
        check_staging_claims(
            &facts.staging_claims,
            &facts.staging,
            facts.live_boot.as_str(),
        ),
    ));
    let mut clone_lines: Vec<CloneReportFacts<'_>> = Vec::new();
    for clone in &facts.clones {
        clone_lines.push(CloneReportFacts {
            state: &clone.state,
            registration: &clone.registration,
            lock: &clone.lock,
            plan: &clone.plan,
            snapshots: &clone.snapshots,
            origin: &clone.origin,
            retention: &clone.retention,
            blocked: &clone.blocked,
            holders: &clone.holders,
        });
    }
    reports.extend(clone_reports(&clone_lines));
    reports.extend(check_settling_clones(&facts.settling));
    reports.extend(later_checks_reports(&LaterCheckFacts {
        boot_protection: &facts.boot_protection,
        boot_setup: &facts.boot_setup,
        checkout_record: &facts.checkout_record,
        cancel_command: &facts.cancel_command,
        backup: facts.backup.as_ref(),
        sanoid: &facts.sanoid,
    }));
    return reports;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "route_checks_tests.rs"]
mod tests;

/// The visible clone can prevent a check of the covered folder.
#[cfg(test)]
#[path = "route_checks_mounted_slot_tests.rs"]
mod mounted_slot_tests;
