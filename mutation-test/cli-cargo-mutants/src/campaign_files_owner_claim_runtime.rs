//! What:
//!  The process id and filesystem roots used to judge one campaign claim owner.
//! Why:
//!  Production reads this process and `/proc`,
//!  while controls can supply a disposable fake process tree with the same code.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! { selfPid: number; procRoot: string; bootIdPath: string };
//! ```

/// Import the default process filesystem root and boot id path.
use crate::claim_identity_process_identity::{
    DEFAULT_BOOT_ID_PATH,
    DEFAULT_PROC_ROOT,
};

/// What:
///  `ClaimRuntime` names the process id and filesystem roots used to judge owners.
/// Why:
///  Every liveness read takes these values so production and controls share one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { selfPid: number; procRoot: string; bootIdPath: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimRuntime {
    /// This process's id in the proc tree.
    pub self_pid: u64,
    /// Process filesystem root.
    pub proc_root: String,
    /// File holding the current boot id.
    pub boot_id_path: String,
}

/// What:
///  `impl ClaimRuntime` builds the host runtime used by production owner checks.
/// Why:
///  Production entry points judge owners with this process and the host proc files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { selfPid: process.pid, procRoot: '/proc', bootIdPath: '/proc/sys/kernel/random/boot_id' };
/// ```
impl ClaimRuntime {
    /// What:
    ///  `system()` builds the runtime for this process and the host proc files.
    /// Why:
    ///  Production entry points judge owners with the machine's own identity files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { selfPid: process.pid, procRoot: '/proc', bootIdPath: '/proc/sys/kernel/random/boot_id' };
    /// ```
    pub fn system() -> Self {
        return Self {
            self_pid: u64::from(std::process::id()),
            proc_root: String::from(DEFAULT_PROC_ROOT),
            boot_id_path: String::from(DEFAULT_BOOT_ID_PATH),
        };
    }
}
