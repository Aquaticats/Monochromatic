//! What:
//!  One-time probe of the earlier release's kernel lock on a slot file or directory.
//! Why:
//!  A gate of the earlier release holds a `flock` lock and never reads a claim file,
//!  so a gate of this release asks whether that lock is held without waiting.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { probeLegacyLock } from './legacy-flock.ts';
//! ```

/// Import the most probe attempts constant.
use crate::gate_slot_constants::MOST_PROBE_ATTEMPTS;
/// Import the typed failure.
use crate::gate_slot_errors::GateSlotError;
/// Import the shared open,
/// lock and identity helpers.
use crate::gate_slot_legacy_common::{
    DiskIdentity,
    LegacyStanding,
    identity_of,
    lock_is_held,
    open_for_probe,
    program_or_default,
    stat_on_disk,
};
/// Import the open file type.
use std::fs::File;

/// What:
///  Inputs of one legacy lock probe.
///  `path` and `program` are borrowed text (sibling owned `String`);
///  `after_locking` is a test hook run while the probe holds a free lock.
/// Why:
///  Production uses defaults while tests exercise replacement races and failing probe programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path: string; retireWhenFree: boolean; program?: string; afterLocking?: () => Promise<void>; attemptsLeft?: number }
/// ```
pub struct ProbeLegacyLockInput<'a> {
    /// Lock file or evidence directory path.
    pub path: &'a str,
    /// Whether to remove a plain file nobody holds.
    pub retire_when_free: bool,
    /// Probe program name,
    /// or absent for `flock`.
    pub program: Option<&'a str>,
    /// Hook run once the probe holds the lock before removal.
    pub after_locking: Option<&'a dyn Fn() -> Result<(), GateSlotError>>,
    /// Remaining attempts,
    /// or absent for the default bound.
    pub attempts_left: Option<u32>,
}

/// What:
///  One probe's result,
///  including the retry marker for a replaced path.
/// Why:
///  A path whose file changed while locked must be probed again rather than removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// LegacyStanding | typeof pathChanged;
/// ```
enum ProbeOnce {
    /// A definite standing.
    Standing {
        /// Standing found by the probe.
        standing: LegacyStanding,
    },
    /// The path named another file than the one locked.
    Changed,
}

/// What:
///  Runs one probe on the path.
/// Why:
///  This unit opens the path,
///  probes the lock and removes a free plain file only while holding its lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await probeOnce({ path, retireWhenFree, program, afterLocking });
/// ```
fn probe_once(
    path: &str,
    retire_when_free: bool,
    program: &str,
    after_locking: Option<&dyn Fn() -> Result<(), GateSlotError>>,
) -> Result<ProbeOnce, GateSlotError> {
    // What: Open the path without following links or blocking on a pipe.
    // Why: Only the file the earlier release made may be locked or removed.
    let opened: Option<File> = open_for_probe(path)?;
    let file: File = match opened {
        Some(found) => found,
        None => {
            return Ok(ProbeOnce::Standing {
                standing: LegacyStanding::Absent,
            });
        }
    };
    // What: Read the opened file's identity before probing.
    // Why: The path check after locking needs the same device and inode to compare.
    let status: DiskIdentity = identity_of(&file)?;
    // What: Read the opened file's type.
    // Why: A non-plain file is never a lock file the earlier release made and is left alone.
    let metadata = file.metadata();
    let is_plain_file: bool = match metadata {
        Ok(found) => found.is_file(),
        Err(error) => return Err(GateSlotError::from_io(error)),
    };
    if retire_when_free && !is_plain_file {
        return Ok(ProbeOnce::Standing {
            standing: LegacyStanding::Absent,
        });
    }
    // What: Ask `flock` whether another process holds the lock on the open file.
    // Why: A held lock is a live old-style gate and is never removed.
    if lock_is_held(&file, program)? {
        return Ok(ProbeOnce::Standing {
            standing: LegacyStanding::Held,
        });
    }
    if !retire_when_free {
        return Ok(ProbeOnce::Standing {
            standing: LegacyStanding::Free,
        });
    }
    if let Some(callback) = after_locking {
        callback()?;
    }
    // What: Read what the path names now while this probe still holds the lock.
    // Why: Another probe may have retired this file and an earlier gate may have created a new one.
    let on_disk: Option<DiskIdentity> = stat_on_disk(path)?;
    let current: DiskIdentity = match on_disk {
        Some(found) => found,
        None => {
            return Ok(ProbeOnce::Standing {
                standing: LegacyStanding::Absent,
            });
        }
    };
    if current.device != status.device || current.inode != status.inode {
        return Ok(ProbeOnce::Changed);
    }
    // What: Remove the path while the probe still holds its lock.
    // Why: An earlier command cannot take the name between the check and the removal.
    let removed: Result<(), std::io::Error> = std::fs::remove_file(std::path::Path::new(path));
    return match removed {
        Ok(()) => Ok(ProbeOnce::Standing {
            standing: LegacyStanding::Retired,
        }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(ProbeOnce::Standing {
            standing: LegacyStanding::Absent,
        }),
        Err(error) => Err(GateSlotError::tooling(format!(
            "Cannot remove {path}, the lock file the earlier release left ({}).",
            GateSlotError::from_io(error).js_string()
        ))),
    };
}

/// What:
///  Asks once,
///  without waiting,
///  whether a process of the earlier release holds the kernel lock on a path.
/// Why:
///  The probe is the compatibility check a slot gate performs before taking a slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standing = await probeLegacyLock({ path, retireWhenFree: true });
/// ```
pub fn probe_legacy_lock(
    input: &ProbeLegacyLockInput<'_>,
) -> Result<LegacyStanding, GateSlotError> {
    let program: &str = program_or_default(input.program);
    // What: Count attempts down in a loop.
    // Why: A path that keeps being replaced must stop with a named refusal.
    let mut attempts: u32 = match input.attempts_left {
        Some(value) => value,
        None => MOST_PROBE_ATTEMPTS,
    };
    loop {
        if attempts < 1 {
            return Err(GateSlotError::tooling(format!(
                "{} keeps being replaced by another lock file while it is probed; nothing was removed. Run the command again.",
                input.path
            )));
        }
        let found: ProbeOnce = probe_once(
            input.path,
            input.retire_when_free,
            program,
            input.after_locking,
        )?;
        match found {
            ProbeOnce::Standing {
                standing,
            } => return Ok(standing),
            ProbeOnce::Changed => {
                attempts -= 1;
            }
        }
    }
}

/// What:
///  Probes with production defaults for one path.
/// Why:
///  Callers that only need standing of a lock file avoid constructing the full input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// probeLegacyLock({ path, retireWhenFree });
/// ```
pub fn probe_legacy_lock_default(
    path: &str,
    retire_when_free: bool,
) -> Result<LegacyStanding, GateSlotError> {
    return probe_legacy_lock(&ProbeLegacyLockInput {
        path,
        retire_when_free,
        program: None,
        after_locking: None,
        attempts_left: None,
    });
}
