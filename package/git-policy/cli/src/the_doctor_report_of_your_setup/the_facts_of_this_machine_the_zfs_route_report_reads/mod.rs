//! Reads, once, every fact of this machine that the doctor command's ZFS report checks: the disk device and its driver, the pool of instantly copied folders, the folders mounted from it, the store of the route's identities, and the records the route keeps.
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
//!   the container and every clone below it.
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
//! - `the_facts_a_later_step_owns.rs`:
//!   the four facts plan steps 19 and 20 own,
//!   three stated as not read and the cancel command's read from the build.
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
mod the_boot_identity_read;

/// The plan's files,
/// the key unit,
/// and the datasets under the checkout.
mod the_boot_setup_read;

/// The one record the route's boot gate reads.
mod the_checkout_record_read;

/// Each clone's request and the receipt that answers it.
mod the_clone_requests_read;

/// The checkout's covered entry,
/// read with `statx(2)` and the account the folder above it is on,
/// as the boot protection's facts.
mod the_covered_entry_read;

/// The datasets the checks judge.
mod the_datasets_read;

/// The device,
/// the gate and the pool.
mod the_device_the_gate_and_the_pool;

/// The four facts plan steps 19 and 20 own,
/// which this gather states as not read.
mod the_facts_a_later_step_owns;

/// The handler's installed paths and ZED's wiring.
mod the_handler_paths_read;

/// The kernel's answers and the release's own,
/// behind one seam.
mod the_machines_pool_answers;

/// The caller's mount table.
mod the_mount_table_read;

/// The latest readiness record.
mod the_readiness_record_read;

/// The checkout's path and the two datasets.
mod the_route_layout;

/// Every path a machine fact is read from.
mod the_route_places;

/// The staging folders under the account's cache.
mod the_staging_folders_read;

/// The store,
/// the parent identity and each slot's identity.
mod the_store_and_the_identities;

/// The report line one failed read answers.
mod the_unknown_a_failed_read_answers;

/// The pool a control scripts,
/// never part of the release executable.
#[cfg(test)]
mod a_scripted_pool_for_each_control;

/// One fixture of the places and readers a control gathers over.
#[cfg(test)]
mod one_fixtures_places_and_readers;
