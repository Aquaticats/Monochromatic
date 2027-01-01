//! The warning for a forced removal depends on the compiled waits even when no pool is open.
//! The production reader used to return the value from before those waits were measured.

use super::{
    CloneFactsReads,
    LiveCloneFactsReads,
};

/// The build that can stop holders must tell a reader of the report about that possibility.
#[test]
fn the_installed_waits_enable_the_warning_about_stopping_holders() {
    let reads = LiveCloneFactsReads {
        pool: Err(String::from("reading compiled timeouts needs no pool")),
    };
    assert!(reads.the_forced_arm_is_measured());
}
