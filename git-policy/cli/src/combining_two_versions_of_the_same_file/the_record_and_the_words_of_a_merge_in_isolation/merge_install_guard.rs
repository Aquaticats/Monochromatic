//! What:
//!  The one mark of a merge installing in a worktree:
//!  the file a merge holds from before it writes its record until its checkout update is whole,
//!  and the clearing of a mark a killed merge left;
//!  the bounded wait a second merge makes for it is `merge_install_guard_waiting.rs`.
//! Why:
//!  Two merges in one worktree each move the index with `git merge --ff-only`,
//!  and two such updates at once can leave the index holding one merge's tree while `HEAD` names the other's
//!  (issue 6983).
//!  A lock is the smallest answer for the one step that cannot be shared,
//!  so it covers one worktree's install and nothing else,
//!  and it is taken with `O_EXCL`,
//!  which is atomic on every filesystem this program runs on.
//!  Its owner is the same owner record a merge's intent record carries,
//!  so recovery's own liveness rule tells a mark whose merge died from one whose merge still runs;
//!  a dead owner's mark is cleared by the next command,
//!  and a merge that still meets a live mark at its bound saves itself on a side ref
//!  (`SPEC.md`,
//!  "Merges and commits never fail").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const guard = await takeInstallGuard({ gitDir, owner }); // O_EXCL of <gitDir>/<merge folder>/.installing
//! ```

/// Diagnostics for the log.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The intent record's directory,
/// which holds the mark beside the records it belongs to.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::intent_directory;
/// Whether the owner record of a mark still names a live process,
/// by the same rule recovery applies to a merge record.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal_owner_liveness::owner_liveness_of;
/// Exclusive,
/// synced,
/// private files and directories.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::{
    rename_noreplace,
    write_private_file_unsynced,
};
/// The fail-closed recovery failure.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::{
    RecoveryError,
    io_failure,
};
/// The plain-file reader,
/// so a named pipe at the mark's name cannot hold a command.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
/// The owner of one merge,
/// its record text,
/// and the liveness rule that decides whether a later command may touch its work.
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    OwnerLiveness,
    TransactionOwner,
    current_transaction_owner,
    encode_transaction_owner,
    parse_transaction_owner,
};
/// A fresh transaction identifier and an ISO 8601 time for a settle's mark.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
/// `Path` and `PathBuf` are borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};
/// Time spans and the wall clock.
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// The name of the file inside the intent directory that says a merge is installing here.
///  It does not end in `.json`,
/// so no reader of records takes it for one.
pub(crate) const INSTALL_GUARD_FILE_NAME: &str = ".installing";

/// How many times a take tries after it found a mark whose owner is gone and removed it.
const TAKE_ATTEMPTS: usize = 8;

/// The start of the private name a mark is set aside under while a clearer reads it.
const CLEARING_PREFIX: &str = ".installing-clearing";

/// Makes two names set aside by one process differ.
static CLEARING_COUNT: AtomicU64 = AtomicU64::new(0);

/// A private name in the mark's folder that no other call uses,
/// ending in no `.json` so no reader of records takes it for one.
fn aside_name(path: &Path) -> PathBuf {
    let count: u64 = CLEARING_COUNT.fetch_add(1, Ordering::Relaxed);
    let nanos: u128 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    return path.with_file_name(format!(
        "{CLEARING_PREFIX}-{}-{count}-{nanos:x}",
        std::process::id()
    ));
}

/// The path of a worktree's install mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(intentDirectory(gitDir), '.installing')
/// ```
pub(crate) fn install_guard_path(git_dir: &Path) -> PathBuf {
    return intent_directory(git_dir).join(INSTALL_GUARD_FILE_NAME);
}

/// What:
///  The mark of the install this command holds,
/// which goes when the command's install ends,
/// however it ends.
/// Why:
///   A drop runs on every return and on an unwound panic,
/// so a failure of the install does not leave the worktree's mark behind;
///  a process killed outright is the one case drop cannot cover,
/// and its owner is provably gone then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class InstallGuard { dispose() { removeSync(this.path, { force: true }); } }
/// ```
#[derive(Debug)]
pub(crate) struct InstallGuard {
    /// The file this command created.
    path: PathBuf,
    /// The record the mark names,
    /// so a drop removes the mark only while it still names this command.
    owner: TransactionOwner,
}

impl Drop for InstallGuard {
    /// Remove the mark this command created,
    /// by the same judged removal a dead mark takes,
    /// so a mark another command placed at the path is never removed.
    fn drop(&mut self) {
        match remove_the_mark_at(self.path.as_path(), &self.owner) {
            Ok(()) => {}
            Err(error) => debug(
                "mergeInstallGuard",
                format!(
                    "the install mark {} could not be removed: {}",
                    self.path.display(),
                    error.0
                )
                .as_str(),
            ),
        }
    }
}

/// What a take came of.
///  A caller must tell "the install is mine" from "another merge holds it":
/// the first goes on,
/// and the second saves its merge beside the checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeOutcome = { took: InstallGuard } | { heldBy: number };
/// ```
pub(crate) enum TakeOutcome {
    /// This command holds the mark.
    Took(InstallGuard),
    /// Another merge holds it,
    /// and its owner is alive.
    HeldBy(i64),
}

/// What a wait for the worktree's mark came of.
///  A wait that ended with the mark gone is not the same as one that ended at its ceiling:
/// the first means another merge installed,
/// so this round is computed again on the branch it left,
/// and the second means this merge saves itself for the next command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GuardWait = 'free' | { releasedAfterMs: number } | { stillHeldAfterMs: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GuardWait {
    /// No merge was installing here.
    Free,
    /// Another merge installed and released the worktree.
    Released(
        /// How long the wait lasted.
        Duration,
    ),
    /// A merge still held the worktree at the ceiling.
    StillHeld(
        /// How long the wait lasted.
        Duration,
    ),
}

/// What:
///  The owner the worktree's mark names,
///  or nothing when no merge is installing here.
/// Why:
///   The reading is the take's and the wait's;
/// both tell a live merge from a dead one by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function installGuardHolder(gitDir): Promise<TransactionOwner | undefined>;
/// ```
pub(crate) fn install_guard_holder(
    git_dir: &Path
) -> Result<Option<TransactionOwner>, RecoveryError> {
    let path: PathBuf = install_guard_path(git_dir);
    let bytes: Vec<u8> = match read_plain_file(path.as_path(), SMALL_FILE_LIMIT) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(io_failure("reading", path.as_path(), &error)),
    };
    return match parse_transaction_owner(bytes.as_slice()) {
        Some(owner) => Ok(Some(owner)),
        None => Err(RecoveryError(format!(
            "The mark of an installing merge {} is malformed. It was left in place; if no merge is running in this worktree, \
             remove it and run the command again.",
            path.display()
        ))),
    };
}

/// What:
///  Take the worktree's install mark for a settle,
///  or nothing when a command that still runs holds it.
/// Why:
///  A held mark means another command is writing this checkout,
///  a merge or a settle,
///  and it settles what it claimed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theMarkForASettle(gitDir: string): InstallGuard | undefined;
/// ```
pub(crate) fn the_mark_for_a_settle(git_dir: &Path) -> Result<Option<InstallGuard>, RecoveryError> {
    let transaction_id: String = match random_uuid() {
        Ok(id) => id,
        Err(error) => return Err(RecoveryError(error.0)),
    };
    let owner: TransactionOwner =
        match current_transaction_owner(transaction_id.as_str(), now_iso().as_str()) {
            Ok(found) => found,
            Err(error) => return Err(RecoveryError(error.to_string())),
        };
    return Ok(match take_install_guard(git_dir, &owner)? {
        TakeOutcome::Took(guard) => Some(guard),
        TakeOutcome::HeldBy(holder_pid) => {
            debug(
                "recoverInterruptedMerges",
                format!(
                    "process {holder_pid} holds the install mark, so no record is settled here"
                )
                .as_str(),
            );
            None
        }
    });
}

/// What:
///  Whether the owner of the worktree's mark is alive,
/// as recovery decides it for a record.
/// Why:
///   One rule for both:
/// a mark whose owner runs is never touched,
/// and one whose owner is gone is cleared by the next command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ownerLivenessOf(owner, installGuardPath(gitDir))
/// ```
fn owner_liveness(
    owner: &TransactionOwner,
    git_dir: &Path,
) -> Result<OwnerLiveness, RecoveryError> {
    let path: PathBuf = install_guard_path(git_dir);
    return owner_liveness_of(owner, path.as_path());
}

/// What:
///  Take the worktree's mark for this command,
/// waiting for nothing.
/// Why:
///  The install's own entry point takes the mark where it decides to write,
/// so a command that arrives while another merge installs never begins a second install;
/// it reads what the mark says and saves its merge beside the checkout.
///  The mark is published whole without a sync:
///  a process killed before it is published leaves no mark,
///  a power loss loses a mark whose merge is gone too,
///  and a mark that survives a kill names a dead owner the next command clears.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const taken = await takeInstallGuard({ gitDir, owner });
/// ```
pub(crate) fn take_install_guard(
    git_dir: &Path,
    owner: &TransactionOwner,
) -> Result<TakeOutcome, RecoveryError> {
    let directory: PathBuf = intent_directory(git_dir);
    if let Err(error) = create_private_directory(directory.as_path())
        && error.kind() != std::io::ErrorKind::AlreadyExists
    {
        return Err(io_failure("creating", directory.as_path(), &error));
    }
    let path: PathBuf = install_guard_path(git_dir);
    for _attempt in 0..TAKE_ATTEMPTS {
        match write_private_file_unsynced(
            path.as_path(),
            encode_transaction_owner(owner).as_bytes(),
        ) {
            Ok(()) => {
                return Ok(TakeOutcome::Took(InstallGuard {
                    path,
                    owner: owner.clone(),
                }));
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(io_failure("writing", path.as_path(), &error)),
        }
        let Some(holder) = install_guard_holder(git_dir)? else {
            continue;
        };
        match owner_liveness(&holder, git_dir)? {
            OwnerLiveness::Alive => return Ok(TakeOutcome::HeldBy(holder.owner_pid)),
            // A mark a killed merge left holds nothing: the merge that wrote it is found by its own record, and
            //  recovery settles that; the mark is only the name of an install that nothing runs any more.
            OwnerLiveness::Dead => clear_install_guard(git_dir, &holder)?,
        }
    }
    return Err(RecoveryError(format!(
        "the mark of an installing merge {} could not be taken: another merge's mark stayed there through {TAKE_ATTEMPTS} looks",
        path.display()
    )));
}

/// What:
///  The process number a live install mark names,
///  or nothing when no mark stands.
/// Why:
///   A waiter that ends at its ceiling names the process that still holds the mark,
///  which may differ from the one it first saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pid = installGuardHolderPid(gitDir);
/// ```
pub(crate) fn install_guard_holder_pid(git_dir: &Path) -> Option<i64> {
    return install_guard_holder(git_dir).ok().flatten().map(owner_pid);
}

/// The process number an owner record names,
/// for a reader that maps records to the process that holds them.
fn owner_pid(owner: TransactionOwner) -> i64 {
    return owner.owner_pid;
}

/// What:
///  Whether a mark stands whose owner is gone.
/// Why:
///  A merge killed between taking the mark and writing its record leaves a mark no record names,
///  so the walk over records would never look at it and every command would wait for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dead = await installGuardOwnerGone(gitDir);
/// ```
pub(crate) fn a_dead_install_guard(git_dir: &Path) -> Result<bool, RecoveryError> {
    return Ok(dead_install_guard_owner(git_dir)?.is_some());
}

/// What:
///  The owner record of the worktree's mark when that owner is gone,
///  or nothing when no mark stands or its owner runs.
/// Why:
///   A clearer clears only the very mark it judged dead,
///  so it needs both the verdict and the record it judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dead = await deadInstallGuardOwner(gitDir);
/// ```
pub(crate) fn dead_install_guard_owner(
    git_dir: &Path
) -> Result<Option<TransactionOwner>, RecoveryError> {
    let Some(holder) = install_guard_holder(git_dir)? else {
        return Ok(None);
    };
    if owner_liveness(&holder, git_dir)? == OwnerLiveness::Dead {
        return Ok(Some(holder));
    }
    return Ok(None);
}

/// What:
///  Remove the worktree's mark if it is still the dead record `judged`,
///  and put back whole a mark that is another one.
/// Why:
///  Two commands can read the same dead mark before either clears it;
///  the first clears it and publishes its own live mark,
///  and a path-wide removal by the second would delete that live mark and let two merges install.
///  A rename to a private name takes the file atomically,
///  what was taken is read and compared with the record judged dead,
///  and a mark that differs is put back by a hard link that never replaces a name standing there by now.
///  A successful removal is not synced,
///  because a mark that a power loss brings back is cleared again by the next command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// clearInstallGuard(gitDir, judged); // rename(mark, aside); read(aside) === judged ? unlink(aside) : link(aside, mark)
/// ```
pub(crate) fn clear_install_guard(
    git_dir: &Path,
    judged: &TransactionOwner,
) -> Result<(), RecoveryError> {
    let path: PathBuf = install_guard_path(git_dir);
    return remove_the_mark_at(path.as_path(), judged);
}

/// What:
///  The one judged removal both `clear_install_guard` and the guard's drop take.
/// Why:
///  A guard's own mark is removed only while the file at its path still names its owner,
///  and a dead mark only while the file still names the record that was judged dead;
///  neither ever unlinks a mark whose record is another command's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeTheMarkAt(path, judged) { const aside = asideName(path); renameNoReplace(path, aside); if (readOwner(aside) !== judged) { link(aside, path); rm(aside) } else { rm(aside); } }
/// ```
fn remove_the_mark_at(
    path: &Path,
    judged: &TransactionOwner,
) -> Result<(), RecoveryError> {
    let aside: PathBuf = aside_name(path);
    match rename_noreplace(path, aside.as_path()) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(io_failure("setting aside", path, &error)),
    }
    let owner: Option<TransactionOwner> = match read_plain_file(aside.as_path(), SMALL_FILE_LIMIT) {
        Ok(bytes) => parse_transaction_owner(bytes.as_slice()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            restore_mark(aside.as_path(), path);
            return Err(io_failure("reading", aside.as_path(), &error));
        }
    };
    if owner.as_ref() == Some(judged) {
        return match std::fs::remove_file(aside.as_path()) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(io_failure("removing", aside.as_path(), &error)),
        };
    }
    restore_mark(aside.as_path(), path);
    return Ok(());
}

/// What:
///  Put a mark that was set aside back at its own path,
///  without replacing a mark that stands there by now.
/// Why:
///  A hard link never replaces an existing destination,
///  so the new mark stays where it is;
///  when it succeeds the aside name is removed,
///  and when it fails the taken mark stays under the aside name for a person to see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { link(aside, path); rm(aside); } catch (e) { if (e.code !== 'EEXIST') throw e; debug(...); }
/// ```
fn restore_mark(
    aside: &Path,
    path: &Path,
) {
    match std::fs::hard_link(aside, path) {
        Ok(()) => {
            if let Err(error) = std::fs::remove_file(aside) {
                debug(
                    "mergeInstallGuard",
                    format!(
                        "the mark put back at {} left its aside {} ({error})",
                        path.display(),
                        aside.display()
                    )
                    .as_str(),
                );
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            debug(
                "mergeInstallGuard",
                format!(
                    "the mark {} was taken again after it was judged, so the mark taken aside stays at {} and the new one keeps its place",
                    path.display(),
                    aside.display()
                )
                .as_str(),
            );
        }
        Err(error) => {
            debug(
                "mergeInstallGuard",
                format!(
                    "the mark taken from {} could not be put back ({error}); it stays at {}",
                    path.display(),
                    aside.display()
                )
                .as_str(),
            );
        }
    }
}

/// The mark's controls stay out of the release executable.
#[cfg(test)]
#[path = "merge_install_guard_tests.rs"]
mod tests;
