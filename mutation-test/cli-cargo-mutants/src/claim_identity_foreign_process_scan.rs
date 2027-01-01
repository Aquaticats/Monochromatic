//! What:
//!  Search visible processes for a claim owner whose id may belong to another PID namespace.
//! Why:
//!  A nested process appears under its outer namespace id in `/proc`,
//!  while its `status` file lists every id and its last `NSpid` id is the owner's id.
//!  Only evidence ends a claim:
//!  a matching id and start time means alive,
//!  a readable namespace without the owner or a reused id means gone,
//!  and anything unreadable or unseen means unknown.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { innerPidFromStatus, scanForOwner } from './foreign-process-scan.ts';
//! ```

/// Import the shared failure type.
use crate::claim_identity_errors::ClaimIdentityError;
/// Import canonical digit and JavaScript number parsing.
use crate::claim_identity_number_text::{
    number_from_digits,
    positive_safe_integer_from_text,
};
/// Import the filesystem reader trait and production reader.
use crate::claim_identity_proc_files::{
    ProcFiles,
    SYSTEM_PROC_FILES,
};
/// Import the process identity helpers.
use crate::claim_identity_process_identity::{
    parse_birth,
    start_ticks_from_stat,
};
/// Import the claim record shape shared with liveness checks.
use crate::claim_identity_record::ClaimRecord;
/// Import borrowed paths.
use std::path::Path;

/// What:
///  What the foreign scan proved about one owner.
/// Why:
///  Callers only end a claim on `Gone`;
///  `Unknown` counts as alive and `Alive` was positively matched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ForeignStanding = 'alive' | 'gone' | 'unknown';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForeignStanding {
    /// A process with the owner's id and start time was found.
    Alive,
    /// Evidence proves the owner ended.
    Gone,
    /// Nothing visible can decide the owner's standing.
    Unknown,
}

/// What:
///  What observing one process directory entry showed.
/// Why:
///  Judge combines vanished,
///  unreadable and seen entries without flattening the distinction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Observation = VanishedEntry | UnreadableEntry | SeenEntry;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
enum Observation {
    /// The entry vanished while it was read.
    Vanished,
    /// Something of the entry could not be read.
    Unreadable,
    /// The entry was read.
    Seen {
        /// Namespace link text,
        /// absent when unreadable.
        namespace: Option<String>,
        /// Id inside the process's own namespace.
        inner_pid: u64,
        /// Start ticks for an owner-id process,
        /// absent for an exited one.
        start_ticks: Option<String>,
    },
}

/// What:
///  Reads the last id of the first `NSpid` line of a process status text.
/// Why:
///  The last id is the one the owner wrote into its claim.
///  A missing or malformed line yields none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function innerPidFromStatus(status: string): number | typeof noInnerPid;
/// ```
pub fn inner_pid_from_status(status: &str) -> Option<u64> {
    // What: `?` returns none when no status line names NSpid.
    // Why:  older kernels write no line and the claim cannot match the owner id.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // status.split('\n').find((candidate) => candidate.startsWith('NSpid:'));
    // ```
    let mut found_line: Option<&str> = None;
    for candidate in status.split('\n') {
        if candidate.starts_with("NSpid:") {
            found_line = Some(candidate);
            break;
        }
    }
    let line: &str = found_line?;
    let tail: &str = line.get("NSpid:".len()..)?.trim();
    let last: &str = tail.split('\t').next_back().unwrap_or("");
    return positive_safe_integer_from_text(last);
}

/// What:
///  Whether a directory entry name is the spelling of a positive process id.
/// Why:
///  `/proc` also holds names such as `self` and leading-zero names that are not process ids.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number.isSafeInteger(Number(name)) && Number(name) > 0 && String(Number(name)) === name;
/// ```
fn is_process_id(name: &str) -> bool {
    return match number_from_digits(name) {
        Some(value) => value > 0,
        None => false,
    };
}

/// What:
///  Reads one process entry and reports what it showed.
/// Why:
///  Only errors other than a missing path become unreadable entries;
///  a missing status,
///  namespace link or stat marks the entry vanished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function observe({ procRoot, entry, ownerPid }): Promise<Observation>;
/// ```
fn observe_result(
    files: &dyn ProcFiles,
    proc_root: &Path,
    entry: &str,
    owner_pid: u64,
) -> Result<Observation, ClaimIdentityError> {
    let status_path: std::path::PathBuf = proc_root.join(entry).join("status");
    let status: String = files.read_text(status_path.as_path())?;
    let inner_pid: u64 = match inner_pid_from_status(status.as_str()) {
        Some(value) => value,
        None => return Ok(Observation::Unreadable),
    };
    let link_path: std::path::PathBuf = proc_root.join(entry).join("ns").join("pid");
    let namespace: Option<String> = match files.read_link(link_path.as_path()) {
        Ok(target) => Some(target),
        Err(system) => {
            let error: ClaimIdentityError = ClaimIdentityError::system(system);
            if error.is_missing() {
                return Err(error);
            }
            None
        }
    };
    if inner_pid != owner_pid {
        return Ok(Observation::Seen {
            namespace,
            inner_pid,
            start_ticks: None,
        });
    }
    let stat_path: std::path::PathBuf = proc_root.join(entry).join("stat");
    let stat: String = files.read_text(stat_path.as_path())?;
    let start_ticks: Option<String> = match start_ticks_from_stat(stat.as_str()) {
        Ok(None) => None,
        Ok(Some(value)) => Some(value),
        Err(_) => return Ok(Observation::Unreadable),
    };
    return Ok(Observation::Seen {
        namespace,
        inner_pid,
        start_ticks,
    });
}

/// What:
///  Reads one entry and maps a missing path to vanished and any other failure to unreadable.
/// Why:
///  The scan continues past every entry failure and records only its category.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { ... } catch (error) { return isMissing(error) ? { kind: 'vanished' } : { kind: 'unreadable' }; }
/// ```
fn observe(
    files: &dyn ProcFiles,
    proc_root: &Path,
    entry: &str,
    owner_pid: u64,
) -> Observation {
    return match observe_result(files, proc_root, entry, owner_pid) {
        Ok(found) => found,
        Err(error) => {
            if error.is_missing() {
                Observation::Vanished
            } else {
                Observation::Unreadable
            }
        }
    };
}

/// What:
///  Judges one owner from the record,
///  its start ticks and every entry observation.
/// Why:
///  Matching id and start ticks prove life;
///  a different start in the owner's namespace,
///  or a complete view of that namespace without the owner,
///  proves death;
///  uncertainty stays unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function judge({ record, startTicks, observations }): ForeignStanding;
/// ```
fn judge(
    record: &ClaimRecord,
    start_ticks: &str,
    observations: &[Observation],
) -> ForeignStanding {
    let ClaimRecord::Owned {
        pid,
        namespace: record_namespace,
        ..
    } = record
    else {
        return ForeignStanding::Unknown;
    };
    let mut seen: Vec<&Observation> = Vec::<&Observation>::new();
    for observation in observations {
        if matches!(observation, Observation::Seen { .. }) {
            seen.push(observation);
        }
    }
    let mut candidates: Vec<&Observation> = Vec::<&Observation>::new();
    for observation in &seen {
        let Observation::Seen {
            namespace,
            inner_pid,
            ..
        } = observation
        else {
            continue;
        };
        if inner_pid != pid {
            continue;
        }
        let same_namespace: bool = match (namespace, record_namespace) {
            (None, _) => true,
            (_, None) => true,
            (Some(seen_namespace), Some(recorded_namespace)) => {
                seen_namespace == recorded_namespace
            }
        };
        if same_namespace {
            candidates.push(observation);
        }
    }
    let mut same_start: bool = false;
    for observation in &candidates {
        let Observation::Seen {
            start_ticks: Some(found),
            ..
        } = observation
        else {
            continue;
        };
        if found.as_str() == start_ticks {
            same_start = true;
            break;
        }
    }
    if same_start {
        return ForeignStanding::Alive;
    }
    let mut other_start: bool = false;
    for observation in &candidates {
        let Observation::Seen {
            namespace: Some(seen_namespace),
            start_ticks: Some(_),
            ..
        } = observation
        else {
            continue;
        };
        // A different start in the owner's namespace proves the owner ended.
        if let Some(recorded_namespace) = record_namespace
            && seen_namespace == recorded_namespace
        {
            other_start = true;
            break;
        }
    }
    if other_start {
        return ForeignStanding::Gone;
    }
    if let Some(owner_namespace) = record_namespace.as_deref() {
        let mut every_entry_readable: bool = true;
        for observation in observations {
            if matches!(observation, Observation::Unreadable) {
                every_entry_readable = false;
                break;
            }
        }
        let mut every_link_read: bool = true;
        for observation in &seen {
            let Observation::Seen {
                namespace,
                ..
            } = observation
            else {
                every_link_read = false;
                break;
            };
            if namespace.is_none() {
                every_link_read = false;
                break;
            }
        }
        let mut owner_namespace_seen: bool = false;
        for observation in &seen {
            let Observation::Seen {
                namespace: Some(seen_namespace),
                ..
            } = observation
            else {
                continue;
            };
            if seen_namespace.as_str() == owner_namespace {
                owner_namespace_seen = true;
                break;
            }
        }
        if every_entry_readable && every_link_read && owner_namespace_seen {
            return ForeignStanding::Gone;
        }
    }
    return ForeignStanding::Unknown;
}

/// What:
///  Scans the process directory through an injected reader.
/// Why:
///  Tests inspect only disposable fake process trees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await scanForOwner({ record, procRoot });
/// ```
pub fn scan_for_owner_with(
    files: &dyn ProcFiles,
    record: &ClaimRecord,
    proc_root: &Path,
) -> Result<ForeignStanding, ClaimIdentityError> {
    let ClaimRecord::Owned {
        pid,
        birth,
        ..
    } = record
    else {
        return Ok(ForeignStanding::Unknown);
    };
    let parsed = match parse_birth(birth.as_str()) {
        Some(value) => value,
        None => return Ok(ForeignStanding::Unknown),
    };
    let listed: Vec<String> = files.read_dir(proc_root)?;
    let mut observations: Vec<Observation> = Vec::<Observation>::new();
    for entry in listed {
        if !is_process_id(entry.as_str()) {
            continue;
        }
        observations.push(observe(files, proc_root, entry.as_str(), *pid));
    }
    return Ok(judge(
        record,
        parsed.start_ticks.as_str(),
        observations.as_slice(),
    ));
}

/// What:
///  Scans the process directory for one claim owner.
/// Why:
///  Liveness checks use this when the owner id cannot be read in this namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await scanForOwner({ record, procRoot });
/// ```
pub fn scan_for_owner(
    record: &ClaimRecord,
    proc_root: &Path,
) -> Result<ForeignStanding, ClaimIdentityError> {
    return scan_for_owner_with(&SYSTEM_PROC_FILES, record, proc_root);
}

/// Sidecar unit controls for this module.
#[cfg(test)]
#[path = "claim_identity_foreign_process_scan_tests.rs"]
mod tests;
