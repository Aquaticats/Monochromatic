//! What:
//!  The per-slot claim a whole removal holds:
//!  taken before its first read,
//!  held through every destroy and every record it writes,
//!  and given back after its last step.
//! Why:
//!  Two removals of one slot,
//!  and an add of it,
//!  write the same binding record,
//!  the same plan folder and the same registration,
//!  so one of them must own the slot for as long as it works.
//!  A removal that took no claim was serialized by nothing
//!  (`doc/planning/cli-git-zfs-origin-cleanup-record-design.md`,
//!  "The removal's one order of writes and removals",
//!  steps 1 and 14;
//!  `SPEC.md`,
//!  "The per-slot claim").
//!  The claim is the add's own (`converting_the_main_checkout/single_owner_claim.rs`),
//!  keyed by the same `<slot>.claim.<generation>` name in the same folder,
//!  so a removal and an add of one slot meet each other rather than interleave.
//!  It is taken at the order's step 1,
//!  which is why this file is the completion's first call and not the entry's:
//!  the entry is one part of the order and the claim has to outlast every part.
//!  A typed removal waits a bounded time for a removal of the same slot to end,
//!  and any other holder is refused rather than queued,
//!  and a removal that is killed before its last step leaves a claim whose owner no longer runs,
//!  which the next command takes over under the claim's own rule,
//!  so nothing is left to clean up by hand.
//!  A refusal or an error before the last step gives the claim back as the error path's own drop,
//!  best effort:
//!  a rewrite that fails there leaves the claim naming this process,
//!  and the claim's liveness rule frees the slot once the process ends,
//!  when the next command takes the next generation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const claim = takeTheRemovalsClaim(commonDir, slot);
//! // ... the whole removal ...
//! const end = releaseAtTheLastStep(claim);
//! ```

use crate::converting_the_main_checkout::single_owner_claim::{
    ClaimOutcome,
    OwnerClaim,
    take_claim_with_purpose,
};
use crate::converting_the_main_checkout::single_owner_claim_files::read_record;
/// The reader that names the purpose of the note beside a claim.
use crate::converting_the_main_checkout::single_owner_claim_purpose_note::claim_purpose_of;
use crate::converting_the_main_checkout::single_owner_claim_record::{
    ClaimPurpose,
    ClaimRecord,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    claim_prefix,
    home_folder,
    open_or_create_home,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::{
    RecordedBinding,
    read_the_recorded_binding,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::{
    ANOTHER_REMOVALS_CLAIM_WAIT,
    waiting_notice_after,
};
use std::ffi::{
    OsStr,
    OsString,
};
use std::os::unix::ffi::OsStrExt;
use std::time::Duration;
/// Import the one taker the add and the removal share.
/// What:
///  `take_the_slot_claim_over_a_try_to_settle_with_purpose` takes the slot's claim,
///  asking a running try of the commit service to let go while it looks again.
/// Why:
///  A removal waits for a try's claim and,
/// in its order,
/// for a removal of the same slot,
///  and it uses the same mechanism as an add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { takeTheSlotClaimOverATryToSettle } from './taking_the_slot_claim_over_a_try_to_settle';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::taking_the_slot_claim_over_a_try_to_settle::take_the_slot_claim_over_a_try_to_settle_with_purpose;
use std::path::{
    Path,
    PathBuf,
};

/// How long one look at a removal's claim lasts between two looks.
/// Why:
///  A removal of a clone takes seconds,
///  so a look every 50 ms notices its end promptly;
///  the wait spends no processor time while it sleeps.
const A_LOOK_AT_THE_CLAIMS: Duration = Duration::from_millis(50);

/// What:
///  The worktree and its registration a typed removal checks after a removal holder ends.
/// Why:
///  The holder's own removal took the worktree and its registration away when it finished;
///  seeing both gone is what lets this command answer that the worktree was just removed.
///
pub(crate) struct TheRemovedWorktree {
    /// The worktree path the binding named.
    pub(crate) worktree: PathBuf,
    /// The registration directory under the common directory's `worktrees` folder.
    pub(crate) registration: PathBuf,
}

impl TheRemovedWorktree {
    /// The worktree and registration paths one recorded binding names.
    pub(crate) fn of_recorded_binding(
        common_dir: &Path,
        recorded: &RecordedBinding,
    ) -> TheRemovedWorktree {
        let name: OsString = OsString::from(OsStr::from_bytes(recorded.registration_id.as_slice()));
        return TheRemovedWorktree {
            worktree: recorded.slot_path.clone(),
            registration: common_dir.join("worktrees").join(name),
        };
    }

    /// What:
    ///  The same paths read from the slot's binding record,
    ///  when that record reads.
    pub(crate) fn of_binding(
        common_dir: &Path,
        slot: &str,
    ) -> Option<TheRemovedWorktree> {
        let recorded: RecordedBinding = read_the_recorded_binding(common_dir, slot).ok()?;
        return Some(TheRemovedWorktree::of_recorded_binding(
            common_dir, &recorded,
        ));
    }

    /// Whether both the worktree folder and its registration are gone.
    fn is_gone(&self) -> bool {
        return path_is_gone(self.worktree.as_path()) && path_is_gone(self.registration.as_path());
    }
}

/// Whether `path` answers that nothing stands at it.
/// A read that fails for another reason proves nothing gone.
fn path_is_gone(path: &Path) -> bool {
    return matches!(
        std::fs::symlink_metadata(path),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound
    );
}

/// What a claim the removal order takes came to.
/// Why:
///  A holder removal that finished took the worktree with it,
/// so the order ends well there;
///  otherwise the order holds the claim and does all its checks.
///
pub(crate) enum TheClaimTheOrderTook {
    /// The order holds the slot's claim.
    Held(RemovalClaim),
    /// The removal that held the slot had just removed the worktree and ended its registration.
    JustRemoved {
        /// Which kind of removal had held the slot.
        by: ClaimPurpose,
    },
}

/// The wait a typed removal gives another removal of the same slot.
pub(crate) fn the_typed_removals_claim_wait() -> TheWaitForAHolderToLeave {
    return TheWaitForAHolderToLeave::for_a_claim_holder(
        ANOTHER_REMOVALS_CLAIM_WAIT,
        A_LOOK_AT_THE_CLAIMS,
        waiting_notice_after(),
    );
}

/// What:
///  The claim one removal holds on one slot for as long as its order runs.
/// Why:
///  Dropping it gives the slot back,
///  so a refusal or an error in the middle of the order releases it without the
///  order having to name every way it can end.
///  The claim files stay where the add's own claim leaves them:
///  the newest generation is never removed,
///  and a released one is rewritten in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RemovalClaim = { claim: OwnerClaim; slot: string };
/// ```
#[derive(Debug)]
pub struct RemovalClaim {
    /// The claim this process took,
    /// which its drop releases when the order ends before its last step.
    claim: OwnerClaim,
    /// The slot the claim is about,
    /// which the release's sentence names.
    slot: String,
}

/// What:
///  Whether the removal gave the slot back at the order's last step.
/// Why:
///  The report says what a person still has to do,
///  and a claim that could not be rewritten is one of those things:
///  it names this process until the process ends,
///  and then stops counting as alive without any hand cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClaimEnd = { kind: 'held' } | { kind: 'released' } | { kind: 'refused'; said: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ClaimEnd {
    /// The order still runs and has not reached its last step.
    /// A report a person reads after a removal returns never carries this.
    Held,
    /// The claim's file says `released`,
    /// so the next command on this slot starts at once.
    Released,
    /// The claim's file could not be rewritten,
    /// and it stops counting as alive when this process ends.
    RefusedToRelease {
        /// What the rewrite answered,
        /// in the claim module's own words.
        said: String,
    },
}

/// What:
///  Take the slot's claim for a whole removal,
///  or refuse with the live owner's process and claim file.
/// Why:
///  This is the order's step 1:
///  nothing of the removal reads a record or writes one before the claim stands,
///  and the add takes the same claim,
///  so an add and a removal of one slot cannot both work.
///
/// # Throws
/// A claim a live command holds,
/// one that cannot be taken,
/// or the record folder that cannot be opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claim = takeTheRemovalsClaim(commonDir, slot);
/// ```
fn a_record_home_or_its_stop<T, E: std::fmt::Display>(
    result: Result<T, E>,
    slot: &str,
    home: &Path,
) -> Result<T, RemovalStop> {
    return match result {
        Ok(value) => Ok(value),
        Err(error) => Err(RemovalStop::TheClaimCannotBeTaken {
            slot: String::from(slot),
            said: format!(
                "the wrapper's record folder {} cannot be opened ({error})",
                home.display()
            ),
        }),
    };
}

/// What:
///  Take the slot's claim,
///  with the purpose the note beside it names for a later reader.
/// Why:
///  A removal names its purpose,
///  and the cancel command names none,
///  so a typed removal refuses at once behind a cancel.
///
pub(crate) fn take_the_slot_claim_with_purpose(
    common_dir: &Path,
    slot: &str,
    purpose: ClaimPurpose,
) -> Result<RemovalClaim, RemovalStop> {
    let home: PathBuf = home_folder(common_dir);
    a_record_home_or_its_stop(open_or_create_home(common_dir), slot, home.as_path())?;
    return match take_claim_with_purpose(home.as_path(), claim_prefix(slot).as_os_str(), purpose) {
        Ok(ClaimOutcome::Held(claim)) => Ok(RemovalClaim {
            claim,
            slot: String::from(slot),
        }),
        Ok(ClaimOutcome::Busy(owner)) => Err(RemovalStop::TheSlotIsClaimed {
            slot: String::from(slot),
            pid: owner.pid,
            path: owner.path,
            forced_act_since: owner.forced_act_since,
            waited: None,
        }),
        Err(error) => Err(RemovalStop::TheClaimCannotBeTaken {
            slot: String::from(slot),
            said: format!("{error}"),
        }),
    };
}

pub fn take_the_removals_claim(
    common_dir: &Path,
    slot: &str,
) -> Result<RemovalClaim, RemovalStop> {
    return take_the_slot_claim_with_purpose(common_dir, slot, ClaimPurpose::Removal);
}

/// What:
///  [`take_the_removals_claim`],
///  and where the live owner is the commit service's try to settle an unfinished add,
///  ask it to let go and take the claim when it has.
/// Why:
///  A removal or an add a person typed wins over a try,
///  which reads every file of the clone and may stand for minutes.
///  The wrapper never starts itself,
///  so the try runs inside the service and cannot be ended from outside.
///
/// # Throws
/// The stops of [`take_the_removals_claim`],
/// the live owner's among them when it is no try or did not let go within the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claim = takeTheClaimOverATryToSettle(commonDir, slot);
/// ```
#[cfg(test)]
pub(crate) fn take_the_claim_over_a_try_to_settle(
    common_dir: &Path,
    slot: &str,
) -> Result<RemovalClaim, RemovalStop> {
    let home: PathBuf = home_folder(common_dir);
    a_record_home_or_its_stop(open_or_create_home(common_dir), slot, home.as_path())?;
    return match take_the_slot_claim_over_a_try_to_settle_with_purpose(
        home.as_path(),
        slot,
        ClaimPurpose::Removal,
    ) {
        Ok(ClaimOutcome::Held(claim)) => Ok(RemovalClaim {
            claim,
            slot: String::from(slot),
        }),
        Ok(ClaimOutcome::Busy(owner)) => Err(RemovalStop::TheSlotIsClaimed {
            slot: String::from(slot),
            pid: owner.pid,
            path: owner.path,
            forced_act_since: owner.forced_act_since,
            waited: None,
        }),
        Err(error) => Err(RemovalStop::TheClaimCannotBeTaken {
            slot: String::from(slot),
            said: format!("{error}"),
        }),
    };
}

/// What:
///  Take the claim for a removal order,
///  waiting a bounded time when a removal of the same slot holds it,
///  and answer that the worktree was just removed when that holder took both the worktree and its registration away.
/// Why:
///  A person's second removal of one slot asked for the same worktree to be gone,
///  so when the commit service's removal or another typed removal holds the claim the second removal
///  waits for it to end instead of refusing;
///  an add,
///  a settling,
///  a conversion or a claim that does not name a removal still refuses at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const taken = takeTheClaimForTheOrder(commonDir, slot, purpose, wait, removed);
/// ```
pub(crate) fn take_the_claim_for_the_order(
    common_dir: &Path,
    slot: &str,
    purpose: ClaimPurpose,
    wait: Option<&TheWaitForAHolderToLeave>,
    removed: Option<&TheRemovedWorktree>,
) -> Result<TheClaimTheOrderTook, RemovalStop> {
    let home: PathBuf = home_folder(common_dir);
    a_record_home_or_its_stop(open_or_create_home(common_dir), slot, home.as_path())?;
    // What: the removal purpose last seen on the newest claim,
    //       with the owner and claim file it belonged to.
    // Why:  an installed release removes its note before it marks its claim released,
    //       so the same owner standing without a note is looked at again rather than refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let lastRemovalHolder: { purpose: ClaimPurpose; pid: number; path: string } | undefined;
    // ```
    let mut last_removal_holder: Option<(ClaimPurpose, i64, PathBuf)> = None;
    loop {
        let taken: Result<
            ClaimOutcome,
            crate::converting_the_main_checkout::subvolume_error::MigrateError,
        > = take_the_slot_claim_over_a_try_to_settle_with_purpose(home.as_path(), slot, purpose);
        match taken {
            Ok(ClaimOutcome::Held(claim)) => {
                if let (Some((by, _, _)), Some(gone)) = (last_removal_holder, removed)
                    && gone.is_gone()
                {
                    let mut held: RemovalClaim = RemovalClaim {
                        claim,
                        slot: String::from(slot),
                    };
                    let _released = release_at_the_last_step(&mut held);
                    return Ok(TheClaimTheOrderTook::JustRemoved {
                        by,
                    });
                }
                return Ok(TheClaimTheOrderTook::Held(RemovalClaim {
                    claim,
                    slot: String::from(slot),
                }));
            }
            Ok(ClaimOutcome::Busy(owner)) => {
                let recorded_purpose: ClaimPurpose = match read_record(owner.path.as_path()) {
                    Ok(Some(record)) => match &record {
                        ClaimRecord::Released => continue,
                        ClaimRecord::Owned {
                            ..
                        } => claim_purpose_of(owner.path.as_path(), &record),
                    },
                    Ok(None) => continue,
                    Err(error) => {
                        return Err(RemovalStop::TheClaimCannotBeTaken {
                            slot: String::from(slot),
                            said: format!("{error}"),
                        });
                    }
                };
                let holder_purpose: ClaimPurpose = if matches!(
                    recorded_purpose,
                    ClaimPurpose::Removal | ClaimPurpose::ServiceRemoval
                ) {
                    recorded_purpose
                } else if let Some(by) = match &last_removal_holder {
                    Some((by, pid, path)) if *pid == owner.pid && *path == owner.path => Some(*by),
                    _other => None,
                } {
                    by
                } else {
                    return Err(RemovalStop::TheSlotIsClaimed {
                        slot: String::from(slot),
                        pid: owner.pid,
                        path: owner.path,
                        forced_act_since: owner.forced_act_since,
                        waited: None,
                    });
                };
                let Some(waiting) = wait else {
                    return Err(RemovalStop::TheSlotIsClaimed {
                        slot: String::from(slot),
                        pid: owner.pid,
                        path: owner.path,
                        forced_act_since: owner.forced_act_since,
                        waited: None,
                    });
                };
                last_removal_holder = Some((holder_purpose, owner.pid, owner.path.clone()));
                let blocked_by: String =
                    format!("{} (process {})", holder_purpose.holder_words(), owner.pid);
                if waiting.another_try(slot, blocked_by.as_str()) {
                    continue;
                }
                return Err(RemovalStop::TheSlotIsClaimed {
                    slot: String::from(slot),
                    pid: owner.pid,
                    path: owner.path,
                    forced_act_since: owner.forced_act_since,
                    waited: Some(waiting.span()),
                });
            }
            Err(error) => {
                return Err(RemovalStop::TheClaimCannotBeTaken {
                    slot: String::from(slot),
                    said: format!("{error}"),
                });
            }
        }
    }
}

/// What:
///  The two facts the forced removal's detached child needs about the claim this process holds:
///  the file it writes its own record over,
///  and the prefix it reads the generations under.
/// Why:
///  The child must name the very file the command holds,
///  because a claim is the newest generation and a child that wrote another name would leave the
///  command's own claim standing beside its own,
///  and it must read the generations to see whether another command took the slot after the fork.
impl RemovalClaim {
    /// The claim file this hold created.
    pub(crate) fn path(&self) -> &Path {
        return self.claim.path();
    }

    /// The prefix the claim's generations are named under,
    /// which the child needs to see whether another command took the slot.
    pub(crate) fn prefix(&self) -> std::ffi::OsString {
        return claim_prefix(self.slot.as_str());
    }
}

/// What:
///  Give the slot back as the order's last step,
///  and say what the release did.
/// Why:
///  The release comes after the plan is proved gone,
///  so no command sees a free slot whose removal's last witness still stands,
///  and a release that failed is reported rather than swallowed:
///  the claim then names this process,
///  and the claim's own rule stops counting it as alive when the process ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const end = releaseAtTheLastStep(claim);
/// ```
pub fn release_at_the_last_step(claim: &mut RemovalClaim) -> ClaimEnd {
    return match claim.claim.release() {
        Ok(()) => ClaimEnd::Released,
        Err(error) => ClaimEnd::RefusedToRelease {
            said: format!(
                "the claim on the slot {} could not be released ({error})",
                claim.slot
            ),
        },
    };
}

/// What:
///  Leave the claim to the forced removal's detached child that has taken it over,
///  without giving it back.
/// Why:
///  The child rewrote the claim file to name itself before it said which session it started,
///  so the claim already belongs to a process that goes on destroying;
///  a release here would put a released record over the child's own and let a second command destroy the same clone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// handTheClaimToTheChild(claim);
/// ```
pub(crate) fn hand_the_claim_to_the_child(claim: &mut RemovalClaim) {
    claim.claim.hand_over();
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "removal_slot_claim_tests.rs"]
mod tests;
