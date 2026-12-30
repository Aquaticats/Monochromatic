//! What:
//!  The removals themselves,
//!  run in the order `settling_steps` states and proved gone one by one.
//! Why:
//!  The command removes evidence,
//!  so every step's answer is checked:
//!  a name removed is read again and a name that still answers stops the run
//!  (`doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  "The settling command",
//!  "What it removes").
//!  The registration goes through step 10's own recipe rather than a second removal of the same eight names,
//!  and the lock is written again with this add's sentence before it,
//!  because the command holds the slot and has proved the registration
//!  (the decision of 2026-11-22,
//! and the lock design's S2).
//!  The one act on the pool,
//!  ending the add's origin snapshot,
//!  is a trait defined here and kept by the commit service's own pool code.
//!  A person's own lock refuses:
//!  `git worktree unlock` is the way forward and no command removes words it did not write.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const gone = makeTheRemovals(to, steps, claim);
//! ```

use crate::converting_the_main_checkout::single_owner_claim::OwnerClaim;
/// Import the name of one slot's attempt record.
/// What:
///  `attempt_name` builds the file name of a slot's note about what its try or asking command came to.
/// Why:
///  A rollback or a removal takes that note with the binding,
///  so no note of an ended add outlives every record of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { attemptName } from './unfinished-add-record-names';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_record_names::attempt_name;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::lock_words::{
    LockStanding,
    lock_file_bytes,
    lock_standing_of,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    claim_prefix,
    clone_inventory_name,
    home_folder,
    origin_inventory_name,
    plans_folder,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_recipe::{
    NoSeams,
    clear_registration,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_removals::ToClear;
// The record as the file holds it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { BindingRecord } from './binding-record';
// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
// The commit service's own answer to "is this worktree gone".
//
// In TS you'd write (pseudocode):
// ```ts
// import { theWorktreeIsGone } from './whether-the-recorded-worktree-is-gone';
// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::whether_the_recorded_worktree_is_gone::the_worktree_is_gone;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_refusal::SettlingStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_steps::SettlingStep;
use std::ffi::{
    OsStr,
    OsString,
};
use std::io::Write as _;
use std::path::{
    Path,
    PathBuf,
};

/// The lock file's name inside a registration.
const LOCK_NAME: &str = "locked";

/// What:
///     A `trait` is an interface:
///     a list of methods a type promises to have.
///     This one has one method,
///     which destroys the origin snapshot a record names.
///     `&BindingRecord` lends the record,
///     and `Result<(), String>` is nothing or the words of why not.
/// Why:
///     The release path asks the commit service's own pool code,
///     and a control answers without a pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheAddsOriginSnapshot { destroy(record: BindingRecord): void /* throws */ }
/// ```
pub(crate) trait TheAddsOriginSnapshot {
    /// Destroy the origin snapshot the record names,
    /// or say why it stays.
    fn destroy(
        &self,
        record: &BindingRecord,
    ) -> Result<(), String>;
}

/// What:
///  The names one run removes,
///  each a literal path below a folder the caller holds.
/// Why:
///  The runner takes no path from a record that a slot name did not build,
///  and the tests read the same names the run uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RemovalsToMake = { commonDir; slot; slotPath; registration; registrationName; cloneGuid; nonce };
/// ```
pub struct RemovalsToMake<'a> {
    /// The Git common directory.
    pub common_dir: &'a Path,
    /// The slot's own name,
    /// which the three record names are built from.
    pub slot: &'a str,
    /// The slot's path.
    pub slot_path: &'a Path,
    /// The registration the record names,
    /// whose own name is what the recipe removes.
    pub registration: &'a Path,
    /// The nonce the lock's sentence is recomputed from.
    pub nonce: &'a RequestNonce,
    /// The clone's GUID,
    /// whose name the plan is filed under.
    pub clone_guid: crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid,
    /// The record that names the origin snapshot.
    pub(crate) binding: &'a BindingRecord,
    /// What destroys that snapshot.
    /// `&dyn Trait` is "any value that keeps the trait's promise,
    /// borrowed" (TS:
    /// the interface type).
    pub(crate) origin: &'a dyn TheAddsOriginSnapshot,
}

/// What:
///  What one run removed,
///  in the order it removed it.
/// Why:
///  A person reads which records went,
///  and a control asserts the order without listing three folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RemovalsGone = { steps; files; lockWritten; registrationRemoved };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RemovalsGone {
    /// The steps this run made,
    /// in order,
    /// with the steps a run had nothing to do left out.
    pub steps: Vec<SettlingStep>,
    /// The files this run removed,
    /// in order.
    pub files: Vec<String>,
    /// Whether the lost lock was written again.
    pub lock_written: bool,
    /// Whether the registration's own names went.
    pub registration_removed: bool,
    /// Whether a plan went.
    pub plan_removed: bool,
    /// Whether the plan folder went with it.
    pub plan_folder_removed: bool,
}

/// What:
///  The registration's name below Git's `worktrees` folder.
/// Why:
///  The recipe works from names below held descriptors,
///  so the registration's last component is what it removes.
///
/// # Throws
/// A registration path with no last component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = registrationNameOf(path);
/// ```
pub fn the_registration_name(registration: &Path) -> Result<OsString, SettlingStop> {
    return match registration.file_name() {
        Some(name) => Ok(OsStr::to_os_string(name)),
        None => Err(SettlingStop::TheRecipeStopped {
            said: format!(
                "the registration {} names no folder below Git's `worktrees`",
                registration.display()
            ),
        }),
    };
}

/// What:
///  The registration's lock written again,
///  which one truncating write of the sentence makes whole.
/// Why:
///  A name that is gone is the installer's case and a name that is a proper
///  prefix is the killed write the next run completes,
///  and both end in the same one write.
///  Anything else is a person's own lock and refuses.
///
/// # Throws
/// A lock that is not this add's,
/// or the file that could not be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const written = writeTheLostLock(registration, nonce);
/// ```
fn write_the_lost_lock(
    registration: &Path,
    nonce: &RequestNonce,
) -> Result<bool, SettlingStop> {
    let path: PathBuf = registration.join(LOCK_NAME);
    let bytes: Vec<u8> = match std::fs::read(path.as_path()) {
        // A lock that is not there is the one this command writes again; every other state is read below.
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return write_the_lock_sentence(path.as_path(), nonce);
        }
        Ok(found) => found,
        Err(error) => {
            return Err(SettlingStop::TheRecipeStopped {
                said: format!(
                    "the registration's lock {} could not be read ({error})",
                    path.display()
                ),
            });
        }
    };
    match lock_standing_of(bytes.as_slice(), nonce) {
        LockStanding::Verified => return Ok(false),
        // A proper prefix of this add's sentence is a killed write, which the next run completes (the lock design's
        // S2), and it is the only short form this command writes over.
        LockStanding::CutShort {
            ..
        } => return write_the_lock_sentence(path.as_path(), nonce),
        // Anything else is a person's own words, the reasonless lock Git's `worktree lock` leaves included, and a
        // removal refuses it until `git worktree unlock` (the lock design's S3).
        LockStanding::Foreign => {
            return Err(SettlingStop::TheLockIsNotThisAdds {
                path,
            });
        }
    }
}

/// What:
///  The whole sentence written over the lock's name in one truncating write.
/// Why:
///  A staging rename would leave the registration unprotected,
///  and the command holds the slot and has proved the registration,
///  so one write is what both the lost lock and a cut-short one need.
///
/// # Throws
/// The file that could not be written or synced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeTheLockSentence(path, nonce);
/// ```
fn write_the_lock_sentence(
    path: &Path,
    nonce: &RequestNonce,
) -> Result<bool, SettlingStop> {
    let mut file: std::fs::File = match std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)
    {
        Ok(file) => file,
        Err(error) => {
            return Err(SettlingStop::TheRecipeStopped {
                said: format!("the lock {} could not be written ({error})", path.display()),
            });
        }
    };
    if let Err(error) = file.write_all(lock_file_bytes(nonce).as_slice()) {
        return Err(SettlingStop::TheRecipeStopped {
            said: format!("the lock {} could not be written ({error})", path.display()),
        });
    }
    if let Err(error) = file.sync_all() {
        return Err(SettlingStop::TheRecipeStopped {
            said: format!("the lock {} could not be synced ({error})", path.display()),
        });
    }
    return Ok(true);
}

/// What:
///  The recipe's eight removals over the registration this record names.
/// Why:
///  Step 10's own order is the only one whose every kill leaves a row the finder still recognises,
///  so a second copy here would be a second grammar.
///
/// # Throws
/// The refusal the recipe printed,
/// or a folder that cannot be opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// clearTheRegistration(to);
/// ```
fn clear_the_registration(to: &RemovalsToMake<'_>) -> Result<(), SettlingStop> {
    let registration_name: OsString = the_registration_name(to.registration)?;
    let slot_parent_path: PathBuf = match to.slot_path.parent() {
        Some(parent) => parent.to_path_buf(),
        None => {
            return Err(SettlingStop::TheRecipeStopped {
                said: format!("the slot {} names no parent folder", to.slot_path.display()),
            });
        }
    };
    let worktrees_parent_path: PathBuf = to.common_dir.join("worktrees");
    let slot_parent: std::fs::File = match crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root(
        slot_parent_path.as_path(),
    ) {
        Ok(folder) => folder,
        Err(error) => {
            return Err(SettlingStop::TheRecipeStopped {
                said: format!(
                    "the folder {} cannot be opened ({error})",
                    slot_parent_path.display()
                ),
            });
        }
    };
    let worktrees_parent: std::fs::File = match crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root(
        worktrees_parent_path.as_path(),
    ) {
        Ok(folder) => folder,
        Err(error) => {
            return Err(SettlingStop::TheRecipeStopped {
                said: format!(
                    "the folder {} cannot be opened ({error})",
                    worktrees_parent_path.display()
                ),
            });
        }
    };
    let slot_pointer_name: &OsStr = match to.slot_path.file_name() {
        Some(name) => name,
        None => {
            return Err(SettlingStop::TheRecipeStopped {
                said: String::from("the slot names no folder"),
            });
        }
    };
    let to_clear: ToClear<'_> = ToClear {
        slot_parent: &slot_parent,
        slot_pointer_name,
        slot: to.slot_path,
        worktrees_parent: &worktrees_parent,
        registration_name: registration_name.as_os_str(),
        registration: to.registration,
    };
    return match clear_registration(&to_clear, &mut NoSeams) {
        Ok(()) => Ok(()),
        Err(refusal) => Err(SettlingStop::TheRecipeStopped {
            said: refusal.message(),
        }),
    };
}

/// What:
///  One file removed and proved gone.
/// Why:
///  A removal that answered and left the name behind would let the run release
///  the claim over a record a later reader still finds.
///
/// # Throws
/// The file that could not be removed or that still answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// removeAndProve(path);
/// ```
fn remove_and_prove(path: &Path) -> Result<(), SettlingStop> {
    match std::fs::remove_file(path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(SettlingStop::TheRecordCouldNotGo {
                path: path.to_path_buf(),
                said: error.to_string(),
            });
        }
    }
    return match std::fs::symlink_metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(SettlingStop::TheRecordCouldNotGo {
            path: path.to_path_buf(),
            said: error.to_string(),
        }),
        Ok(_) => Err(SettlingStop::TheRecordCouldNotGo {
            path: path.to_path_buf(),
            said: String::from("the name still answers after its removal"),
        }),
    };
}

/// What:
///  The whole order run,
///  the claim released last.
/// Why:
///  The claim is what keeps a second command out of the slot while the records go,
///  so it is released only after the last record is proved gone.
///
/// # Throws
/// The first step that refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gone = makeTheRemovals(to, steps, claim);
/// ```
pub fn make_the_removals(
    to: &RemovalsToMake<'_>,
    steps: &[SettlingStep],
    claim: &mut OwnerClaim,
) -> Result<RemovalsGone, SettlingStop> {
    let home: PathBuf = home_folder(to.common_dir);
    let mut gone: RemovalsGone = RemovalsGone {
        steps: Vec::new(),
        files: Vec::new(),
        lock_written: false,
        registration_removed: false,
        plan_removed: false,
        plan_folder_removed: false,
    };
    for step in steps {
        match step {
            SettlingStep::TheLostLock => {
                gone.lock_written = write_the_lost_lock(to.registration, to.nonce)?;
            }
            SettlingStep::TheRegistrationRecipe => {
                clear_the_registration(to)?;
                gone.registration_removed = true;
            }
            SettlingStep::ThePlan => {
                let path: PathBuf = plans_folder(to.common_dir).join(to.clone_guid.file_name());
                remove_and_prove(path.as_path())?;
                gone.plan_removed = true;
                gone.files.push(to.clone_guid.file_name());
                if std::fs::remove_dir(plans_folder(to.common_dir).as_path()).is_ok() {
                    gone.plan_folder_removed = true;
                }
            }
            SettlingStep::TheOriginInventory
            | SettlingStep::TheCloneInventory
            | SettlingStep::TheBinding => {
                let name: String = match step {
                    SettlingStep::TheOriginInventory => origin_inventory_name(to.slot),
                    SettlingStep::TheCloneInventory => clone_inventory_name(to.slot),
                    _ => binding_name(to.slot),
                };
                remove_and_prove(home.join(name.as_str()).as_path())?;
                if matches!(step, SettlingStep::TheBinding) {
                    crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::remove_lists_for_slot(home.as_path(), to.slot);
                }
                gone.files.push(name);
                // What: `matches!` answers whether this is the binding step.
                // Why:  the attempt note stands beside the binding and goes with it,
                //  after the binding is proved gone and before the claim is released.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (step === 'the-binding') { remove(join(home, attemptName(slot))); }
                // ```
                if matches!(step, SettlingStep::TheBinding) {
                    remove_and_prove(home.join(attempt_name(to.slot)).as_path())?;
                }
            }
            SettlingStep::TheOriginSnapshot => {
                // The commit service's question, asked at the moment of the destroy.
                if !the_worktree_is_gone(to.binding) {
                    return Err(SettlingStop::TheOriginSnapshotStays {
                        snapshot: to.binding.origin_snapshot.clone(),
                        said: String::from("the slot folder or its registration stands again"),
                    });
                }
                if let Err(said) = to.origin.destroy(to.binding) {
                    return Err(SettlingStop::TheOriginSnapshotStays {
                        snapshot: to.binding.origin_snapshot.clone(),
                        said,
                    });
                }
            }
            SettlingStep::TheSlotPointer => {
                // The read of the slot proved this file names the recorded registration.
                remove_and_prove(to.slot_path.join(".git").as_path())?;
            }
            SettlingStep::TheClaim => {
                if let Err(error) = claim.release() {
                    return Err(SettlingStop::TheClaimCannotBeReleased {
                        slot: String::from(to.slot),
                        said: format!("{error:?}"),
                    });
                }
            }
        }
        gone.steps.push(*step);
    }
    return Ok(gone);
}

/// What:
///  The claim's own prefix,
///  which the caller takes the slot's claim with.
/// Why:
///  The command and the add must name one claim,
///  or two commands could work on one slot at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// takeClaim(home, claimPrefix(slot));
/// ```
pub fn the_claim_prefix(slot: &str) -> OsString {
    return claim_prefix(slot);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "settling_removals_tests.rs"]
mod tests;
