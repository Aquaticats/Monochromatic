//! What:
//!  The variable that makes a control add die after one named step.
//! Why:
//!  The plan's reader and the capture store's half-written control both ask for it,
//!  so it stands in a file of its own that both use and the two files no longer use each other.

/// The variable that makes a control add die after one named step.
pub const STOP_AFTER_VARIABLE: &str = "CLI_GIT_TEST_ONLY_ZFS_ADD_STOP_AFTER";
