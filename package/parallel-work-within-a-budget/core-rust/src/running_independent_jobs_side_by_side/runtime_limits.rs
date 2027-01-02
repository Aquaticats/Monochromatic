//! What:
//!  The limits the system puts on a process that starts threads:
//! how much address space is left under `RLIMIT_AS`,
//! and how
//!  many more threads fit under `RLIMIT_NPROC` and under the `pids.max` of its control group and every group above it.
//! Why:
//!  A multi-thread runtime panics,
//! and can then hang,
//! when the system refuses it a thread or address space
//!  (`doc/planning/git-policy-cli-full-tokio.md`,
//! "A multi-thread runtime panics,
//! then hangs").
//! Reading these limits before the build lowers the chance of that failure;
//! the deadline-bounded build in `lazy_runtime.rs` is what bounds the wait.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const limits = RuntimeLimits.read(); // { addressSpaceLeft?: number; threadsLeft?: number }
//! ```

use std::path::{
    Path,
    PathBuf,
};

/// Where the kernel lists the size of this process's mappings and its thread count.
#[cfg(unix)]
const SELF_STATUS: &str = "/proc/self/status";

/// Where the kernel lists,
/// as the fourth field,
/// how many threads and processes exist on the whole system.
#[cfg(unix)]
const SYSTEM_LOAD: &str = "/proc/loadavg";

/// What:
///  What is left of each limit,
/// nothing for a limit that is not set.
/// Why:
///  The runtime plan takes the least of what the budget allows and what these allow,
/// so an unlimited resource must not bound it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RuntimeLimits = { addressSpaceLeft?: number; threadsLeft?: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RuntimeLimits {
    /// Bytes of address space the process may still map,
    /// or nothing when `RLIMIT_AS` is unlimited.
    pub address_space_left: Option<u64>,
    /// Threads the process may still start,
    /// or nothing when neither `RLIMIT_NPROC` nor a `pids.max` is set.
    pub threads_left: Option<u64>,
}

/// The size of the mappings,
/// in bytes,
/// from the `VmSize` line of `/proc/<pid>/status` text.
pub fn mapped_bytes_from(status: &str) -> Option<u64> {
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmSize:") {
            let kibibytes: u64 = rest.split_whitespace().next()?.parse().ok()?;
            return kibibytes.checked_mul(1024);
        }
    }
    return None;
}

/// The threads and processes that exist on the system,
/// from the fourth field of `/proc/loadavg` text (`running/total`).
///  It counts every user's threads,
/// so it over-counts this user's;
/// an over-count only lowers the number of workers.
pub fn system_threads_from(load: &str) -> Option<u64> {
    let field: &str = load.split_whitespace().nth(3)?;
    let (_running, total) = field.split_once('/')?;
    return total.parse().ok();
}

/// The path of the unified (version 2) control group in `/proc/self/cgroup` text:
/// the line that starts with `0::`.
pub fn control_group_path(text: &str) -> Option<String> {
    for line in text.lines() {
        if let Some(path) = line.strip_prefix("0::") {
            return Some(String::from(path));
        }
    }
    return None;
}

/// What is left of a limit that is `limit` (nothing when unlimited) with `used` already taken.
pub fn left_under(
    limit: Option<u64>,
    used: u64,
) -> Option<u64> {
    let bound: u64 = limit?;
    return Some(bound.saturating_sub(used));
}

/// The threads a control group can still hold:
/// its `pids.max` minus its `pids.current`,
/// nothing when `pids.max` is `max`.
pub fn group_threads_left_from(
    max: &str,
    current: &str,
) -> Option<u64> {
    let limit: u64 = max.trim().parse().ok()?;
    let used: u64 = current.trim().parse().ok()?;
    return Some(limit.saturating_sub(used));
}

/// The least of two optional figures where nothing means unlimited.
pub fn least_of(
    left: Option<u64>,
    right: Option<u64>,
) -> Option<u64> {
    return match (left, right) {
        (Some(first), Some(second)) => Some(first.min(second)),
        (first, second) => first.or(second),
    };
}

/// The threads left under the group at `path` below `root` and every group above it,
/// nothing when none has a limit.
pub fn group_threads_left(
    root: &Path,
    path: &str,
) -> Option<u64> {
    let mut least: Option<u64> = None;
    let mut directory: PathBuf = root.join(path.trim_start_matches('/'));
    loop {
        let limit: Option<String> = std::fs::read_to_string(directory.join("pids.max")).ok();
        let current: Option<String> = std::fs::read_to_string(directory.join("pids.current")).ok();
        if let (Some(max_text), Some(current_text)) = (limit, current) {
            least = least_of(
                least,
                group_threads_left_from(max_text.as_str(), current_text.as_str()),
            );
        }
        if directory == root || !directory.pop() || !directory.starts_with(root) {
            break;
        }
    }
    return least;
}

/// The root of the unified control-group hierarchy.
#[cfg(unix)]
const CONTROL_GROUP_ROOT: &str = "/sys/fs/cgroup";

/// The address space this process has mapped,
/// zero when its status cannot be read.
#[cfg(unix)]
fn mapped_bytes_of_this_process() -> u64 {
    let Ok(text) = std::fs::read_to_string(SELF_STATUS) else {
        return 0;
    };
    return mapped_bytes_from(text.as_str()).unwrap_or(0);
}

/// The threads the system counts as running,
/// zero when its load file cannot be read.
#[cfg(unix)]
fn system_threads_in_use() -> u64 {
    let Ok(text) = std::fs::read_to_string(SYSTEM_LOAD) else {
        return 0;
    };
    return system_threads_from(text.as_str()).unwrap_or(0);
}

/// The threads this process's control group can still hold,
/// nothing when no limit can be read.
#[cfg(unix)]
fn threads_left_in_this_control_group() -> Option<u64> {
    let text: String = std::fs::read_to_string("/proc/self/cgroup").ok()?;
    let path: String = control_group_path(text.as_str())?;
    return group_threads_left(Path::new(CONTROL_GROUP_ROOT), path.as_str());
}

impl RuntimeLimits {
    /// What:
    ///  The limits of this process now.
    /// Why:
    ///  The build of a runtime needs them as one value;
    /// each source that cannot be read gives no bound,
    /// as the budget's own reader does.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const limits = RuntimeLimits.read();
    /// ```
    pub fn read() -> RuntimeLimits {
        // What: `no_bound` is what a system answers when it gives no limit this process can read.
        // Why:  every source that cannot be read gives no bound, so a system without these reads gets no bound too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const noBound = { addressSpaceLeft: undefined, threadsLeft: undefined };
        // ```
        let no_bound: RuntimeLimits = RuntimeLimits {
            address_space_left: None,
            threads_left: None,
        };
        // What: `limits` starts with no bound and Unix replaces it with the limits it reads.
        // Why:  `take` below reads the answer out on every system.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let limits: RuntimeLimits | undefined = noBound;
        // ```
        let mut limits: Option<RuntimeLimits> = Some(no_bound);
        #[cfg(unix)]
        {
            let address_space: rustix::process::Rlimit =
                rustix::process::getrlimit(rustix::process::Resource::As);
            let mapped: u64 = mapped_bytes_of_this_process();
            let address_space_left: Option<u64> = left_under(address_space.current, mapped);
            // Counting the user's threads is a scan of every process, so one read of the system total stands in for it.
            let processes: rustix::process::Rlimit =
                rustix::process::getrlimit(rustix::process::Resource::Nproc);
            let system_threads: u64 = system_threads_in_use();
            let by_process_limit: Option<u64> = left_under(processes.current, system_threads);
            let by_group: Option<u64> = threads_left_in_this_control_group();
            limits = Some(RuntimeLimits {
                address_space_left,
                threads_left: least_of(by_process_limit, by_group),
            });
        }
        // What: `limits.take()` moves the answer out of the Option, and `unwrap_or(no_bound)` answers it.
        // Why:  every system has an answer and none has to name a `cfg` for the ones without these reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return limits ?? noBound;
        // ```
        return limits.take().unwrap_or(no_bound);
    }
}

/// Limit controls stay out of the release executable.
#[cfg(test)]
#[path = "runtime_limits_tests.rs"]
mod tests;
