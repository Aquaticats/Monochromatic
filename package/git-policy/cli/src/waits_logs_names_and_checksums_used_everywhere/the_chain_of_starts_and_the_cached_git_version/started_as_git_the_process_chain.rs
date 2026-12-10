//! What:
//!  The chain of process starts a wrapper walks to find the marker another start wrote:
//!  the process records of this machine,
//!  the environments of the first few processes above this one,
//!  the record a launcher cannot clear,
//!  and the number of processes above this one a record is looked for in.
//! Why:
//!  A launcher can put any number of relays between the marker and the arriving wrapper,
//!  and `env --ignore-environment` clears only the environment it passes on,
//!  so the check beside this file reads what the processes above hold
//!  instead of trusting this process's own environment alone.
//!  Every read here is made only when this process's own environment carries no marker,
//!  so a start that is already marked costs nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const marker = ownMarker() ?? nearestAncestorMarker(); // or the record a launcher cannot erase
//! ```

/// What:
///  The birth identity of a process,
/// which changes when its number is reused.
/// Why:
///   A process number alone could name a later process after the first one ended;
/// the identity cannot.
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity;
/// The marker whose chain this walk follows.
use crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::start_marker::StartMarker;
/// The parse of a marker's value,
/// and the lookup of one in an environment.
use crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::start_marker::marker_of;
/// What:
///  `OsStr`/`OsString` are borrowed/owned operating-system text of raw bytes (siblings `&str`/`String` must be UTF-8).
/// Why:
///   Environment values and paths need not be UTF-8.
use std::ffi::{
    OsStr,
    OsString,
};

/// What:
///  How many processes above this one the chain marker is looked for in,
/// when this process's own environment has
///  none.
/// Why:
///   A launcher that clears the environment of the program it starts removes the marker from that
/// program's
///  environment only;
/// the environment the launcher itself was started with still holds it,
/// and neither
///  `env --ignore-environment` nor a shell between the two changes the launcher's own environment.
/// `env` replaces itself with
///  the program it runs,
/// so a launcher that runs `env --ignore-environment` and one that runs
/// `env --ignore-environment sh -c 'exec ...'` put one and two processes between the marker and the arriving
///  wrapper;
/// two levels cover both,
/// and they cost 0.18 ms of a forwarded command measured by alternating two builds that differ only in this walk
///  (`native:build`,
/// 300 pairs,
/// median 4.76 ms without the walk;
/// `doc/planning/cli-git-entry-and-service-lifecycle-route-findings-on-main.md`,
///  finding 2 of the round-1 review).
/// The reads are made only when this process's own environment carries no marker,
/// so a
///  start that is already marked costs nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANCESTORS_ASKED_FOR_THE_CHAIN = 2;
/// ```
pub const ANCESTORS_ASKED_FOR_THE_CHAIN: usize = 2;

/// What:
///  The most processes above this one the chain record's start is looked for in:
/// every one up to the first
///  process of the host.
/// Why:
///   A record names the start above this one,
/// and a launcher can put any number of relays between the two;
/// a
///  record whose start is not found starts the count again,
/// so a chain of five relays had no end
///  (`doc/planning/cli-git-entry-and-service-lifecycle-route-findings-on-main.md`,
/// finding 1 of the round-4
///  review).
/// The walk costs one read of the kernel's process record per level and is made only when a record
/// exists,
/// so a first command pays nothing and a start that follows one pays 1.05 ms on this host
///  (measured against the same start without the walk:
/// paired median +33.7 ms over the 32 starts of one
/// chain,
///  inside the 126 to 143 ms run-to-run spread of either arm).
/// The number is a guard against a tree that cannot be walked,
/// not a
///  limit any chain of finishable depth reaches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_ANCESTORS_ASKED_FOR_THE_RECORD = 4096;
/// ```
const MOST_ANCESTORS_ASKED_FOR_THE_RECORD: usize = 4096;

/// What:
///  The processes a record may name:
/// this one and the first few above it,
/// nearest first.
/// Why:
///   A record of this process is the launcher that replaced itself with the wrapper;
/// a record of a process above
///  is the launcher that started this one and waits,
/// however many relays it started between the two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chainAncestors() { const found = [process.pid]; let pid = process.ppid; for (let level = 0; level < N; level++) { found.push(pid); pid = parentOf(pid); } return found; }
/// ```
pub(super) fn chain_ancestors() -> Vec<u32> {
    // `mut` allows this process and its ancestors to be collected in order.
    let mut found: Vec<u32> = vec![std::process::id()];
    let mut pid: u32 = parent_pid();
    for _level in 0..MOST_ANCESTORS_ASKED_FOR_THE_RECORD {
        // The first process of the host is where every chain ends, and it is never one of these starts.
        if pid <= 1 {
            break;
        }
        found.push(pid);
        let Some(parent) = parent_of(pid) else { break };
        pid = parent;
    }
    return found;
}

/// What:
///  Whether the record's start is this process,
/// or one of the live processes named here above it.
/// Why:
///   The rule is the seam its controls need:
/// a descriptor record names the start that wrote it,
/// and only a
///  process of this chain continues it,
/// so a record of a command that has ended starts the count again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordContinues(marker, processes) { return processes.includes(marker.starterPid) && identityAgrees(marker.starterPid, marker); }
/// ```
pub(super) fn record_continues(
    marker: &StartMarker,
    processes: &[u32],
) -> bool {
    if !processes.contains(&marker.starter_pid) {
        return false;
    }
    // What: A read of the wrapper's own continues the chain from any process of it.
    // Why:  A record of a query start says the start above began its Git to read the repository, with the output captured
    //       and the input closed; a wrapper arriving anywhere under that start came from the file that Git is, which is
    //       the wrapper leading back to itself, exactly as the marker path refuses it. Only accepting the reading process
    //       left the branch a relay starts uncounted (`doc/planning/cli-git-entry-and-service-lifecycle-route-findings-on-main.md`,
    //       finding 2 of the round-3 review).
    if marker.starter_identity.is_empty() {
        return true;
    }
    return match live_identity_of(marker.starter_pid) {
        Some(found) => found == marker.starter_identity,
        None => true,
    };
}

/// What:
///  The birth identity of the process with a number,
/// read from the operating system now.
///       `.ok().flatten()` turns a read failure and an absent process into the same `None`.
/// Why:
///   The check treats an identity it cannot read as no contradiction,
/// so both cases need no distinction here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function liveIdentityOf(pid: number): string | undefined { try { return readBirth(pid); } catch { return undefined; } }
/// ```
pub(super) fn live_identity_of(pid: u32) -> Option<String> {
    return process_birth_identity(i64::from(pid)).ok().flatten();
}

/// The marker of a chain,
/// where the caller has no use for the environment it was read from.
fn marker_of_pair(found: (StartMarker, Vec<(OsString, OsString)>)) -> StartMarker {
    let (marker, environment) = found;
    drop(environment);
    return marker;
}

/// What:
///  The marker held by the nearest process above this one,
/// or nothing when none of them holds one.
/// Why:
///   This is the record a launcher that clears the environment cannot reach:
/// it is the launcher's own environment,
///  written by the wrapper that started the launcher as its Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const environment of ancestorEnvironments()) { const marker = parseMarker(environment.CLI_GIT_STARTED_AS_GIT); if (marker) return marker; }
/// ```
pub(super) fn ancestor_marker() -> Option<StartMarker> {
    return first_marker_above(environment_of).map(marker_of_pair);
}

/// What:
///  The nearest process above this one that holds a chain marker,
/// and the environment it holds it in.
/// Why:
///   The walk stops at the first marker,
/// so a chain that is in progress costs its levels one read each and not
///  the whole bound;
/// the reader is a parameter so a control can name the processes the walk sees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstMarkerAbove(environmentOf): [StartMarker, [string, string][]] | undefined;
/// ```
fn first_marker_above(
    environment_of: impl Fn(u32) -> Option<Vec<(OsString, OsString)>>
) -> Option<(StartMarker, Vec<(OsString, OsString)>)> {
    let mut pid: u32 = parent_pid();
    for _level in 0..ANCESTORS_ASKED_FOR_THE_CHAIN {
        if pid == 0 {
            return None;
        }
        let environment: Vec<(OsString, OsString)> = environment_of(pid)?;
        if let Some(marker) = marker_of(environment.as_slice()) {
            return Some((marker, environment));
        }
        let parent: u32 = parent_of(pid)?;
        pid = parent;
    }
    return None;
}

/// What:
///  The environments of the first `ANCESTORS_ASKED_FOR_THE_CHAIN` processes above this one,
/// nearest first,
///  each as name/value pairs.
/// Why:
///   `env --ignore-environment` clears the environment it passes on and nothing else,
/// so the environment of the
///  process that ran it is still there to read,
/// and so is the one of a shell above that.
/// A process whose
///  environment or parent cannot be read ends the walk:
/// nothing further up can belong to a chain this process is in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ancestorEnvironments(): [string, string][][] { const found = []; let pid = ppid; for (let level = 0; level < ANCESTORS; level++) { const env = environmentOf(pid); if (!env) break; found.push(env); pid = parentOf(pid); } return found; }
/// ```
#[cfg(unix)]
pub(super) fn ancestor_environments() -> Vec<Vec<(OsString, OsString)>> {
    let mut found: Vec<Vec<(OsString, OsString)>> = Vec::new();
    let mut pid: u32 = parent_pid();
    for _level in 0..ANCESTORS_ASKED_FOR_THE_CHAIN {
        if pid == 0 {
            break;
        }
        let Some(environment) = environment_of(pid) else {
            break;
        };
        found.push(environment);
        let Some(parent) = parent_of(pid) else { break };
        pid = parent;
    }
    return found;
}

/// Without a process table there is no ancestor to read (this crate runs on Linux only).
#[cfg(not(unix))]
pub(super) fn ancestor_environments() -> Vec<Vec<(OsString, OsString)>> {
    return Vec::new();
}

/// Whether this byte separates the entries of a process environment.
fn is_separator(byte: &u8) -> bool {
    return *byte == 0;
}

/// Whether this byte separates a name from its value in a process environment.
fn is_equals_sign(byte: &u8) -> bool {
    return *byte == b'=';
}

/// What:
///  The environment of the process with this number,
/// as name/value pairs,
/// or nothing when it cannot be read.
/// Why:
///   `/proc/<pid>/environ` holds the bytes the program was started with,
/// separated by NUL bytes,
/// and a
///  name may be separated from its value by the first `=` only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync(`/proc/${pid}/environ`, 'binary').split('\0').filter(Boolean).map((entry) => [entry.slice(0, entry.indexOf('=')), entry.slice(entry.indexOf('=') + 1)])
/// ```
#[cfg(unix)]
pub(super) fn environment_of(pid: u32) -> Option<Vec<(OsString, OsString)>> {
    use std::os::unix::ffi::OsStrExt;
    let bytes: Vec<u8> = std::fs::read(format!("/proc/{pid}/environ")).ok()?;
    let mut environment: Vec<(OsString, OsString)> = Vec::new();
    for entry in bytes.split(is_separator) {
        if entry.is_empty() {
            continue;
        }
        let Some(equals) = entry.iter().position(is_equals_sign) else {
            continue;
        };
        let name: OsString = OsString::from(OsStr::from_bytes(&entry[..equals]));
        let value: OsString = OsString::from(OsStr::from_bytes(&entry[equals + 1..]));
        environment.push((name, value));
    }
    return Some(environment);
}

/// What:
///  The number of the parent of the process with this number,
/// or nothing when it cannot be read.
/// Why:
///   `/proc/<pid>/stat` holds the command name in parentheses,
/// which may contain spaces and parentheses of its own,
/// so
///  the fields after it are read from after its last `)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(readFileSync(`/proc/${pid}/stat`, 'utf8').slice(readFileSync(...).lastIndexOf(')') + 2).split(' ')[1])
/// ```
#[cfg(unix)]
pub(super) fn parent_of(pid: u32) -> Option<u32> {
    let text: String = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let after_name: &str = &text[text.rfind(')')? + 1..];
    let mut fields = after_name.split_whitespace();
    // The first field after the name is the process's state; its parent's number is the second.
    let _state = fields.next()?;
    return fields.next()?.parse::<u32>().ok();
}

/// What:
///  The process number of this process's parent.
/// Why:
///   A child start leaves the starter as the parent;
/// the standard library does not expose it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parentPid = process.ppid;
/// ```
#[cfg(unix)]
pub(super) fn parent_pid() -> u32 {
    // SAFETY: `getppid` takes no argument, reads no memory of this process and cannot fail.
    let parent: libc::pid_t = unsafe { libc::getppid() };
    // `u32::try_from(..)` refuses a negative number, which `getppid` never returns; `.unwrap_or(0)` then means no parent.
    return u32::try_from(parent).unwrap_or(0);
}

/// Without a parent number the child check matches nothing (this crate runs on Linux only).
#[cfg(not(unix))]
pub(super) fn parent_pid() -> u32 {
    return 0;
}
