//! What the doctor command prints about this machine and this checkout:
//! the hooks,
//! settings and file watching,
//! the ZFS route's device,
//! dataset and mount checks,
//! the sanoid.conf sections that cover the home folder,
//! and the coverage check with the corrections it writes and what the space guard can prune.

pub mod checking_that_your_setup_works;
pub mod checking_the_coverage_and_the_space_guard_and_naming_each_drift;
pub mod the_doctor_report_of_the_zfs_route;
pub mod the_facts_of_this_machine_the_zfs_route_report_reads;
pub mod what_the_coverage_check_compares_and_the_corrections_it_writes;
