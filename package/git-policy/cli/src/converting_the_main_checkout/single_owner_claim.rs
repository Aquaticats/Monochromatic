//! What:
//!  The right of one running command to work on one item (a worktree being converted,
//! a checkout being migrated),
//! held
//!  as a numbered claim file that exactly one command creates and that names its owner by process birth.
//! Why:
//!  Two commands that both pass the preflight would both write the journal,
//! share a token on a resume and exchange the directories back,
//! so one command must own the item for as long as it works.
//! The claim is lock-free:
//! a claim file is
//!  made whole in a private temporary file and published with one exclusive `link` under the next generation number,
//! so the kernel lets exactly one command create generation `n + 1`;
//! no lock is held,
//! no command ever waits,
//! and a command
//!  that finds a live owner stops with the owner's process id.
//! The newest generation is the claim.
//! A newer generation
//!  replaces an older one only when the older one records a released claim or an owner whose process no longer exists
//!  with that birth (the PID alone is not trusted,
//! because it is reused),
//! so a killed command leaves nothing to clean up by hand:
//! the next command takes the next generation.
//! The newest generation file is never removed,
//! because removing it would let a command that read an older generation create the same number again;
//! a released claim is rewritten in place by renaming a one-line record over it.
//! Older generations are removed by the command that took the newer one.
//!  An owner in another PID namespace cannot be probed;
//! it counts as alive until its claim file is older than `FOREIGN_OWNER_PATIENCE`,
//! as every owner record of the wrapper does.
//!
//! Files beside this one,
//!  and why the claim is not one file:
//!  `single_owner_claim_record.rs` holds the text of one claim file,
//!  `single_owner_claim_files.rs` holds the numbered files a claim is kept in,
//!  and `single_owner_claim_liveness.rs` decides whether the owner a record names still runs.
//!  `rust/max-lines` splits the claim by role,
//!  and taking the claim,
//!  giving it back,
//!  and answering who owns an item are the role this file keeps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = await takeClaim({ directory, prefix }); // { held: claim } or { busy: { pid, path } }
//! // ... work on the item ...
//! await claim.release();
//! ```

/// Every generation of an item's claims,
///  the path of one,
///  and the three steps that publish,
///  read and release one.
use crate::converting_the_main_checkout::single_owner_claim_files::{
    generations,
    path_of,
    publish_new,
    read_record,
    read_record_snapshot,
    rewrite_as_owned,
    rewrite_as_released,
};
/// The note beside a claim:
///  a taker's two steps over it,
///  its purpose reader,
///  and its removal.
use crate::converting_the_main_checkout::single_owner_claim_purpose_note::{
    claim_purpose_of,
    ensure_purpose_note_after_claim,
    publish_purpose_note_before_claim,
    purpose_note_path,
    remove_purpose_note,
    write_purpose_note,
};
/// Whether the owner a claim names still runs,
///  and this process's own record.
use crate::converting_the_main_checkout::single_owner_claim_liveness::{
    forced_act_since_of,
    live_owner,
    own_record,
    own_record_of_a_forced_acts_child,
};
use crate::converting_the_main_checkout::single_owner_claim_record::{
    ClaimPurpose,
    ClaimRecord,
};
/// The text a claim this command plants is written as,
///  which only a control plants.
#[cfg(test)]
use crate::converting_the_main_checkout::single_owner_claim_record::encode;
/// The refusal a claim fails with,
///  which names the item and what was being done to it.
use crate::converting_the_main_checkout::subvolume_error::MigrateError;
/// The PID namespace a planted claim names,
///  which is this process's own.
#[cfg(test)]
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::process_numbers_in_other_containers::current_pid_namespace;
/// Borrowed file names,
///  which the prefix of a claim series is.
use std::ffi::OsStr;
/// The paths a claim is laid out as.
use std::path::{
    Path,
    PathBuf,
};

/// The most rounds one `take_claim` call makes.
/// Each round after the first follows the progress of another command (it created the generation this one wanted,
/// or a newer one),
/// so more rounds than this mean claimants keep arriving faster
///  than this command can look;
/// it then reports that instead of looping.
const MOST_ROUNDS: u32 = 64;

/// What:
///  A claim this process holds:
/// the right to work on one item.
/// Why:
///   Dropping it releases the claim,
/// so every way out of the command,
/// an early error included,
/// gives the item back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnerClaim = { path: string; generation: number; release(): Promise<void> };
/// ```
#[derive(Debug)]
pub struct OwnerClaim {
    /// The claim file this process created.
    path: PathBuf,
    /// The directory that holds the claim files of the item.
    directory: PathBuf,
    /// Whether the claim was released already.
    released: bool,
}

/// What:
///  The live owner that stopped a claim.
/// Why:
///   The refusal names the process and the file,
/// so the person can see which command runs and where its claim is,
/// and a claim a forced removal's child holds also says when that act began,
/// which is the wait a second command on the slot is asked to sit out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BusyOwner = { pid: number; path: string; forcedActSince?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BusyOwner {
    /// The owner's process id.
    pub pid: i64,
    /// The claim file that records the owner.
    pub path: PathBuf,
    /// What:
    ///  The moment the owner took the claim over as a forced removal's detached child,
    ///  and nothing when the owner is a command's own removal.
    /// Why:
    ///  The sentence a refused command prints must say that a forced act is in flight and since when,
    ///  and this is the one read that knows it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forcedActSince?: string;
    /// ```
    pub(crate) forced_act_since: Option<String>,
}

/// What:
///  How a claim attempt ended.
/// Why:
///   A busy item is a normal answer (the other command is working),
/// not a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClaimOutcome = { kind: 'held'; claim: OwnerClaim } | { kind: 'busy'; owner: BusyOwner };
/// ```
#[derive(Debug)]
pub enum ClaimOutcome {
    /// This process owns the item now.
    Held(OwnerClaim),
    /// A live process owns the item.
    Busy(BusyOwner),
}

/// What:
///  Take the claim on the item whose claim files are `<prefix>.<generation>` in `directory`,
/// or report the live owner.
/// Why:
///   See the module description.
/// The call never waits:
/// it reads the newest generation,
/// creates the next one exclusively,
///  confirms that no newer one appeared,
/// and removes the older ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = await takeClaim({ directory, prefix });
/// ```
pub fn take_claim(
    directory: &Path,
    prefix: &OsStr,
) -> Result<ClaimOutcome, MigrateError> {
    return take_claim_with_purpose_seamed(
        directory,
        prefix,
        ClaimPurpose::AnythingElse,
        &mut do_nothing,
        &mut do_nothing,
        &mut do_nothing,
    );
}

/// Take the claim with a purpose the note beside it names for a later reader.
pub(crate) fn take_claim_with_purpose(
    directory: &Path,
    prefix: &OsStr,
    purpose: ClaimPurpose,
) -> Result<ClaimOutcome, MigrateError> {
    return take_claim_with_purpose_seamed(
        directory,
        prefix,
        purpose,
        &mut do_nothing,
        &mut do_nothing,
        &mut do_nothing,
    );
}

/// What:
///  The call the claim takers make at a seam when no control wants one.
/// Why:
///  A control arms one seam or both to let another command act at that moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doNothing(): void {}
/// ```
fn do_nothing() {}

/// `take_claim` with a call between the listing of the generations and the creation of the next one,
/// where a control may let another command act.
pub fn take_claim_seamed(
    directory: &Path,
    prefix: &OsStr,
    after_listing: &mut dyn FnMut(),
) -> Result<ClaimOutcome, MigrateError> {
    return take_claim_with_purpose_seamed(
        directory,
        prefix,
        ClaimPurpose::AnythingElse,
        after_listing,
        &mut do_nothing,
        &mut do_nothing,
    );
}

/// What:
///  Take the claim with a purpose,
///  and with calls at two seams a control may hold open:
///  `after_listing` before the next generation is created,
///  `after_publishing_claim` after the claim file stands and before its note is written,
///  and `after_reading_newest` after the newest record was read and before its target generation is chosen.
/// Why:
///  A control enters the moment a taker's claim stands before its note,
///  through this seam rather than a pause,
///  so it can show what a waiting removal sees while another removal takes the claim,
///  and a control enters the moment a stale listing has read the newest record
///  so it can show two claimants meeting while the collection deletes the files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeClaimWithPurposeSeamed(directory, prefix, purpose, afterListing, afterPublishingClaim): ClaimOutcome;
/// ```
pub(crate) fn take_claim_with_purpose_seamed(
    directory: &Path,
    prefix: &OsStr,
    purpose: ClaimPurpose,
    after_listing: &mut dyn FnMut(),
    after_publishing_claim: &mut dyn FnMut(),
    after_reading_newest: &mut dyn FnMut(),
) -> Result<ClaimOutcome, MigrateError> {
    let record: ClaimRecord = own_record()?;
    for _round in 0..MOST_ROUNDS {
        let existing: Vec<u64> = generations(directory, prefix)?;
        after_listing();
        let mut snapshots: Vec<(u64, ClaimRecord, Vec<u8>)> = Vec::new();
        let mut vanished: bool = false;
        for generation in &existing {
            let snapshot_path: PathBuf = path_of(directory, prefix, *generation);
            match read_record_snapshot(snapshot_path.as_path())? {
                Some((found, bytes)) => snapshots.push((*generation, found, bytes)),
                None => {
                    vanished = true;
                    break;
                }
            }
        }
        if vanished {
            continue;
        }
        if !snapshots.is_empty() {
            after_reading_newest();
        }
        let target: u64 = match snapshots.last() {
            None => 1,
            Some((newest, found, _bytes)) => {
                let newest_path: PathBuf = path_of(directory, prefix, *newest);
                if let Some(pid) = live_owner(found, newest_path.as_path())? {
                    return Ok(ClaimOutcome::Busy(BusyOwner {
                        pid,
                        forced_act_since: forced_act_since_of(found).map(String::from),
                        path: newest_path,
                    }));
                }
                newest + 1
            }
        };
        let path: PathBuf = path_of(directory, prefix, target);
        let note_created: bool =
            publish_purpose_note_before_claim(directory, path.as_path(), &record, purpose)?;
        match publish_new(directory, path.as_path(), &record) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                if note_created {
                    let _note: std::io::Result<()> = remove_purpose_note(path.as_path());
                }
                return Err(MigrateError::io("create the claim", path.as_path(), &error));
            }
        }
        after_publishing_claim();
        if let Err(error) =
            ensure_purpose_note_after_claim(directory, path.as_path(), &record, purpose)
        {
            let _withdrawn: std::io::Result<()> = std::fs::remove_file(&path);
            return Err(error);
        }
        // What: the generations and the old files read after this one published.
        // Why:  a collection may have deleted the files this listing read
        //  and a new claimant may have republished the same generation number,
        //  or a newer generation may have appeared; either way this claim lost.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const current = generations(directory, prefix);
        // if (!current.includes(target) || currentChanged(existing, snapshots) || current.at(-1) > target) withdraw();
        // ```
        let current: Vec<u64> = generations(directory, prefix)?;
        let target_present: bool = current.contains(&target);
        let unexpected: bool = current
            .iter()
            .any(|generation| return *generation != target && !existing.contains(generation));
        let mut existing_changed: bool = false;
        for (generation, _found, bytes) in &snapshots {
            let snapshot_path: PathBuf = path_of(directory, prefix, *generation);
            match read_record_snapshot(snapshot_path.as_path())? {
                Some((_record_now, now_bytes)) if now_bytes == *bytes => {}
                _ => {
                    existing_changed = true;
                    break;
                }
            }
        }
        if !target_present
            || unexpected
            || existing_changed
            || current.last().is_some_and(|newest| return *newest > target)
        {
            let _withdrawn: std::io::Result<()> = std::fs::remove_file(&path);
            let _note: std::io::Result<()> = remove_purpose_note(path.as_path());
            continue;
        }
        for older in &existing {
            if *older < target {
                let older_path: PathBuf = path_of(directory, prefix, *older);
                let _removed: std::io::Result<()> = std::fs::remove_file(older_path.as_path());
                let _note: std::io::Result<()> = remove_purpose_note(older_path.as_path());
            }
        }
        return Ok(ClaimOutcome::Held(OwnerClaim {
            path,
            directory: directory.to_path_buf(),
            released: false,
        }));
    }
    return Err(MigrateError::Journal(format!(
        "other commands kept taking the claim in {} while this one looked; nothing was changed, run the command again",
        directory.display()
    )));
}

/// What:
///  The live owner of the item whose claim files are `<prefix>.<generation>` in `directory`,
/// if any;
/// nothing is created.
/// Why:
///   A command that works on a different item inside the same checkout (a migration of the checkout,
/// a conversion of a worktree in it) must not start while the other runs,
/// and reading the claim is enough to know.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const owner = await liveOwnerOf({ directory, prefix }); // undefined when nobody owns the item
/// ```
pub fn live_owner_of(
    directory: &Path,
    prefix: &OsStr,
) -> Result<Option<BusyOwner>, MigrateError> {
    if !directory.is_dir() {
        return Ok(None);
    }
    let existing: Vec<u64> = generations(directory, prefix)?;
    let Some(newest) = existing.last() else {
        return Ok(None);
    };
    return live_owner_at_generation(directory, prefix, *newest);
}

/// A caller that already listed the directory can pass its newest observed generation.
/// Use exactly the same read and process identity check as `live_owner_of`.
/// This observation gives no authority to take or release a claim.
pub(crate) fn live_owner_at_generation(
    directory: &Path,
    prefix: &OsStr,
    generation: u64,
) -> Result<Option<BusyOwner>, MigrateError> {
    let path: PathBuf = path_of(directory, prefix, generation);
    let Some(found) = read_record(path.as_path())? else {
        return Ok(None);
    };
    return match live_owner(&found, path.as_path())? {
        Some(pid) => Ok(Some(BusyOwner {
            pid,
            path,
            forced_act_since: forced_act_since_of(&found).map(String::from),
        })),
        None => Ok(None),
    };
}

impl OwnerClaim {
    /// The claim file this hold created,
    /// which a caller names in a line about the item's owner.
    pub(crate) fn path(&self) -> &Path {
        return self.path.as_path();
    }

    /// What:
    ///  Give the item back as if it had been released,
    ///  without rewriting the claim file.
    /// Why:
    ///  A forced removal's detached child takes this claim over by rewriting that file to name itself,
    ///  so this process must not write a released record over the child's own:
    ///  the claim now belongs to a process that goes on working.
    ///  The file already says what is true,
    ///  and the child ends the claim it holds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// claim.handOver();   // the file already names the child; drop must not rewrite it
    /// ```
    pub(crate) fn hand_over(&mut self) {
        self.released = true;
    }

    /// Give the item back:
    /// the claim file is rewritten,
    /// atomically,
    /// as a released claim,
    /// so the next command takes the next generation without judging a process.
    pub fn release(&mut self) -> Result<(), MigrateError> {
        if self.released {
            return Ok(());
        }
        let written: std::io::Result<()> =
            rewrite_as_released(self.directory.as_path(), self.path.as_path());
        self.released = true;
        return match written {
            Ok(()) => Ok(()),
            Err(error) => Err(MigrateError::io(
                "release the claim",
                self.path.as_path(),
                &error,
            )),
        };
    }
}

impl Drop for OwnerClaim {
    fn drop(&mut self) {
        // A release that failed leaves a claim that names this process; it stops counting as alive when the process ends.
        let _released: Result<(), MigrateError> = self.release();
    }
}

/// What:
///  Take one claim over from the process that holds it,
///  for a forced removal's detached child,
///  or refuse when the claim has already gone to another command.
/// Why:
///  The command that forked the child ends before the act does,
///  so a claim that named it would say the slot is free while the child still destroys;
///  and the child may take the claim only where the file the command held is still the newest generation,
///  because a newer one means another command took the slot after the fork and two writers must never both go on.
///  The moment the child writes is the one a second command's refusal names.
///
/// # Errors
/// A claim that is no longer the newest generation,
/// a claim file that cannot be read or rewritten,
/// or this process's own identity that cannot be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// takeClaimOver(directory, prefix, held, moment);   // throws when another command took the slot
/// ```
pub(crate) fn take_claim_over(
    directory: &Path,
    prefix: &OsStr,
    held: &Path,
    moment: &str,
) -> Result<(), MigrateError> {
    let prior_purpose: ClaimPurpose = match read_record(held) {
        Ok(Some(record)) => claim_purpose_of(held, &record),
        _other => ClaimPurpose::AnythingElse,
    };
    let record: ClaimRecord = own_record_of_a_forced_acts_child(moment)?;
    // What: the generations the folder holds now, which decide whether this claim is still the one.
    // Why:  the file the command handed over names the newest generation at the fork, and a newer one
    //  is another command's claim on the same slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const existing = generations(directory, prefix);
    // ```
    let existing: Vec<u64> = generations(directory, prefix)?;
    let Some(newest) = existing.last() else {
        return Err(MigrateError::Journal(format!(
            "no claim on this slot stands in {} any more, so another command gave it back and the forced act does not go on",
            directory.display()
        )));
    };
    if path_of(directory, prefix, *newest) != held {
        return Err(MigrateError::Journal(format!(
            "another command took the claim on this slot after the fork, so the forced act does not go on; its claim is {}",
            path_of(directory, prefix, *newest).display()
        )));
    }
    // What: the record written over the one the command held, which names this child from now on.
    // Why:  a rename puts the whole owner where the old one stood, so a second command reads one
    //  owner and never a half-written claim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rewriteAsOwned(directory, held, record);
    // ```
    if let Err(error) = rewrite_as_owned(directory, held, &record) {
        return Err(MigrateError::io("take the claim over", held, &error));
    }
    if let Err(error) = write_purpose_note(directory, held, &record, prior_purpose) {
        return Err(MigrateError::io(
            "write the claim's purpose note",
            purpose_note_path(held).as_path(),
            &error,
        ));
    }
    // What: the generations read once more, because a command that judged the command gone may have
    //       published a newer one while this record was written.
    // Why:  a newer generation means this child lost the slot and must not act;
    //  the record it wrote names a generation nothing reads as the newest, which the next claim
    //  removes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const after = generations(directory, prefix);
    // if (after.last() !== newest) throw new Error('lost the slot');
    // ```
    let after: Vec<u64> = generations(directory, prefix)?;
    if after.last() != Some(newest) {
        return Err(MigrateError::Journal(format!(
            "another command took the claim on this slot while the forced act took it over, so the forced act does not go on; its claim is {}",
            match after.last() {
                Some(number) => path_of(directory, prefix, *number).display().to_string(),
                None => String::from("gone"),
            }
        )));
    }
    return Ok(());
}

/// Plant a claim file as another process would have left it.
#[cfg(test)]
pub(crate) fn plant_claim_for_tests(
    directory: &Path,
    prefix: &OsStr,
    generation: u64,
    pid: i64,
    birth: &str,
) {
    let record: ClaimRecord = ClaimRecord::Owned {
        pid,
        birth: birth.to_string(),
        namespace: current_pid_namespace(),
        forced_act_since: None,
    };
    std::fs::write(path_of(directory, prefix, generation), encode(&record)).expect("planted claim");
}

/// A process id that names no process:
/// the first number the kernel never hands out.
#[cfg(test)]
pub(crate) fn unused_pid_for_tests() -> i64 {
    let text: String = std::fs::read_to_string("/proc/sys/kernel/pid_max").expect("pid_max");
    return text.trim().parse().expect("a number");
}

/// The claim controls stay out of the release executable.
#[cfg(test)]
#[path = "single_owner_claim_tests.rs"]
mod tests;
