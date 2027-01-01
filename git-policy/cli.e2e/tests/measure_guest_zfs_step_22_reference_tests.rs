//! What:
//!  Replay the captured step 22 guest driver reference corpus against the
//!  Rust module with an inert recording runner and disposable case folders.
//! Why:
//!  Every captured command line,
//!  argument array,
//!  log file,
//!  failure line and rejection path stays pinned while the port runs no guest,
//!  container or ZFS tool.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await describe({ name: 'measure_guest_zfs_step_22', children: [...] });
//! ```

use monochromatic_empty_home as _;

#[path = "measure_guest_zfs_step_22_support/measure_guest_zfs_step_22_fixture_support.rs"]
mod fixture_support;

#[path = "measure_guest_zfs_step_22_support/measure_guest_zfs_step_22_scenario_support.rs"]
mod scenario_support;

#[path = "measure_guest_zfs_step_22_support/measure_guest_zfs_step_22_runner_support.rs"]
mod runner_support;

#[path = "measure_guest_zfs_step_22_support/measure_guest_zfs_step_22_runner_trait_support.rs"]
mod runner_trait_support;

#[path = "measure_guest_zfs_step_22_support/measure_guest_zfs_step_22_reporting_support.rs"]
mod reporting_support;

#[path = "measure_guest_zfs_step_22_support/measure_guest_zfs_step_22_cli_case_support.rs"]
mod cli_case_support;

#[path = "measure_guest_zfs_step_22_support/measure_guest_zfs_step_22_constants_reference_tests.rs"]
mod constants_reference_tests;

#[path = "measure_guest_zfs_step_22_support/measure_guest_zfs_step_22_host_shared_log_reference_tests.rs"]
mod host_shared_log_reference_tests;

#[path = "measure_guest_zfs_step_22_support/measure_guest_zfs_step_22_readers_reference_tests.rs"]
mod readers_reference_tests;

#[path = "measure_guest_zfs_step_22_support/measure_guest_zfs_step_22_cli_reference_tests.rs"]
mod cli_reference_tests;
