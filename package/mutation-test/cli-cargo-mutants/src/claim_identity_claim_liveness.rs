//! What:
//!  Whether the owner a claim record names is still alive.
//! Why:
//!  An owner is judged by process id,
//!  start ticks,
//!  boot and PID namespace rather than claim-file age.
//!  A live holder keeps its claim however old it is,
//!  and an owner that cannot be proved gone counts as alive.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { liveOwnerPid, noLiveOwner } from './claim-liveness.ts';
//! ```

/// Import the typed failure branches.
use crate::claim_identity_errors::{
    CargoMutantsToolingError,
    ClaimIdentityError,
};
/// Import the foreign process scan.
use crate::claim_identity_foreign_process_scan::{
    ForeignStanding,
    scan_for_owner_with,
};
/// Import the reader trait and production reader.
use crate::claim_identity_proc_files::{
    ProcFiles,
    SYSTEM_PROC_FILES,
};
/// Import the process identity readers and namespace record.
use crate::claim_identity_process_identity::{
    PidNamespace,
    parse_birth,
    read_boot_id_with,
    read_pid_namespace_with,
    read_process_birth_with,
};
/// Import the claim record shape.
use crate::claim_identity_record::ClaimRecord;
/// Import borrowed paths.
use std::path::Path;

/// What:
///  Whether a recorded namespace and this process's namespace name the same numbering.
/// Why:
///  A recorded id is an id of this namespace only when both names are present and equal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recorded !== undefined && recorded === here;
/// ```
fn same_namespace(
    recorded: Option<&str>,
    here: &PidNamespace,
) -> bool {
    let PidNamespace::Named {
        namespace: here_name,
    } = here
    else {
        return false;
    };
    return match recorded {
        Some(recorded_name) => recorded_name == here_name.as_str(),
        None => false,
    };
}

/// What:
///  Whether a birth text names a boot other than the current one.
/// Why:
///  A claim written before this boot names nothing that can still run.
///  A birth of another spelling proves nothing and does not read the boot file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (parsed !== birthNotParsed) && (parsed.boot !== await readBootId());
/// ```
fn began_in_earlier_boot(
    files: &dyn ProcFiles,
    birth: &str,
    boot_id_path: &Path,
) -> Result<bool, ClaimIdentityError> {
    let parsed = match parse_birth(birth) {
        Some(value) => value,
        None => return Ok(false),
    };
    let current_boot: String = read_boot_id_with(files, boot_id_path)?;
    return Ok(parsed.boot != current_boot);
}

/// What:
///  Judges an owner whose id may not be an id of this namespace.
/// Why:
///  An earlier boot proves death;
///  otherwise only a foreign scan that proves death ends the claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (await beganInEarlierBoot(record.birth)) return noLiveOwner;
/// return (await scanForOwner({ record, procRoot })) === 'gone' ? noLiveOwner : record.pid;
/// ```
fn foreign_owner_pid(
    files: &dyn ProcFiles,
    record: &ClaimRecord,
    proc_root: &Path,
    boot_id_path: &Path,
) -> Result<Option<u64>, ClaimIdentityError> {
    let ClaimRecord::Owned {
        pid,
        birth,
        ..
    } = record
    else {
        return Ok(None);
    };
    if began_in_earlier_boot(files, birth.as_str(), boot_id_path)? {
        return Ok(None);
    }
    let standing: ForeignStanding = scan_for_owner_with(files, record, proc_root)?;
    return match standing {
        ForeignStanding::Gone => Ok(None),
        ForeignStanding::Alive | ForeignStanding::Unknown => Ok(Some(*pid)),
    };
}

/// What:
///  Returns the live owner process id of a record through an injected reader,
///  or none when the claim is released or its owner ended.
/// Why:
///  Tests inspect fake process trees and controlled read failures without touching host state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await liveOwnerPid({ record, path, procRoot });
/// ```
pub fn live_owner_pid_with(
    files: &dyn ProcFiles,
    record: &ClaimRecord,
    claim_path: &str,
    self_pid: u64,
    proc_root: &Path,
    boot_id_path: &Path,
) -> Result<Option<u64>, ClaimIdentityError> {
    let ClaimRecord::Owned {
        pid,
        birth,
        namespace,
    } = record
    else {
        return Ok(None);
    };
    let here: PidNamespace = read_pid_namespace_with(files, self_pid, proc_root);
    if !same_namespace(namespace.as_deref(), &here) {
        return foreign_owner_pid(files, record, proc_root, boot_id_path);
    }
    let current: Result<Option<String>, ClaimIdentityError> =
        read_process_birth_with(files, *pid, proc_root, boot_id_path);
    return match current {
        Ok(Some(found)) => {
            if &found == birth {
                Ok(Some(*pid))
            } else {
                Ok(None)
            }
        }
        Ok(None) => Ok(None),
        Err(error) => Err(ClaimIdentityError::tooling(
            CargoMutantsToolingError::LiveOwnerUndecidable {
                path: claim_path.to_string(),
                pid: *pid,
                cause: error.js_string(),
            },
        )),
    };
}

/// What:
///  Returns the live owner process id of a record,
///  or none when the claim is released or its owner ended.
/// Why:
///  Claim readers use this to decide whether another command still holds an item.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await liveOwnerPid({ record, path, procRoot });
/// ```
pub fn live_owner_pid(
    record: &ClaimRecord,
    claim_path: &str,
    self_pid: u64,
    proc_root: &Path,
    boot_id_path: &Path,
) -> Result<Option<u64>, ClaimIdentityError> {
    return live_owner_pid_with(
        &SYSTEM_PROC_FILES,
        record,
        claim_path,
        self_pid,
        proc_root,
        boot_id_path,
    );
}

/// Sidecar unit controls for this module.
#[cfg(test)]
#[path = "claim_identity_claim_liveness_tests.rs"]
mod tests;
