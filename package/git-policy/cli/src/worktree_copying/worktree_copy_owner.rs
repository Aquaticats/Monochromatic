//! What:
//!  The process that owns one item of a copy transaction (a journal,
//! a stage claim,
//! a temporary file),
//! its own record of the running process,
//! and the proof of whether an owner still runs.
//!  The owner type itself stands in `transaction/transaction_owner.rs`,
//! with the transaction's own owner record.
//! Why:
//!  Concurrent adds in one repository must never wait for one another,
//! so no lock stands between them.
//! An item has exactly
//!  one owner,
//! and any other command may touch an item only when its owner is proven dead:
//! the live copy of an add is never
//!  recovered or reaped,
//! a dead one is.
//! The owner is part of the item's name,
//! so taking over a dead owner's journal is one
//!  atomic rename (a single winner,
//! no lock file,
//! no stale lock to retire).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const owner = currentCopyOwner(); // { pid, birthIdentity, pidNamespace }
//! const name = `${id}.${owner.token()}.json`;
//! if (!CopyOwner.fromToken(token).isAlive(path)) { /* the item may be taken over */ }
//! ```

use crate::process::pid_namespace::{
    ForeignStanding,
    current_pid_namespace,
    foreign_owner_standing,
};
use crate::process::process_identity::{
    current_birth_identity,
    process_birth_identity,
};
/// The owner type an item of a copy names,
/// which stands with the transaction's owner record.
use crate::transaction::transaction_owner::CopyOwner;
use crate::worktree_copying::worktree_copy_error::{
    WorktreeCopyError,
    failure_with_cause,
};
use std::path::Path;

/// What:
///  The owner of the running process.
/// Why:
///   Every item this process creates names it,
/// so a later command can tell a live copy from an abandoned one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentCopyOwner(): CopyOwner;
/// ```
///
/// # Errors
///  When the platform cannot report the running process's birth identity.
pub fn current_copy_owner() -> Result<CopyOwner, WorktreeCopyError> {
    let birth: String = match current_birth_identity() {
        Ok(found) => found,
        Err(error) => {
            return Err(failure_with_cause(
                "monochromatic-git-policy-cli: the identity of this process is unavailable, so a copy cannot name its owner.",
                Some(&error),
            ));
        }
    };
    return Ok(CopyOwner {
        pid: i64::from(std::process::id()),
        birth_identity: birth,
        pid_namespace: current_pid_namespace(),
    });
}

/// What:
///  The identity of `pid` as an owner a record can name,
/// or nothing when the platform will not report it.
/// Why:
///   A record of a worktree add names the Git process the add started,
/// so a later command can tell an add whose
///  Git still runs from one whose Git is gone:
/// the command still holds the child unreaped,
///  so its number cannot mean another process here,
/// and the birth identity is what a later reader compares after the
///  child is gone and its number is free again.
/// A process the platform will not report leaves the record unnamed,
/// and
///  the settlement's own bound covers that case rather than keeping the record forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const owner = CopyOwner.ofProcess(pid); // undefined when /proc does not answer
/// ```
pub fn copy_owner_of_process(pid: u32) -> Option<CopyOwner> {
    let id: i64 = i64::from(pid);
    let birth: String = process_birth_identity(id).ok().flatten()?;
    return Some(CopyOwner {
        pid: id,
        birth_identity: birth,
        pid_namespace: current_pid_namespace(),
    });
}

/// What:
///  Whether the owner a token names is proven dead;
/// an absent or unreadable token names nobody,
/// so nobody can be alive there.
/// Why:
///   Items written before owners existed,
/// and strangers' files,
/// must not stay in the journal root forever;
/// and an owner the
///  platform will not report on is not proven dead,
/// so its item is kept rather than taken.
/// An owner of another namespace whose item
///  is older than the patience is neither:
/// the command stops (owner,
/// 2026-11-04,
/// "Refuse and name it (Recommended)"),
/// from one
///  reading of the item's age,
/// so that a refusal is never swallowed as "not dead".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ownerIsDead(token: string | undefined, itemPath: string): boolean; // throws when the owner is of another namespace and the item is older than the patience
/// ```
pub fn token_owner_is_dead(
    token: Option<&str>,
    item: &Path,
) -> Result<bool, WorktreeCopyError> {
    let Some(owner) = token.and_then(CopyOwner::from_token) else {
        return Ok(true);
    };
    let standing = foreign_owner_standing(owner.pid_namespace.as_deref(), item);
    if let Some(ForeignStanding::Refused(refused)) = &standing {
        return Err(WorktreeCopyError(refused.describe(owner.pid)));
    }
    // `match` on the proof: only a clean answer of "not running" is a dead owner; what the platform will not say is not proof.
    match owner.alive_by(standing) {
        Ok(alive) => return Ok(!alive),
        Err(_unproven) => return Ok(false),
    }
}

#[cfg(test)]
#[path = "worktree_copy_owner_tests.rs"]
mod tests;
