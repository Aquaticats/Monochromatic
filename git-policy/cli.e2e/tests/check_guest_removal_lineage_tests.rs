//! What:
//!  One integration test crate for the removal-lineage guest group.
//! Why:
//!  The captured references,
//!  module controls and real CLI caller checks share one support module so every
//!  helper is used in this test binary without dead-code suppressions.

use monochromatic_empty_home as _;

#[path = "check_guest_removal_lineage_support/mod.rs"]
mod support;

#[path = "check_guest_removal_lineage_suite/check_guest_removal_lineage_arms_reference.rs"]
mod arms_reference;

#[path = "check_guest_removal_lineage_suite/check_guest_removal_lineage_driver_reference.rs"]
mod driver_reference;

#[path = "check_guest_removal_lineage_suite/check_guest_removal_lineage_cli_tests.rs"]
mod cli_tests;
