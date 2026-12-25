//! What:
//!  Keeps the earlier release's kernel lock on a slot file while a claim is held.
//! Why:
//!  A waiting gate of the earlier release polls the kernel lock and reads no claim file,
//!  so a gate of this release holds the lock for exactly as long as its claim.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { holdLegacyLock, type LegacyHold } from './legacy-flock.ts';
//! // import { holdLegacyLockOrGiveBack } from './legacy-hold-or-give-back.ts';
//! ```

/// Import the claim type whose failure gives a claim back.
use crate::gate_slot_claims::OwnerClaim;
/// Import the legacy-lock constants.
use crate::gate_slot_constants::MOST_PROBE_ATTEMPTS;
/// Import the typed failure.
use crate::gate_slot_errors::GateSlotError;
/// Import the shared open,
/// lock and identity helpers.
use crate::gate_slot_legacy_common::{
    DiskIdentity,
    identity_of,
    lock_is_held,
    open_for_hold,
    program_or_default,
    stat_on_disk,
};
/// Import the open file type.
use std::fs::File;

/// What:
///  A kernel lock this gate holds on a legacy lock file.
/// Why:
///  The open file description holds the kernel lock and releases it when dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// AsyncDisposable;
/// ```
#[derive(Debug)]
pub struct LegacyLock {
    /// The open file whose open file description holds the lock.
    file: Option<File>,
}

/// What:
///  Releases the kernel lock on this file.
/// Why:
///  The gate gives the kernel lock back just before releasing its claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await lock[Symbol.asyncDispose]();
/// ```
impl LegacyLock {
    /// What:
    ///  Drops the open file descriptor,
    ///  releasing the kernel lock.
    /// Why:
    ///  A waiting earlier-release gate can then take the slot after the claim is given back.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await lock[Symbol.asyncDispose]();
    /// ```
    pub fn release(&mut self) {
        let _dropped: Option<File> = self.file.take();
    }
}

/// What:
///  What keeping a legacy lock found.
/// Why:
///  Callers distinguish a busy lock,
///  an absent path and a held lock they must release.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LegacyHold = { kind: 'busy' } | { kind: 'absent' } | { kind: 'kept'; lock: AsyncDisposable };
/// ```
#[derive(Debug)]
pub enum LegacyHold {
    /// Another process holds the lock.
    Busy,
    /// No path was there and creation was not requested.
    Absent,
    /// This gate holds the lock.
    Kept {
        /// The lock to give back when the gate ends.
        lock: LegacyLock,
    },
}

/// What:
///  Inputs of keeping a legacy lock.
///  `path` and `program` are borrowed text (sibling owned `String`).
/// Why:
///  Slot files are created when missing while evidence directories are only locked when present.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path: string; create: boolean; program?: string; attemptsLeft?: number }
/// ```
pub struct HoldLegacyLockInput<'a> {
    /// Lock file or directory path.
    pub path: &'a str,
    /// Whether to create a missing plain lock file.
    pub create: bool,
    /// Probe program name,
    /// or absent for `flock`.
    pub program: Option<&'a str>,
    /// Remaining attempts,
    /// or absent for the default bound.
    pub attempts_left: Option<u32>,
}

/// What:
///  Takes the kernel lock the earlier release would poll for,
///  without waiting,
///  and keeps it.
/// Why:
///  A waiting earlier-release gate then finds the slot held while this gate's claim lives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hold = await holdLegacyLock({ path: '/l/slot-1.lock', create: true });
/// ```
pub fn hold_legacy_lock(
    input: &HoldLegacyLockInput<'_>,
) -> Result<LegacyHold, GateSlotError> {
    let program: &str = program_or_default(input.program);
    let mut attempts: u32 = match input.attempts_left {
        Some(value) => value,
        None => MOST_PROBE_ATTEMPTS,
    };
    loop {
        if attempts < 1 {
            return Err(GateSlotError::tooling(format!(
                "{} keeps being replaced by another lock file while its lock is taken; nothing was changed. Run the command again.",
                input.path
            )));
        }
        // What: Open or create the path for keeping its lock.
        // Why: A missing slot file is created as a polling gate would create it.
        let opened: Option<File> = open_for_hold(input.path, input.create)?;
        let file: File = match opened {
            Some(found) => found,
            None => return Ok(LegacyHold::Absent),
        };
        // What: Read the opened file's identity before asking `flock`.
        // Why: The path check after locking compares device and inode with this file.
        let status: DiskIdentity = identity_of(&file)?;
        // What: Read the opened file's type.
        // Why: A directory or pipe where a slot file belongs is refused before anything else.
        let metadata = file.metadata();
        let is_plain_file: bool = match metadata {
            Ok(found) => found.is_file(),
            Err(error) => return Err(GateSlotError::from_io(error)),
        };
        if input.create && !is_plain_file {
            return Err(GateSlotError::tooling(format!(
                "{} is not a plain file, and no run of the earlier release makes anything else at a slot file, so it cannot hold the slot and nothing was changed. Move it away or remove it, then run the command again.",
                input.path
            )));
        }
        // What: Ask `flock` whether another process holds the lock now.
        // Why: A busy lock is another live gate and must not be taken over.
        if lock_is_held(&file, program)? {
            return Ok(LegacyHold::Busy);
        }
        // What: Check that the path still names the locked file.
        // Why: A replaced or removed path makes this hold stale and requires another attempt.
        let current: Option<DiskIdentity> = stat_on_disk(input.path)?;
        let same_file: bool = match current {
            Some(found) => {
                found.device == status.device && found.inode == status.inode
            }
            None => false,
        };
        if !same_file {
            attempts -= 1;
            continue;
        }
        return Ok(LegacyHold::Kept {
            lock: LegacyLock {
                file: Some(file),
            },
        });
    }
}

/// What:
///  Takes the legacy kernel lock with a claim already held,
///  giving the claim back if the lock cannot be taken.
/// Why:
///  A refused gate must not keep its claim for as long as it lives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await holdLegacyLockOrGiveBack({ path: '/l/slot-1.lock', claim });
/// ```
pub fn hold_legacy_lock_or_give_back(
    path: &str,
    claim: &OwnerClaim,
) -> Result<LegacyHold, GateSlotError> {
    let hold: Result<LegacyHold, GateSlotError> = hold_legacy_lock(&HoldLegacyLockInput {
        path,
        create: true,
        program: None,
        attempts_left: None,
    });
    return match hold {
        Ok(value) => Ok(value),
        Err(error) => {
            let released: Result<(), GateSlotError> = claim.release();
            match released {
                Ok(()) => Err(error),
                Err(release_error) => Err(release_error),
            }
        }
    };
}
