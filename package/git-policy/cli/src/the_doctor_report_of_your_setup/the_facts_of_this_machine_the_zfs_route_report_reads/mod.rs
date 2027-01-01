//! Reads,
//! once,
//! every fact of this machine that the doctor command's ZFS report checks:
//! the disk device and its driver,
//! the pool of instantly copied folders,
//! the folders mounted from it,
//! the store of the route's identities,
//! and the records the route keeps.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `the_route_places.rs`:
//!   every path a machine fact is read from,
//!   the release's own and a control's fixture.
//! - `the_machines_pool_answers.rs`:
//!   the five questions the kernel and the pool answer,
//!   behind the one seam a control scripts,
//!   and the two readings a boot setup's facts take of those replies:
//!   the key-loading unit and every dataset under the checkout.
//! - `the_unknown_a_failed_read_answers.rs`:
//!   the report line one failed read answers.
//! - `the_covered_entry_read.rs`:
//!   the entry at the checkout path and the account the folder above it is on,
//!   as the boot protection's check judges them.
//! - `one_look_at_a_path.rs`:
//!   what one look at one path answered.
//! - `the_route_layout.rs`:
//!   the checkout's path and the two datasets,
//!   read from the handler's configuration.
//! - `the_device_the_gate_and_the_pool.rs`:
//!   the device's facts,
//!   the pool's name and its own identity.
//! - `the_datasets_read.rs`:
//!   the checkout,
//!   the container and its clones,
//!   then one walk for the boot settings and the snapshot tree.
//! - `the_boot_setup_read.rs`:
//!   the boot setup's plan read at each install path,
//!   the key-loading unit the checkout's encryption root names,
//!   and every dataset under the checkout with its `canmount` value.
//! - `the_checkout_record_read.rs`:
//!   the one record the route's boot gate reads,
//!   read through the release's own reader of that file.
//! - `the_mount_table_read.rs`:
//!   the caller's own mount table.
//! - `the_boot_identity_read.rs`:
//!   this boot's identifier.
//! - `the_store_and_the_identities.rs`:
//!   the store's listing,
//!   the parent identity and each listed slot's identity.
//! - `the_handler_paths_read.rs`:
//!   the installed halves,
//!   the configuration,
//!   the two folders and ZED's wiring.
//! - `the_readiness_record_read.rs`:
//!   the latest readiness record.
//! - `the_clone_requests_read.rs`:
//!   each clone's request and the receipt that answers it.
//! - `the_staging_folders_read.rs`:
//!   the staging folders under the account's cache.
//! - `the_staging_records_read.rs` reads the cache records for the claim listing.
//! - `the_staging_claims_read.rs`:
//!   the repository's staging claims and the staged-folder record beside each claim's folder.
//! - `the_cancel_command_read.rs`:
//!   the command's word and usage from this build.
//! - `the_saved_backup_job.rs`:
//!   the saved Kopia unit with its mount check and the corresponding mount row.
//! - `the_sanoid_coverage_read.rs`:
//!   the configuration and the dataset that holds the package store folders chromapm names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const gathered = gatherTheMachineRouteFacts(); // { route, unread } | { why }
//! const report = routeChecks(gathered.route);
//! const section = theMachinesRouteSection(); // what `doctor` prints
//! ```
/// What one look at one path answered.
mod one_look_at_a_path;

/// This boot's identifier.
pub(crate) mod the_boot_identity_read;

/// The plan's files,
/// the key unit,
/// and the datasets under the checkout.
pub(crate) mod the_boot_setup_read;

/// The command as it is built.
pub(crate) mod the_cancel_command_read;

/// The one record the route's boot gate reads.
pub(crate) mod the_checkout_record_read;

/// Each clone's request and the receipt that answers it.
pub(crate) mod the_clone_requests_read;

/// The checkout's covered entry,
/// read with `statx(2)` and the account the folder above it is on,
/// as the boot protection's facts.
pub(crate) mod the_covered_entry_read;

/// The datasets the checks judge.
pub(crate) mod the_datasets_read;

/// The device,
/// the gate and the pool.
pub(crate) mod the_device_the_gate_and_the_pool;

/// The account's saved backup job and the mount row its precondition needs.
pub(crate) mod the_saved_backup_job;

/// The snapshot check over the same pool walk as the boot checks.
pub(crate) mod the_sanoid_coverage_read;

/// The handler's installed paths and ZED's wiring.
pub(crate) mod the_handler_paths_read;

/// The kernel's answers and the release's own,
/// behind one seam.
pub(crate) mod the_machines_pool_answers;

/// The caller's mount table.
pub(crate) mod the_mount_table_read;

/// The latest readiness record.
pub(crate) mod the_readiness_record_read;

/// The checkout's path and the two datasets.
pub(crate) mod the_route_layout;

/// Every path a machine fact is read from.
pub(crate) mod the_route_places;

/// The staging folders under the account's cache.
pub(crate) mod the_staging_folders_read;

/// The repository's staging claims and the record beside each one's folder.
pub(crate) mod the_staging_claims_read;

/// The records that live beside the staged directories.
pub(crate) mod the_staging_records_read;

/// The store,
/// the parent identity and each slot's identity.
pub(crate) mod the_store_and_the_identities;

/// The report line one failed read answers.
pub(crate) mod the_unknown_a_failed_read_answers;

/// The pool a control scripts,
/// never part of the release executable.
#[cfg(test)]
pub(crate) mod a_scripted_pool_for_each_control;

/// One fixture of the places and readers a control gathers over.
#[cfg(test)]
pub(crate) mod one_fixtures_places_and_readers;
