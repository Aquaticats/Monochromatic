//! What:
//!  Shared file and `flock` probe calls for the earlier release's lock compatibility.
//! Why:
//!  Probing and keeping a legacy lock open the path without following links,
//!  ask `flock` once without waiting and compare the path before removal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { openForProbe, lockIsHeld, statOnDisk, LegacyStanding } from './legacy-flock.ts';
//! ```

/// Import the claim file helpers for no-follow opening and file mode.
use crate::gate_slot_claim_files::{
    open_create_no_follow,
    open_no_follow,
};
/// Import the conflict status and `flock` program name.
use crate::gate_slot_constants::{
    FLOCK_PROGRAM,
    LOCK_FILE_MODE,
    SLOT_CONFLICT_EXIT_CODE,
};
/// Import the typed failure.
use crate::gate_slot_errors::GateSlotError;
/// Import Unix metadata device and inode accessors.
use std::os::unix::fs::MetadataExt;
/// Import the owned file type.
use std::fs::File;
/// Import process spawning and standard stream setup.
use std::process::{
    Command,
    Stdio,
};

/// What:
///  What one legacy lock probe found.
/// Why:
///  Callers distinguish an absent path,
///  a held lock,
///  an unheld file kept for probing and an unheld file removed during the probe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LegacyStanding = 'absent' | 'held' | 'free' | 'retired';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegacyStanding {
    /// No path or no plain file was there.
    Absent,
    /// Another process held the kernel lock.
    Held,
    /// Nobody held it and the file was kept.
    Free,
    /// Nobody held it and the plain file was removed.
    Retired,
}

/// What:
///  The text spelling of a standing for fixtures and callers.
/// Why:
///  Captured outcomes use the TypeScript string union spellings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// standing;
/// ```
impl LegacyStanding {
    /// Returns the TypeScript spelling.
    pub fn as_str(&self) -> &'static str {
        return match self {
            LegacyStanding::Absent => "absent",
            LegacyStanding::Held => "held",
            LegacyStanding::Free => "free",
            LegacyStanding::Retired => "retired",
        };
    }
}

/// What:
///  Device and inode numbers naming one file on disk.
/// Why:
///  A probe must not remove a file that replaced the one it locked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { dev: number; ino: number };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DiskIdentity {
    /// Device number of the file.
    pub device: u64,
    /// Inode number of the file.
    pub inode: u64,
}

/// What:
///  Reads device and inode of the path now,
///  without following a symbolic link.
/// Why:
///  Comparing this identity with the open file proves the path still names the locked file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lstat(path);
/// ```
pub fn stat_on_disk(path: &str) -> Result<Option<DiskIdentity>, GateSlotError> {
    let metadata = std::fs::symlink_metadata(path);
    return match metadata {
        Ok(found) => Ok(Some(DiskIdentity {
            device: found.dev(),
            inode: found.ino(),
        })),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(GateSlotError::tooling(format!(
            "Cannot examine {path}, the lock file the earlier release left ({}).",
            GateSlotError::from_io(error).js_string()
        ))),
    };
}

/// What:
///  Identifies an open file by device and inode.
/// Why:
///  The path check compares it against `stat_on_disk`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { dev: status.dev, ino: status.ino };
/// ```
pub fn identity_of(file: &File) -> Result<DiskIdentity, GateSlotError> {
    let metadata = file.metadata();
    return match metadata {
        Ok(found) => Ok(DiskIdentity {
            device: found.dev(),
            inode: found.ino(),
        }),
        Err(error) => Err(GateSlotError::from_io(error)),
    };
}

/// What:
///  Opens the path for probing without following a link.
/// Why:
///  A link where a lock file belongs is refused and left where it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// openForProbe('/l/slot-1.lock');
/// ```
pub fn open_for_probe(path: &str) -> Result<Option<File>, GateSlotError> {
    let opened = open_no_follow(path);
    return match opened {
        Ok(file) => Ok(Some(file)),
        Err(error) => {
            let mapped: GateSlotError = GateSlotError::from_io(error);
            if mapped.is_missing() {
                Ok(None)
            } else {
                Err(GateSlotError::tooling(format!(
                    "Cannot open {path} to probe the lock of the earlier release ({}); nothing was changed.",
                    mapped.js_string()
                )))
            }
        }
    };
}

/// What:
///  Opens or creates the path for keeping a lock.
/// Why:
///  A gate creates a missing slot file as a waiting earlier-release gate polls it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// openForHold({ path: '/l/slot-1.lock', create: true });
/// ```
pub fn open_for_hold(
    path: &str,
    create: bool,
) -> Result<Option<File>, GateSlotError> {
    if !create {
        return open_for_probe(path);
    }
    let opened = open_create_no_follow(path, LOCK_FILE_MODE);
    return match opened {
        Ok(file) => Ok(Some(file)),
        Err(error) => Err(GateSlotError::tooling(format!(
            "Cannot open or create {path} to keep the lock of the earlier release ({}); nothing was changed.",
            GateSlotError::from_io(error).js_string()
        ))),
    };
}

/// What:
///  Asks `flock` once,
///  without waiting,
///  whether another process holds the lock on the open file.
///  `program` is borrowed `&str` (sibling `String`).
/// Why:
///  Only the exit status proves whether a holder exists,
///  and a probe that cannot run must stop the caller instead of reading as free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lockIsHeld({ descriptor: file.fd, program: 'flock' });
/// ```
pub fn lock_is_held(
    file: &File,
    program: &str,
) -> Result<bool, GateSlotError> {
    // What: Duplicate the open file descriptor for the child's standard input.
    // Why: `flock` locks the open file description it inherits, which the caller keeps open.
    let borrowed: Result<File, std::io::Error> = file.try_clone();
    let status: i32 = match borrowed {
        Ok(handle) => {
            // What: Run `flock` on descriptor zero without waiting.
            // Why: Descriptor zero is the inherited open file description of the lock file.
            let output = Command::new(program)
                .args([
                    "--nonblock",
                    "--exclusive",
                    "--conflict-exit-code=200",
                    "0",
                ])
                .stdin(Stdio::from(handle))
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .output();
            match output {
                Ok(result) => {
                    let stderr_text: String =
                        String::from_utf8_lossy(result.stderr.as_slice()).trim().to_string();
                    let code: i32 = result.status.code().unwrap_or(-1);
                    if code == SLOT_CONFLICT_EXIT_CODE {
                        return Ok(true);
                    }
                    if code == 0 {
                        return Ok(false);
                    }
                    return Err(GateSlotError::tooling(format!(
                        "Could not probe the lock of the earlier release with {program} (status {code}): {stderr_text}"
                    )));
                }
                Err(_) => -1,
            }
        }
        Err(_) => -1,
    };
    return Err(GateSlotError::tooling(format!(
        "Could not probe the lock of the earlier release with {program} (status {status}): "
    )));
}

/// What:
///  Chooses the probe program's name when the caller names none.
/// Why:
///  Production uses the system `flock` program from the search path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// program ?? flockProgram;
/// ```
pub fn program_or_default(program: Option<&str>) -> &str {
    return match program {
        Some(value) => value,
        None => FLOCK_PROGRAM,
    };
}
