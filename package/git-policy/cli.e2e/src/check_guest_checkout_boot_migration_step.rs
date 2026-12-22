//! What:
//!  One step of the migration page as the guest runs it.
//! Why:
//!  The step table,
//!  the doctor report and the unmounted reading share one typed record.

/// One migration step with its commands and optional claim lines.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MigrationStep {
    /// The step's name in the log's file name.
    pub name: String,
    /// The page's section the step belongs to.
    pub section: String,
    /// The commands,
    /// run with `set -eu -x`.
    pub commands: Vec<String>,
    /// Lines this step's log must carry.
    pub markers: Option<Vec<String>>,
    /// The log this step writes,
    /// absent for the default name.
    pub log: Option<String>,
    /// The bound this step gets,
    /// absent for the default.
    pub timeout_milliseconds: Option<i64>,
}
