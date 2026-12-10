//! What:
//!  The checks plan step 18 of the ZFS route adds to
//!  `git monochromatic-git-policy-cli doctor`:
//!  the device,
//!  ABI and dataset facts,
//!  the checkout mount and its propagation,
//!  the snapshot directories' visibility on the checkout dataset and the clone
//!  container,
//!  the recorded parent and slot identities,
//!  the slot identity store's folder listing,
//!  the removal of the two staging forms a killed writer left,
//!  the effective delegation,
//!  the handler's installation and its folders,
//!  ZED and service wiring,
//!  the latest readiness and unresolved requests,
//!  the staging folder and its bind's propagation,
//!  the holders of a clone,
//!  the boot setup plan step 19 installs and the checkout's covered entry,
//!  the cancel command step 17 built,
//!  the backup coverage plan step 19 owes,
//!  and Sanoid's coverage plan step 20 decides.
//! Why:
//!  The step's checks are read-only apart from the two staging forms it
//!  removes,
//!  and each answers one of three things:
//!  a pass,
//!  a finding naming the failing field or path component,
//!  or unknown with the reason it could not read or prove the fact
//!  (`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 18,
//!  "What it builds";
//!  `package/git-policy/cli/SPEC.md`,
//!  "### Doctor").
//!  Every check takes its facts as a value,
//!  so the wording and the decision are tested on built facts and a control
//!  never opens this machine's `/dev/zfs`,
//!  store or receipts.
//!  The facts themselves are gathered once from the live system by
//!  `machine_route_facts`,
//!  and `doctor` calls that gather and this folder's `route_checks` together:
//!  the report the route prints is the one `extra_working_folders_for_one_project::printing_the_zfs_route_section_from_one_gather_of_facts::the_route_section`
//!  builds,
//!  one line per check in this folder's order.
//!  The add route's preflight gathers the same delegation through `grants_of`
//!  for its own refusal,
//!  which is the second caller of a check here
//!  (`extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_grants`).
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `boot_setup_facts.rs`
//! - `check_outcome.rs`: What one `doctor` check answered: a pass with what it read, a finding naming the failing field or.
//! - `backup_coverage_checks.rs`
//! - `binding_record_checks.rs`: The binding record one managed slot's add wrote, as the lines a person reads: the phase, the claim.
//! - `boot_protection_checks.rs`
//! - `cancel_command_checks.rs`
//! - `checkout_record_checks.rs`
//! - `clone_facts_live_pool.rs`
//! - `delegation_checks_permissions.rs`
//! - `delegation_reply.rs`: The kernel's delegation reply and the grant model it becomes: who a grant names, how widely it.
//! - `delegation_checks_grant_commands.rs`
//! - `delegation_checks_narrowing.rs`
//! - `delegation_checks_forbidden_grants.rs`
//! - `delegation_checks.rs`: The account's effective delegation over the route's datasets, including the grants an ancestor.
//! - `handler_checks.rs`: The one executable the route's root modes run as, its installation, its root-owned configuration.
//! - `handler_checks_paths_and_modes.rs`
//! - `clone_facts_live_answers.rs`
//! - `handler_checks_configuration.rs`
//! - `handler_checks_folder_modes.rs`
//! - `handler_checks_installation.rs`
//! - `handler_checks_readiness.rs`
//! - `handler_checks_unresolved_requests.rs`
//! - `handler_checks_zed_wiring.rs`
//! - `holder_checks.rs`: The namespaces that hold a clone, read from the all-namespace scan's result.
//! - `identity_checks.rs`: The recorded parent and slot identities against the live folders, naming the failing field or path.
//! - `managed_lock_checks.rs`: The line one managed clone slot's Git lock prints: the wrapper's verified lock, its cut-short twin.
//! - `mount_checks.rs`: The checkout's own mount, its propagation, the caller's visibility and every dataset mounted under.
//! - `registration_checks.rs`: The Git registration one managed slot's record names: the complete registration Git lists the.
//! - `removal_plan_checks.rs`: The destruction plan one removal leaves for one clone, as the line a person reads: the moment it.
//! - `blocked_removal_checks.rs`: The blocked-removal state one clone stands in: the `unmount` intent that stands on it, the.
//! - `sanoid_report.rs`
//! - `staging_folder_checks.rs`: The staging folders a removal leaves under the account's cache, and the propagation of the private.
//! - `clone_state_checks.rs`: What one managed slot is, for the ZFS section of `doctor`'s report: the clone mounted at its slot.
//! - `store_listing.rs`: The slot identity store's folder listing as plan step 18 reports it: the entry count beside the.
//! - `store_staging_removal.rs`: The one removal plan step 18 performs: the two known staging forms a killed writer left in the slot.
//! - `zfs_checks_limits.rs`
//! - `boot_setup_checks.rs`
//! - `later_checks_report_lines.rs`
//! - `zfs_checks_reading.rs`
//! - `clone_origin_checks.rs`: The origin each living clone names, and the state of its deferred-destroy mark: the origin dataset.
//! - `clone_retention_checks.rs`: What one clone and its own snapshots retain, in named ZFS accounting fields: each object's `used`.
//! - `clone_snapshot_checks.rs`: The clone's own snapshots, read from the pool, beside the states the destruction plan records for.
//! - `route_checks_the_clones.rs`
//! - `zfs_checks_dataset_roles.rs`
//! - `snapshot_directory_checks.rs`: The `snapdir` of the checkout dataset and of the clone container, each reported where it is not.
//! - `zfs_checks_dataset_properties.rs`
//! - `zfs_checks.rs`: The checks plan step 18 runs before anything else: `/dev/zfs` and the account's open of it, the.
//! - `zfs_checks_key_and_clones.rs`
//! - `zfs_checks_machine_prerequisites.rs`
//! - `route_checks.rs`: Every check plan step 18 adds, answered once from one set of facts and returned in report order.
//! - `clone_facts_gathering.rs`
//! - `clone_facts_gathering_holders.rs`
//! - `clone_facts_gathering_records.rs`
//! - `clone_facts_gathering_retention.rs`
//! - `clone_facts_live_reads.rs`
//! - `clone_facts_reads.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const reports = routeChecks(facts); // [{ check: 'checkout-mount', outcome: { kind: 'pass', detail } }]
//! ```

/// What one check answered,
/// the checks' stable names and the printed line.
pub mod check_outcome;

/// The numbers and words the kernel and the design fix.
pub mod zfs_checks_limits;

/// What a read of one dataset answered.
pub mod zfs_checks_reading;

/// The device,
/// the ABI verdict and the pool.
pub mod zfs_checks_machine_prerequisites;

/// A dataset's role and the facts a read of it answered.
pub mod zfs_checks_dataset_roles;

/// One dataset against the properties its role requires.
pub mod zfs_checks_dataset_properties;

/// The encryption key of each dataset and every clone's properties.
pub mod zfs_checks_key_and_clones;

/// The device,
/// ABI,
/// pool,
/// dataset,
/// key and property checks,
/// one report per dataset.
pub mod zfs_checks;

/// The `snapdir` of the checkout dataset and of the clone container.
pub mod snapshot_directory_checks;

/// The checkout's mount,
/// its propagation and the nested mounts' reachability.
pub mod mount_checks;

/// The slot identity store's folder listing.
pub mod store_listing;

/// The removal of the two known staging forms.
pub mod store_staging_removal;

/// The recorded parent and slot identities against the live folders.
pub mod identity_checks;

/// The kernel's delegation reply and the grant model it becomes.
pub mod delegation_reply;

/// The permissions the design requires and forbids.
pub mod delegation_checks_permissions;

/// How a required permission was met,
/// and the commands that move a grant.
pub mod delegation_checks_grant_commands;

/// The wider grants a person narrows.
pub mod delegation_checks_narrowing;

/// The lineage-changing grants the account holds or would come to hold.
pub mod delegation_checks_forbidden_grants;

/// The effective delegation and the lineage-changing grants' absence.
pub mod delegation_checks;

/// What one look at a path answered,
/// and the paths,
/// owners and modes every handler check compares against.
pub mod handler_checks_paths_and_modes;

/// The installed halves and the root modes the one executable must answer.
pub mod handler_checks_installation;

/// The handler's configuration file.
pub mod handler_checks_configuration;

/// The two root-owned folders.
pub mod handler_checks_folder_modes;

/// ZED's unit,
/// its enablement and the other zedlets.
pub mod handler_checks_zed_wiring;

/// The latest readiness record.
pub mod handler_checks_readiness;

/// The clone requests no receipt of this boot answers.
pub mod handler_checks_unresolved_requests;

/// The handler's installation,
/// folders,
/// wiring,
/// readiness and unresolved requests.
pub mod handler_checks;

/// The staging folder and its live bind's propagation.
pub mod staging_folder_checks;

/// The namespaces that hold a clone.
pub mod holder_checks;

/// What one managed slot is.
pub mod clone_state_checks;

/// The Git registration one slot's record names.
pub mod registration_checks;

/// The sentence one slot's managed Git lock prints.
pub mod managed_lock_checks;

/// The binding record one add wrote.
pub mod binding_record_checks;

/// The destruction plan one removal left.
pub mod removal_plan_checks;

/// The clone's own snapshots beside the plan's states.
pub mod clone_snapshot_checks;

/// The origin each clone names and its deferred-destroy mark.
pub mod clone_origin_checks;

/// What one clone and its snapshots retain.
pub mod clone_retention_checks;

/// The blocked-removal state of one clone.
pub mod blocked_removal_checks;

/// The values the boot setup's texts are read from and what stands on the
/// machine.
pub mod boot_setup_facts;

/// The boot and shutdown units against the installed files and the datasets.
pub mod boot_setup_checks;

/// The checkout record the route's boot gate reads.
pub mod checkout_record_checks;

/// The immutable covered entry's three answers.
pub mod boot_protection_checks;

/// The cancel command this build carries.
pub mod cancel_command_checks;

/// The backup coverage the arm that reads it is not built for.
pub mod backup_coverage_checks;

/// Sanoid's coverage comparison as this report takes it.
pub mod sanoid_report;

/// The report lines of the checks plan steps 17,
/// 19 and 20 add.
pub mod later_checks_report_lines;

/// Every check's answer in one list.
pub mod route_checks;

/// One group of lines per managed clone,
/// in the order a person reads one clone's removal state.
pub mod route_checks_the_clones;

/// Every read one managed clone's lines take,
/// as one seam a control scripts.
pub mod clone_facts_reads;

/// The namespaces that hold one clone.
pub mod clone_facts_gathering_holders;

/// The registration one record names,
/// and the origin with its mark.
pub mod clone_facts_gathering_records;

/// What one clone and its own snapshots retain.
pub mod clone_facts_gathering_retention;

/// One managed clone's fact set,
/// gathered from one request and one set of reads.
pub mod clone_facts_gathering;

/// The two answers this machine gives without a pool.
pub mod clone_facts_live_answers;

/// The two shapes the gatherer's pool reads take of one gated device.
pub mod clone_facts_live_pool;

/// The release answers to that seam.
pub mod clone_facts_live_reads;

/// The facts a control builds for every check in this folder,
/// never part of the release executable:
/// the names,
/// the paths,
/// the datasets,
/// the mount table with the staging folder,
/// the store and its identities,
/// the delegation,
/// the handler,
/// one healthy clone,
/// and the one fact set every control starts from.
#[cfg(test)]
#[path = "route_test_facts.rs"]
pub(crate) mod route_test_facts;

/// The names every healthy fact of this folder is built from.
#[cfg(test)]
pub(crate) mod route_test_facts_names;

/// One path at the state a healthy route shows.
#[cfg(test)]
mod route_test_facts_paths;

/// One healthy dataset of each role.
#[cfg(test)]
pub(crate) mod route_test_facts_datasets;

/// The mount table and the staging folder.
#[cfg(test)]
pub(crate) mod route_test_facts_mounts_and_staging_folder;

/// The store's listing and the identities it records.
#[cfg(test)]
mod route_test_facts_store_and_identities;

/// The decided grants and the delegation they make.
#[cfg(test)]
pub(crate) mod route_test_facts_delegation;

/// The handler's halves,
/// folders,
/// wiring,
/// readiness and requests.
#[cfg(test)]
mod route_test_facts_handler;

/// One managed clone at the design's healthy state.
#[cfg(test)]
pub(crate) mod route_test_facts_clone;

/// The covered entry,
/// the boot setup and the Sanoid comparison of a healthy machine.
#[cfg(test)]
pub(crate) mod route_test_facts_boot_and_sanoid;

/// The removal-side lines' guest arm,
/// compiled for tests only and run in the throwaway guest.
#[cfg(test)]
#[path = "clone_lines_guest_arm_tests.rs"]
mod clone_lines_guest_arm_tests;

/// The gatherer's controls,
/// and the guest arm that reads six clones of one repository.
#[cfg(test)]
#[path = "clone_facts_gathering_tests.rs"]
mod clone_facts_gathering_tests;

/// The gatherer's guest arm,
/// compiled for tests only and run in the throwaway guest.
#[cfg(test)]
#[path = "clone_facts_guest_arm_tests.rs"]
mod clone_facts_guest_arm_tests;
