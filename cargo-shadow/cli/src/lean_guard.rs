//! What:
//! The proof that a Cargo profile directory is not in use,
//! made of the build locks taken without waiting and a scan of every process.
//! Why:
//! Nothing a running build,
//! a checkout's lock or a running container uses may be removed.
//! The proof is taken under the locks and kept as text so each removal's log line carries it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function guardProfile(profile: string, env: GuardEnvironment): { ready: Guarded } | { skip: string }
//! ```

/// Paths.
use std::path::{
    Path,
    PathBuf,
};

/// The run's deadline.
use crate::lean_identity::Deadline;
/// The locks of the profile directory.
use crate::lean_lock_probe::{
    HeldLocks,
    LockOutcome,
    describe_held,
    lock_profile_directory,
};
/// The scan of the processes and the answer a scan the deadline stopped gives.
use crate::lean_proc_scan::{
    ScanReport,
    UnreadTable,
    identities_of_existing,
    scan_processes,
};

/// The tests of the proof a profile directory yields,
/// declared here so this module answers for its own controls.
/// `#[path]` keeps its file beside this one and named for what it holds.
#[cfg(test)]
#[path = "lean_guard_tests.rs"]
mod lean_guard_tests;

/// What:
/// `pub const NO_LOCK_FILE: &str` is the reason a directory with no Cargo lock file cannot be shown quiescent.
/// Why:
/// A dry run says the same sentence as a real pass about the same directory,
/// and one copy of it is what keeps the two runs from disagreeing
/// (Low 1 of the alpha.22 read).
pub const NO_LOCK_FILE: &str = "no Cargo lock file, so nothing shows the directory quiescent";

/// Where the guard reads the machine's lock table and process table,
/// replaceable so tests read fixtures.
#[derive(Clone, Debug)]
pub struct GuardEnvironment {
    /// The kernel lock table (`/proc/locks`).
    pub lock_table: PathBuf,
    /// The procfs root (`/proc`).
    pub proc_root: PathBuf,
    /// The process that must not count against the directory:
    /// this one.
    pub own_pid: i32,
}

/// The environment of the real machine.
impl GuardEnvironment {
    /// The real machine.
    pub fn real() -> GuardEnvironment {
        return GuardEnvironment {
            lock_table: PathBuf::from(crate::lean_lock_probe::KERNEL_LOCK_TABLE),
            proc_root: PathBuf::from("/proc"),
            own_pid: i32::try_from(std::process::id()).unwrap_or(-1),
        };
    }
}

/// A profile directory that is locked and scanned.
#[derive(Debug)]
pub struct Guarded {
    /// The locks,
    /// held until this value drops.
    pub locks: HeldLocks,
    /// The processes using something under the profile directory.
    pub scan: ScanReport,
    /// The proof as text for a log line.
    pub proof: String,
}

/// The result of asking for the proof.
#[derive(Debug)]
pub enum Guard {
    /// The directory is quiescent;
    /// the locks are held.
    Ready(
        /// The profile directory with its locks held.
        Guarded,
    ),
    /// The process table was not read whole,
    /// so nothing shows the directory unused and it is skipped.
    /// It is a case of its own because the step says it once and not for each directory.
    TableUnread(
        /// What could not be read.
        UnreadTable,
    ),
    /// The directory is skipped for this reason.
    Skip(
        /// Why the directory is skipped.
        String,
    ),
}

/// What:
/// `pub fn profile_busy_reason(profile: &Path, environment: &GuardEnvironment) -> Option<String>` answers why a build holds or queues on the profile's build locks without reading it.
/// Why:
/// A folder a build is writing cannot lose a unit in this pass,
/// and reading its whole tree to learn that repeats every pass.
pub fn profile_busy_reason(
    profile: &Path,
    environment: &GuardEnvironment,
) -> Option<String> {
    return match lock_profile_directory(profile, &environment.lock_table) {
        LockOutcome::Held(held) => {
            drop(held);
            None
        }
        LockOutcome::Busy(file) => Some(format!("busy: a build holds {}", file.display())),
        LockOutcome::Waiting(file) => Some(format!("a build is queued behind {}", file.display())),
        LockOutcome::Unlockable {
            ..
        }
        | LockOutcome::NoLockFile => None,
    };
}

/// What:
/// `pub fn guard_profile(profile: &Path, environment: &GuardEnvironment, deadline: &Deadline) -> Guard` takes the build locks of the
/// directory without waiting and scans every process for uses under it.
/// Why:
/// A busy lock,
/// a queued waiter,
/// a file system that cannot lock,
/// and a directory with no lock file all skip the directory;
/// a process whose working directory,
/// program,
/// open file or mapped file lies under it blocks only the entries it touches (`ScanReport::blocks`).
/// A scan the deadline stopped skips the directory too:
/// the processes it never reached are the uncertain part of the proof,
/// and no removal may rest on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function guardProfile(profile: string, env: GuardEnvironment, deadline: Deadline): Guard
/// ```
pub fn guard_profile(
    profile: &Path,
    environment: &GuardEnvironment,
    deadline: &Deadline,
) -> Guard {
    let locks: HeldLocks = match lock_profile_directory(profile, &environment.lock_table) {
        LockOutcome::Held(held) => held,
        LockOutcome::Busy(file) => {
            return Guard::Skip(format!("busy: a build holds {}", file.display()));
        }
        LockOutcome::Waiting(file) => {
            return Guard::Skip(format!("a build is queued behind {}", file.display()));
        }
        LockOutcome::Unlockable {
            file,
            reason,
        } => {
            return Guard::Skip(format!(
                "{} cannot be locked here: {reason}",
                file.display()
            ));
        }
        LockOutcome::NoLockFile => {
            return Guard::Skip(String::from(NO_LOCK_FILE));
        }
    };
    let identities = identities_of_existing(locks.names());
    // What: a scan the deadline stopped skips the profile directory, and the reason says so.
    // Why: a report of the processes the scan reached would read as "no process uses this" about a path whose holders it never looked
    // for, and this guard is what stands between a removal and a running build.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scan = scanProcesses(env.procRoot, [profile], identities, env.ownPid, deadline); if (scan === undefined) return { skip: 'the deadline passed while scanning the processes, so nothing was removed' };
    // ```
    let Some(answer): Option<Result<ScanReport, UnreadTable>> = scan_processes(
        &environment.proc_root,
        &[profile],
        &identities,
        environment.own_pid,
        deadline,
    ) else {
        return Guard::Skip(String::from(
            "the deadline passed while scanning the processes, so nothing was removed",
        ));
    };
    // What: `match` opens the scan's `Result`: the report, or the reason there is none.
    // Why: without a report there is no proof.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (answer instanceof UnreadTable) return { tableUnread: answer }
    // ```
    let scan: ScanReport = match answer {
        Ok(found) => found,
        Err(unread) => return Guard::TableUnread(unread),
    };
    let proof: String = format!("{}; {}", describe_held(&locks), scan.describe());
    return Guard::Ready(Guarded {
        locks,
        scan,
        proof,
    });
}
