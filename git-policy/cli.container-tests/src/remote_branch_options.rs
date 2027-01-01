//! What:
//!  The caller options,
//!  clock,
//!  sleep and default root of one branch check.
//! Why:
//!  Production passes real clock and sleep functions while tests replace them with deterministic closures.
//!
//! In TS you would write (pseudocode):
//! ```ts
//! type BranchRunOptions = { root, environment, landingCommand, print, now, sleep, logDirectory };
//! ```

/// Import the branch environment record.
use crate::remote_branch_commands::BranchEnvironment;
/// Import path helpers for the default repository root.
use std::path::Path;
/// Import the owned path type:
/// the default repository root is resolved from the crate's manifest directory and stored in the options.
use std::path::PathBuf;
/// Import clock and sleep types for the production defaults.
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// What:
///  `BranchRunOptions` holds the caller's folder,
///  environment,
///  landing command,
///  output sink,
///  clock,
///  sleep and log folder.
///  Its sibling a long parameter list would make every call unreadable.
/// Why:
///  Tests replace the clock,
///  sleep,
///  landing command and log folder,
///  and production passes the defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BranchRunOptions = { root, environment, landingCommand, print, now, sleep, logDirectory };
/// ```
pub struct BranchRunOptions<'a> {
    /// The folder the repository's main checkout is found from.
    pub root: String,
    /// The environment commands run with.
    pub environment: BranchEnvironment,
    /// The landing command words before the settings path,
    /// when given.
    pub landing_command: Option<Vec<String>>,
    /// Where the check prints its lines.
    pub print: &'a dyn Fn(String),
    /// The clock the lines,
    /// waits and bounds read.
    pub now: &'a mut dyn FnMut() -> i64,
    /// How a wait sleeps.
    pub sleep: &'a mut dyn FnMut(u64),
    /// The folder the step logs go in,
    /// when caller names one.
    pub log_directory: Option<String>,
}

/// The current wall clock in epoch milliseconds.
pub fn system_now_milliseconds() -> i64 {
    // What: `SystemTime::now().duration_since(UNIX_EPOCH)` reads the wall clock.
    // Why:  printed line times and deadlines follow Date.now in TypeScript.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Date.now()
    // ```
    return match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => i64::try_from(duration.as_millis()).unwrap_or(i64::MAX),
        Err(_error) => 0,
    };
}

/// Sleep one wait interval on the current thread.
pub fn sleep_milliseconds(milliseconds: u64) {
    // What: `thread::sleep` blocks for one duration.
    // Why:  the account-full wait and publication wait sleep between tries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await wait(milliseconds);
    // ```
    std::thread::sleep(Duration::from_millis(milliseconds));
}

/// The default repository root above this package.
pub fn default_repository_root() -> String {
    // What: `join` walks three parents from the crate folder to the repo root.
    // Why:  TypeScript found the root from its own script folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resolve(import.meta.dirname, '..', '..', '..', '..');
    // ```
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    return path.to_string_lossy().into_owned();
}
