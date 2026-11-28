//! What:
//!  The refusal a removal owes a lock whose words are not its add's,
//!  read before the removal unmounts or destroys anything.
//! Why:
//!  Git refuses a locked registration to its own removal and refuses it to one force,
//!  so Git's own message names `-f -f` as the spelling that gets past a lock
//!  (`doc/planning/cli-git-zfs-add-time-git-lock-design.md`,
//!  "What Git 2.56.1 does"),
//!  and that spelling here runs the wrapper's removal instead of Git's.
//!  The wrapper's order reads the lock at its Git settle alone,
//!  which comes after the snapshot batch,
//!  the head destroy and the origin attempt,
//!  and the settle refuses words it cannot recompose from the add's nonce
//!  (the same design's S3),
//!  so a person's lock met only there would be met after the clone's history went.
//!  Measured at `8bdae8a0d8`:
//!  with a person's lock on a slot's registration,
//!  a removal destroyed the clone's own snapshots,
//!  the origin snapshot and the head,
//!  and only then refused.
//!  The entry therefore reads the lock under the slot's claim,
//!  before the unmount,
//!  the plan and every destroy,
//!  and words this add did not write refuse the removal as the add's own resume
//!  refuses them.
//!  The order's first write is the slot's claim file,
//!  which stopping gives back:
//!  the claim is the one record a refusal leaves behind,
//!  and no sentence here promises a removal that wrote nothing.
//!  The resumed path whose clone is already gone reads the lock too,
//!  first of its own steps,
//!  because it publishes the plan's lines and destroys the origin snapshot.
//!  The read is the lock design's own,
//!  so the removal and the add's resume cannot disagree about whose a lock is.
//!
//!  The owner answered on 2026-11-28 that two forces pass a person's lock,
//!  and the act stated with that answer is that "the wrapper deletes the person's
//!  lock file and then runs the removal"
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "Two forces at a person's lock"),
//!  so this file answers three things rather than two:
//!  the lock is the add's,
//!  it is a person's and the removal stops,
//!  or it is a person's and two forces deleted it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! theLocksAnswer(commonDir, slot, force); // nothing, one line about the lock it deleted, or the stop
//! ```

use crate::worktree_clone_binding_record::lock_words::{
    LockStanding,
    lock_standing_of,
};
use crate::worktree_clone_binding_record::registration_home::home_folder;
use crate::worktree_clone_managed_lock::lock_and_pointer_readings::read_the_lock;
use crate::worktree_clone_managed_lock::reading_a_bounded_file::Reading;
use crate::worktree_clone_managed_lock::recorded_lock_facts::read_the_recorded_facts;
use crate::worktree_clone_removal_proof_and_plan::removal_force::RemovalForce;
use crate::worktree_clone_removal_proof_and_plan::removal_stop::RemovalStop;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The lock a person left on this slot's registration,
///  when one stands whose words are not this add's:
///  the registration it lives in and why it is not the add's.
/// Why:
///  The two answers this route gives about a lock begin with the same read,
///  and the one that refuses and the one that deletes must see the same words,
///  so the reading lives in one function rather than two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AForeignLock = { registration: string; cause: string };
/// ```
struct AForeignLock {
    /// The registration folder whose `locked` file the person wrote.
    registration: PathBuf,
    /// What the lock's own words say,
    /// or that its file is empty,
    /// which is what a lock with no reason leaves.
    cause: String,
}

/// What:
///  Whether a standing lock whose words are not this add's keeps this removal
///  from starting,
///  the stop that says so,
///  or the line a two-force removal prints about the lock it deleted.
/// Why:
///  A lock with no words of the add's is a lock a person set,
///  and the settle would refuse it after every destroy,
///  so the question is asked here where refusing costs nothing.
///  Absence,
///  the add's whole sentence and its cut-short prefix are all the wrapper's own:
///  the settle writes a lost lock again and completes a short one.
///  Two forces delete a lock the wrapper cannot attribute to this add,
///  and one force or none refuses it naming that spelling.
///
/// # Throws
/// The lock's own words,
/// the read that refused them,
/// the binding the lock's sentence is recomposed from,
/// or the unlink a two-force removal could not make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theLocksAnswer(commonDir, slot, force);
/// ```
pub(super) fn the_locks_answer(
    common_dir: &Path,
    slot: &str,
    force: RemovalForce,
) -> Result<Option<String>, RemovalStop> {
    let Some(foreign) = the_foreign_lock(common_dir, slot)? else {
        return Ok(None);
    };
    if force.is_twice() {
        return crate::worktree_clone_removal_proof_and_plan::removal_forced_acts::delete_the_persons_lock(
            foreign.registration.as_path(),
        )
        .map(Some);
    }
    return Err(RemovalStop::TheLocksWordsAreNotThisAdds {
        slot: String::from(slot),
        cause: foreign.cause,
    });
}

/// What:
///  The lock's file that a removal carrying two forces is about to delete,
///  read before the entry deletes it.
/// Why:
///  The removal deletes the lock at its first steps and prints the line about
///  that act only in the report a finished removal writes,
///  so a stop in between used to leave the person's protection gone and say
///  nothing of it.
///  The order reads this before the entry runs and names the lock in every stop
///  that follows,
///  and the entry's own `the_locks_answer` still makes the unlink.
///  Nothing is deleted here,
///  and a lock that goes between this read and that unlink is no refusal,
///  as the unlink itself treats a missing file.
///
/// # Throws
/// The lock's own words,
/// the read that refused them,
/// or the binding the lock's sentence is recomposed from,
/// exactly as the entry's own read answers them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lock = theLockTwoForcesDelete(commonDir, slot, force); // the file, or nothing
/// ```
pub(super) fn the_lock_two_forces_delete(
    common_dir: &Path,
    slot: &str,
    force: RemovalForce,
) -> Result<Option<PathBuf>, RemovalStop> {
    let Some(foreign) = the_foreign_lock(common_dir, slot)? else {
        return Ok(None);
    };
    if !force.is_twice() {
        return Err(RemovalStop::TheLocksWordsAreNotThisAdds {
            slot: String::from(slot),
            cause: foreign.cause,
        });
    }
    return Ok(Some(
        foreign
            .registration
            .join(crate::worktree_clone_removal_proof_and_plan::removal_forced_acts::THE_LOCKS_FILE),
    ));
}

/// What:
///  The read both answers above begin with:
///  the lock on this slot's registration whose words are not this add's,
///  or nothing where it is absent,
///  empty of a person's reason,
///  or the add's own.
/// Why:
///  One read serves the refusal and the deletion,
///  so the words a person meets in the stop are the words the unlink was decided
///  on.
///
/// # Throws
/// The binding that could not be read,
/// or the lock's file that could not be read,
/// in the sentence the person gets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const foreign = theForeignLock(commonDir, slot);
/// ```
fn the_foreign_lock(
    common_dir: &Path,
    slot: &str,
) -> Result<Option<AForeignLock>, RemovalStop> {
    let home: PathBuf = home_folder(common_dir);
    let facts = read_the_recorded_facts(common_dir, slot).map_err(|refusal| {
        return RemovalStop::NoBinding {
            slot: String::from(slot),
            reason: refusal.words(slot, home.as_path()),
        };
    })?;
    let Some(registration) = facts.registration.as_ref() else {
        return Ok(None);
    };
    let cause: String = match read_the_lock(registration) {
        Reading::Absent => return Ok(None),
        Reading::Refused(refused) => refused.words(),
        Reading::Bytes(bytes) => match lock_standing_of(bytes.as_slice(), &facts.nonce) {
            LockStanding::Verified
            | LockStanding::CutShort {
                ..
            } => return Ok(None),
            LockStanding::Foreign => {
                let text: std::borrow::Cow<'_, str> = String::from_utf8_lossy(bytes.as_slice());
                let line: &str = text.lines().next().unwrap_or("");
                if line.is_empty() {
                    String::from(
                        "its file is empty, which is also what a person's `git worktree lock` with no reason leaves",
                    )
                } else {
                    format!("its words are `{line}`")
                }
            }
        },
    };
    return Ok(Some(AForeignLock {
        registration: registration.clone(),
        cause,
    }));
}
