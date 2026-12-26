//! What:
//!  The facts one clone's checks and the whole report's checks read.
//! Why:
//!  They are the shapes the gather fills and the checks read,
//!  apart from the list the checks produce.

use super::backup_coverage_checks::BackupJobFacts;
use super::blocked_removal_checks::BlockedRemovalFacts;
use super::boot_protection_checks::BootProtectionFacts;
use super::boot_setup_facts::BootSetupFacts;
use super::cancel_command_checks::CancelCommandFacts;
use super::checkout_record_checks::CheckoutRecordFacts;
use super::clone_origin_checks::CloneOriginFacts;
use super::clone_retention_checks::CloneRetentionFacts;
use super::clone_snapshot_checks::CloneSnapshotFacts;
use super::clone_state_checks::CloneStateFacts;
use super::delegation_reply::DelegationFacts;
use super::holder_checks::HolderFacts;
use super::identity_checks::ParentIdentityFacts;
use super::identity_checks::SlotIdentityFacts;
use super::managed_lock_checks::ManagedLockFacts;
use super::mount_checks::MountCheckFacts;
use super::registration_checks::RegistrationFacts;
use super::removal_plan_checks::RemovalPlanFacts;
use super::sanoid_report::SanoidReport;
use super::settling_clone_checks::SettlingClonesFacts;
use super::staging_claim_checks::StagingClaimFacts;
use super::staging_folder_checks::StagingBind;
use super::staging_folder_checks::StagingFolderFacts;
use super::store_listing::StoreListingFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_configuration::HandlerConfigurationFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_folder_modes::FolderFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_installation::HandlerInstallationFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_readiness::ReadinessFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_unresolved_requests::RequestFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_zed_wiring::HandlerWiringFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_dataset_roles::DatasetFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_machine_prerequisites::AbiFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_machine_prerequisites::DeviceFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_machine_prerequisites::PoolFacts;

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
