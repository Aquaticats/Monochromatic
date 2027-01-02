//! What:
//!  The open-file and thread limits the check sets on the running server process.
//! Why:
//!  A server can raise a pre-start limit again,
//!  so the check sets the limit with `prlimit` on the process id after a first client got a word.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // prlimit(server.pid, 'nofile', { soft: now + aFew });
//! ```

/// What:
///  Input and output failures.
///  Its sibling is `fmt::Error`,
///  which is only for formatting.
/// Why:
///  Reading `/proc` and calling `prlimit` answer an `io::Result`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;

/// What:
///  A set of numbers kept in order.
/// Why:
///  The free descriptor numbers are the gaps between the open ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Set`.
/// ```
use std::collections::BTreeSet;

/// What:
///  How many free descriptor numbers the server gets below its limit.
///  Its siblings are the server's own file count and the system hard limit.
/// Why:
///  A few spare descriptors leave room for the server to accept the probe or answer that it is full.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FREE_OPEN_FILE_PLACES = 4;
/// ```
const FREE_OPEN_FILE_PLACES: usize = 4;
/// What:
///  The kernel capability that exempts a process from the thread limit.
///  Its sibling is `CAPABILITY_SYS_RESOURCE` below.
/// Why:
///  A process holding it can start threads past the limit the check sets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CAPABILITY_SYS_ADMIN = 21;
/// ```
const CAPABILITY_SYS_ADMIN: u32 = 21;
/// What:
///  The kernel capability that exempts a process from the thread limit.
///  Its sibling is `CAPABILITY_SYS_ADMIN` above.
/// Why:
///  A process holding it can start threads past the limit the check sets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CAPABILITY_SYS_RESOURCE = 24;
/// ```
const CAPABILITY_SYS_RESOURCE: u32 = 24;

/// What:
///  The soft open-file limit the running server has right now.
///  Its sibling is `forbid_further_threads` below,
///  which sets the sibling thread limit.
/// Why:
///  The check must read the limit back and prove it stayed what the check set before it judges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openFileLimit(pid: number): bigint { return prlimit(pid, 'nofile').soft; }
/// ```
pub(crate) fn open_file_limit(pid: u32) -> io::Result<libc::rlim_t> {
    let target: libc::pid_t = process_id_to_limit_target(pid)?;
    let mut current = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `prlimit` reads the limit into the local `current` and changes nothing in the server.
    if unsafe {
        libc::prlimit(
            target,
            libc::RLIMIT_NOFILE,
            std::ptr::null(),
            &raw mut current,
        )
    } != 0
    {
        return Err(io::Error::last_os_error());
    }
    return Ok(current.rlim_cur);
}

/// What:
///  How many of the server's descriptors have a number below its soft open-file limit,
///  and what that limit is.
///  Its sibling is `open_file_limit` above,
///  which reads the limit without counting descriptors.
/// Why:
///  The state with no open file left is reached only when every descriptor number below the limit is held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openFilesBelowTheLimit(pid: number): [number, bigint] {
///   const limit = openFileLimit(pid);
///   const below = readdirSync(`/proc/${pid}/fd`).filter((name) => BigInt(name) < limit).length;
///   return [below, limit];
/// }
/// ```
pub(crate) fn open_files_below_the_limit(pid: u32) -> io::Result<(usize, libc::rlim_t)> {
    let limit: libc::rlim_t = open_file_limit(pid)?;
    let path = format!("/proc/{pid}/fd");
    let mut below: usize = 0;
    for entry in std::fs::read_dir(path)? {
        let _entry = entry?;
        let name = _entry.file_name();
        let Some(text) = name.to_str() else {
            continue;
        };
        let Ok(number) = text.parse::<libc::rlim_t>() else {
            continue;
        };
        if number < limit {
            below += 1;
        }
    }
    return Ok((below, limit));
}

/// What:
///  Lowers the running server's soft open-file limit so that exactly a few free descriptor numbers lie below it,
///  and answers the limit it set.
/// Why:
///  The limit bounds descriptor numbers rather than the count,
///  and the kernel gives a new descriptor the lowest free
///  number.
///  A server can inherit one descriptor with a high number:
///  a limit above that one would leave every number
///  below it free,
///  far more than the check can fill within its bound.
///  An open descriptor above the limit stays open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function limitOpenFilesToAFewFreePlaces(pid: number): bigint {
///   return setSoftLimit(pid, 'nofile', limitLeavingFreePlaces(openDescriptors(pid), FREE_OPEN_FILE_PLACES));
/// }
/// ```
pub(crate) fn limit_open_files_to_a_few_free_places(pid: u32) -> io::Result<libc::rlim_t> {
    let open: BTreeSet<u64> = open_descriptors(pid)?;
    return set_soft_limit(
        pid,
        libc::RLIMIT_NOFILE,
        limit_leaving_free_places(&open, FREE_OPEN_FILE_PLACES),
    );
}

/// What:
///  The open-file limit below which exactly `places` descriptor numbers are free.
/// Why:
///  Kept apart from the running server,
///  so a table with a gap can be judged without one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function limitLeavingFreePlaces(open: Set<bigint>, places: number): bigint
/// ```
pub(crate) fn limit_leaving_free_places(
    open: &BTreeSet<u64>,
    places: usize,
) -> u64 {
    let mut free: usize = 0;
    let mut limit: u64 = 0;
    while free < places {
        if !open.contains(&limit) {
            free += 1;
        }
        limit += 1;
    }
    return limit;
}

/// What:
///  The descriptor numbers the server holds open right now.
/// Why:
///  The open-file limit is set by the numbers that are free between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openDescriptors(pid: number): Set<number> {
///   return new Set(readdirSync(`/proc/${pid}/fd`).map(Number));
/// }
/// ```
fn open_descriptors(pid: u32) -> io::Result<BTreeSet<u64>> {
    let path = format!("/proc/{pid}/fd");
    let mut open: BTreeSet<u64> = BTreeSet::new();
    for entry in std::fs::read_dir(path)? {
        let name = entry?.file_name();
        if let Some(number) = name
            .to_str()
            .and_then(|text| return text.parse::<u64>().ok())
        {
            open.insert(number);
        }
    }
    return Ok(open);
}

/// What:
///  Lowers the running server's soft thread limit so it can start no further thread.
///  Its sibling is `limit_open_files_to_a_few_free_places` above.
/// Why:
///  A server run by an administrator is not bound by this limit,
///  so the check fails saying it cannot bring that server into this state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forbidFurtherThreads(pid: number): void {
///   if (processBypassesThreadLimit(pid)) throw new Error('cannot bring the server into this state');
///   setSoftLimit(pid, 'nproc', threadCount(pid));
/// }
/// ```
pub(crate) fn forbid_further_threads(pid: u32) -> io::Result<()> {
    if process_bypasses_the_thread_limit(pid)? {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "the server process is run by an administrator and is not bound by the thread limit",
        ));
    }
    let held: usize = thread_count(pid)?;
    set_soft_limit(pid, libc::RLIMIT_NPROC, held as u64)?;
    return Ok(());
}

/// What:
///  How many threads the process has right now.
///  Its sibling is `open_files_below_the_limit` above,
///  which counts descriptor numbers below the open-file limit.
/// Why:
///  Setting the thread limit to this count leaves no room for one more thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function threadCount(pid: number): number { return readdirSync(`/proc/${pid}/task`).length; }
/// ```
fn thread_count(pid: u32) -> io::Result<usize> {
    let path = format!("/proc/{pid}/task");
    let mut count: usize = 0;
    for entry in std::fs::read_dir(path)? {
        let _entry = entry?;
        count += 1;
    }
    return Ok(count);
}

/// What:
///  Sets one soft limit on the running process while keeping its hard limit,
///  and answers the soft limit it set.
///  Its siblings are the two limit functions above.
/// Why:
///  `prlimit` both reads the current hard limit and writes the new soft limit for another process id,
///  and the caller proves the server kept the limit this call set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setSoftLimit(pid: number, resource: string, limit: number): bigint { return prlimit(pid, resource, limit); }
/// ```
fn set_soft_limit(
    pid: u32,
    resource: libc::__rlimit_resource_t,
    limit: u64,
) -> io::Result<libc::rlim_t> {
    let target: libc::pid_t = process_id_to_limit_target(pid)?;
    let mut current = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `prlimit` reads the limit into the local `current` and changes nothing in the server.
    if unsafe { libc::prlimit(target, resource, std::ptr::null(), &raw mut current) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let wanted_cur: libc::rlim_t = match libc::rlim_t::try_from(limit) {
        Ok(value) => value,
        Err(_) => libc::rlim_t::MAX,
    };
    let wanted = libc::rlimit {
        rlim_cur: wanted_cur.min(current.rlim_max),
        rlim_max: current.rlim_max,
    };
    // SAFETY: `prlimit` reads the local `wanted` and writes only this process's soft limit.
    if unsafe { libc::prlimit(target, resource, &raw const wanted, std::ptr::null_mut()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    return Ok(wanted.rlim_cur);
}

/// What:
///  The running server's process id in the type `prlimit` names a process with.
///  Its siblings are `u32` and `usize`,
///  which the process id already has.
/// Why:
///  Both reading and setting a limit name the server the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processIdToLimitTarget(pid: number): number { return pid; }
/// ```
fn process_id_to_limit_target(pid: u32) -> io::Result<libc::pid_t> {
    let target: libc::pid_t = match libc::pid_t::try_from(pid) {
        Ok(value) => value,
        Err(_) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the server process id does not fit in a process id",
            ));
        }
    };
    return Ok(target);
}

/// What:
///  Says whether the running server's status leaves the thread limit unbound.
///  Its sibling is `status_shows_privileges_that_bypass_the_thread_limit` below.
/// Why:
///  Only the running server's own status tells whether it is an administrator's process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processBypassesThreadLimit(pid: number): boolean {
///   return statusShowsPrivileges(readFileSync(`/proc/${pid}/status`, 'utf8'));
/// }
/// ```
fn process_bypasses_the_thread_limit(pid: u32) -> io::Result<bool> {
    let status: String = std::fs::read_to_string(format!("/proc/{pid}/status"))?;
    return Ok(status_shows_privileges_that_bypass_the_thread_limit(
        status.as_str(),
    ));
}

/// What:
///  Reads a `/proc` status text for root's effective user or either bypassing capability.
///  Its sibling is `process_bypasses_the_thread_limit` above.
/// Why:
///  A root or capable process ignores the thread limit and would pass without being in the state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function statusShowsPrivilegesThatBypassTheThreadLimit(status: string): boolean { ... }
/// ```
pub(crate) fn status_shows_privileges_that_bypass_the_thread_limit(status: &str) -> bool {
    let mut effective_uid_is_root: bool = false;
    let mut effective_capabilities: u64 = 0;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("Uid:") {
            let mut fields = rest.split_whitespace();
            let _real_uid = fields.next();
            if let Some(effective_uid) = fields.next() {
                effective_uid_is_root = effective_uid == "0";
            }
        }
        if let Some(rest) = line.strip_prefix("CapEff:") {
            effective_capabilities = u64::from_str_radix(rest.trim(), 16).unwrap_or(0);
        }
    }
    let bypassing: u64 = (1u64 << CAPABILITY_SYS_ADMIN) | (1u64 << CAPABILITY_SYS_RESOURCE);
    return effective_uid_is_root || (effective_capabilities & bypassing) != 0;
}

/// What:
///  Tests for reading a process status to see whether the thread limit is bound.
/// Why:
///  The status parser is private,
///  and its tests show root and capabilities are unbound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // mod tests;
/// ```
#[cfg(test)]
#[path = "limits_of_the_running_server_tests.rs"]
mod tests;
