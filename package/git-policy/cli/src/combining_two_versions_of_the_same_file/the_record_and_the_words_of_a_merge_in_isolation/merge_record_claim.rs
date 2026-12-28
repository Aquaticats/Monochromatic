//! What:
//!  The claim that lets one finisher work on one merge record at a time:
//!  the sibling file `<record>.claim` holding the owner record of the finisher,
//!  the take that waits for nothing and names a live holder,
//!  and the judged removal of a claim whose owner is gone.
//! Why:
//!  Two commands or a command and the service can read one saved merge record together:
//!  both would make the merge again,
//!  or both would install its files,
//!  and the second install meets files the first already put there (issue 7290,
//!  the pull behind a held commit).
//!  The claim covers one record and not the repository,
//!  so two records of one worktree are still worked on at once (`AGENTS.md`,
//!  rule NLK).
//!  A claim whose owner was killed is taken over by the next finisher,
//!  by the same owner liveness rule the records carry;
//!  a live holder is named and left alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const claim = await takeRecordClaim(recordPath); // O_EXCL of <record>.claim with owner JSON
//! ```

/// Diagnostics for the log.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// Whether an owner record still names a live process.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal_owner_liveness::owner_liveness_of;
/// Exclusive,
/// private files and directories.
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
/// so a named pipe at a claim's name cannot hold a command.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
/// The owner of one finisher,
/// its record text,
/// and the liveness rule that decides whether another may take its claim.
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    OwnerLiveness,
    TransactionOwner,
    current_transaction_owner,
    encode_transaction_owner,
    parse_transaction_owner,
};
/// A fresh transaction identifier for a claim.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
/// An ISO 8601 time for a claim's owner record.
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
    SystemTime,
    UNIX_EPOCH,
};

/// Suffix of a record's claim file.
const CLAIM_SUFFIX: &str = "claim";

/// How many times a take tries after it found a claim whose owner is gone and removed it.
const CLAIM_ATTEMPTS: usize = 8;

/// The start of the private name a claim is set aside under while a clearer reads it.
const CLEARING_PREFIX: &str = ".claim-clearing";

/// Makes two names set aside by one process differ.
static CLEARING_COUNT: AtomicU64 = AtomicU64::new(0);

/// What:
///  The path of one record's claim file.
/// Why:
///  It is a sibling of the record and does not end in `.json`,
///  so no reader of records takes it for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordClaimPath = (record: string) => record.replace(/\.json$/, '.claim');
/// ```
pub(crate) fn record_claim_path(record: &Path) -> PathBuf {
    return record.with_extension(CLAIM_SUFFIX);
}

/// What a take came of.
///  A caller must tell "this finisher holds the record" from "another live finisher holds it":
/// the first works on the record,
/// and the second skips it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordClaimTake = { took: RecordClaim } | { heldBy: number };
/// ```
pub(crate) enum RecordClaimTake {
    /// This finisher holds the record's claim.
    Took(RecordClaim),
    /// Another live finisher holds it,
    /// and its process number is given.
    HeldBy(i64),
}

/// What:
///  The claim this finisher holds on one merge record,
///  which goes when the work on that record ends,
///  however it ends.
/// Why:
///   A drop runs on every return and on an unwound panic;
///  a finisher killed outright is the one case drop cannot cover,
///  and its owner is provably gone then,
///  so the next finisher takes the claim over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RecordClaim { dispose() { removeClaimIfStill(this.path, this.owner); } }
/// ```
pub(crate) struct RecordClaim {
    /// The file this finisher created.
    path: PathBuf,
    /// The record the claim names,
    /// so a drop removes the claim only while it still names this finisher.
    owner: TransactionOwner,
}

impl Drop for RecordClaim {
    /// Remove the claim this finisher created,
    /// by the same judged removal a dead claim takes,
    /// so a claim another finisher placed at the path is never removed.
    fn drop(&mut self) {
        match remove_the_claim_at(self.path.as_path(), &self.owner) {
            Ok(()) => {}
            Err(error) => debug(
                "recordClaim",
                format!(
                    "the claim {} could not be removed: {}",
                    self.path.display(),
                    error.0
                )
                .as_str(),
            ),
        }
    }
}

/// A private name in the claim's folder that no other call uses.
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

/// What a read of one claim file found.
/// Why:
///  Only bytes that were read and name no owner are a dead claim;
///  a read that failed names no dead claim and stays an error of the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClaimRead = { kind: 'no-file' } | { kind: 'owner'; owner: TransactionOwner } | { kind: 'no-owner' };
/// ```
enum ClaimRead {
    /// There is no file at the claim's path.
    NoFile,
    /// The claim names an owner.
    Owner(TransactionOwner),
    /// The bytes were read and name no owner.
    NoOwner,
}

/// What:
///  The owner record a claim names,
///  or that its bytes name none or it is no longer there.
/// Why:
///  A take and a clearer both judge the holder by this record,
///  and a read failure must not turn into a dead holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readClaim(path: string): Promise<ClaimRead>;
/// ```
fn read_claim(path: &Path) -> Result<ClaimRead, RecoveryError> {
    let bytes: Vec<u8> = match read_plain_file(path, SMALL_FILE_LIMIT) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(ClaimRead::NoFile),
        Err(error) => return Err(io_failure("reading", path, &error)),
    };
    return match parse_transaction_owner(bytes.as_slice()) {
        Some(owner) => Ok(ClaimRead::Owner(owner)),
        None => Ok(ClaimRead::NoOwner),
    };
}

/// What:
///  A claim path read and made ready for a finisher:
///  an owner is answered,
///  and a claim whose bytes name no owner is set aside and removed,
///  then the path is read again.
/// Why:
///  A take and the sweep of claims without records must judge a claim the same way,
///  and a claim another finisher placed meanwhile is never removed by a read of the older one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function claimForFinisher(path) { for (;;) { const read = readClaim(path); if (read.kind === 'owner' || read.kind === 'no-file') return read; removeAClaimWithNoOwner(path); } }
/// ```
fn claim_for_finisher(path: &Path) -> Result<ClaimRead, RecoveryError> {
    loop {
        match read_claim(path)? {
            ClaimRead::NoOwner => remove_a_claim_with_no_owner(path)?,
            found => return Ok(found),
        }
    }
}

/// What:
///  The owner record of a new claim by this process.
/// Why:
///  The claim's liveness is the record's own rule:
///  the process that took it runs while it works.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentClaimOwner(): TransactionOwner;
/// ```
fn current_claim_owner() -> Result<TransactionOwner, RecoveryError> {
    let transaction_id: String = match random_uuid() {
        Ok(id) => id,
        Err(error) => return Err(RecoveryError(error.0)),
    };
    return match current_transaction_owner(transaction_id.as_str(), now_iso().as_str()) {
        Ok(owner) => Ok(owner),
        Err(error) => Err(RecoveryError(error.to_string())),
    };
}

/// What:
///  Remove claims left in the merge record folder whose record is gone,
///  and private clearing names whose owner no longer runs.
/// Why:
///  A killed finisher leaves a claim file whose record another finisher already removed,
///  and the listing of records and the next cleanup must not treat it as a record or keep it for ever.
///  A live holder is left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sweepClaimsWithoutRecords(gitDir) { for (const name of readdir(intentDir(gitDir))) { if (name.endsWith('.claim') && !exists(recordOf(name))) removeIfDead(...); if (name.startsWith('.claim-clearing-')) removeIfDead(...); } }
/// ```
pub(crate) fn sweep_claims_without_records(git_dir: &Path) -> Result<(), RecoveryError> {
    let directory: PathBuf =
        crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::intent_directory(git_dir);
    let listing: std::fs::ReadDir = match std::fs::read_dir(directory.as_path()) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(io_failure("listing", directory.as_path(), &error)),
    };
    for item in listing {
        let entry = match item {
            Ok(found) => found,
            Err(error) => return Err(io_failure("listing", directory.as_path(), &error)),
        };
        let name: String = entry.file_name().to_string_lossy().into_owned();
        let orphan: bool = if name.ends_with(".claim") {
            !entry.path().with_extension("json").exists()
        } else {
            name.starts_with(CLEARING_PREFIX)
        };
        if !orphan {
            continue;
        }
        let path: PathBuf = entry.path();
        match claim_for_finisher(path.as_path())? {
            ClaimRead::NoFile | ClaimRead::NoOwner => {}
            ClaimRead::Owner(owner) => match owner_liveness_of(&owner, path.as_path())? {
                OwnerLiveness::Alive => {}
                OwnerLiveness::Dead => remove_the_claim_at(path.as_path(), &owner)?,
            },
        }
    }
    return Ok(());
}

/// What:
///  Take the claim on one merge record,
///  waiting for nothing.
/// Why:
///   One `O_EXCL` open decides which finisher works on the record;
///  another finisher holding a live claim is named and left alone,
///  and one whose owner is gone is taken over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const taken = await takeRecordClaim(recordPath);
/// ```
pub(crate) fn take_record_claim(record: &Path) -> Result<RecordClaimTake, RecoveryError> {
    let path: PathBuf = record_claim_path(record);
    let owner: TransactionOwner = current_claim_owner()?;
    for _attempt in 0..CLAIM_ATTEMPTS {
        match write_private_file_unsynced(
            path.as_path(),
            encode_transaction_owner(&owner).as_bytes(),
        ) {
            Ok(()) => {
                return Ok(RecordClaimTake::Took(RecordClaim {
                    path,
                    owner,
                }));
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(io_failure("writing", path.as_path(), &error)),
        }
        match claim_for_finisher(path.as_path())? {
            ClaimRead::NoFile | ClaimRead::NoOwner => continue,
            ClaimRead::Owner(holder) => match owner_liveness_of(&holder, path.as_path())? {
                OwnerLiveness::Alive => return Ok(RecordClaimTake::HeldBy(holder.owner_pid)),
                OwnerLiveness::Dead => remove_the_claim_at(path.as_path(), &holder)?,
            },
        }
    }
    return Err(RecoveryError(format!(
        "the claim on the merge record {} could not be taken: another finisher's claim stayed there through {CLAIM_ATTEMPTS} looks",
        record.display()
    )));
}

/// What:
///  Take the claim on a dead record for one recovery step,
///  or nothing when another live finisher holds it.
/// Why:
///  A recovery walking dead records and a pass making saved merges again can both arrive at one record,
///  and the one that does not hold its claim leaves the record to the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claim = claimOrLeaveToItsFinisher(recordPath); if (claim === undefined) continue;
/// ```
pub(crate) fn claim_or_leave_to_its_finisher(
    record: &Path
) -> Result<Option<RecordClaim>, RecoveryError> {
    return match take_record_claim(record)? {
        RecordClaimTake::Took(held) => Ok(Some(held)),
        RecordClaimTake::HeldBy(holder_pid) => {
            debug(
                "recordClaim",
                format!(
                    "process {holder_pid} holds the claim on {}, so it is left to that finisher",
                    record.display()
                )
                .as_str(),
            );
            Ok(None)
        }
    };
}

/// What:
///  Remove a claim whose bytes name no owner,
///  taken aside first so a claim another finisher placed meanwhile is put back.
/// Why:
///   Two commands that meet one empty claim must not let the second delete the live claim the first just took.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeAClaimWithNoOwner(path) { const aside = asideName(path); rename(path, aside); const bytes = read(aside); if (parseOwner(bytes)) { restore(aside, path); return; } rm(aside); }
/// ```
fn remove_a_claim_with_no_owner(path: &Path) -> Result<(), RecoveryError> {
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::reach("claim-without-owner-seen");
    let aside: PathBuf = aside_name(path);
    match rename_noreplace(path, aside.as_path()) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(io_failure("setting aside", path, &error)),
    }
    let bytes: Vec<u8> = match read_plain_file(aside.as_path(), SMALL_FILE_LIMIT) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            restore_claim(aside.as_path(), path);
            return Err(io_failure("reading", aside.as_path(), &error));
        }
    };
    if parse_transaction_owner(bytes.as_slice()).is_some() {
        // Another finisher placed its own claim between the read that found none and this move, so it goes back.
        restore_claim(aside.as_path(), path);
        return Ok(());
    }
    return match std::fs::remove_file(aside.as_path()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(io_failure("removing", aside.as_path(), &error)),
    };
}

/// What:
///  Remove a claim only while it is still the dead record `judged`,
///  and put back whole a claim that is another one.
/// Why:
///  Two finishers can read the same dead claim before either clears it;
///  the first clears it and publishes its own live claim,
///  and a path-wide removal by the second would delete that live claim and let two finishers install at once.
///  A rename to a private name takes the file atomically,
///  what was taken is read and compared with the record judged dead,
///  and a claim that differs is put back by a hard link that never replaces a name standing there by now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeTheClaimAt(path, judged) { const aside = asideName(path); renameNoReplace(path, aside); if (readOwner(aside) !== judged) { link(aside, path); rm(aside) } else { rm(aside); } }
/// ```
fn remove_the_claim_at(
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
            restore_claim(aside.as_path(), path);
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
    restore_claim(aside.as_path(), path);
    return Ok(());
}

/// What:
///  Put a claim that was set aside back at its own path,
///  without replacing a claim that stands there by now.
/// Why:
///  A hard link never replaces an existing destination,
///  so the new claim stays where it is;
///  when it succeeds the aside name is removed,
///  and when it fails the taken claim stays under the aside name for a person to see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { link(aside, path); rm(aside); } catch (e) { if (e.code !== 'EEXIST') throw e; debug(...); }
/// ```
fn restore_claim(
    aside: &Path,
    path: &Path,
) {
    match std::fs::hard_link(aside, path) {
        Ok(()) => {
            if let Err(error) = std::fs::remove_file(aside) {
                debug(
                    "recordClaim",
                    format!(
                        "the claim put back at {} left its aside {} ({error})",
                        path.display(),
                        aside.display()
                    )
                    .as_str(),
                );
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            debug(
                "recordClaim",
                format!(
                    "the claim {} was taken again after it was judged, so the claim taken aside stays at {} and the new one keeps its place",
                    path.display(),
                    aside.display()
                )
                .as_str(),
            );
        }
        Err(error) => {
            debug(
                "recordClaim",
                format!(
                    "the claim taken from {} could not be put back ({error}); it stays at {}",
                    path.display(),
                    aside.display()
                )
                .as_str(),
            );
        }
    }
}

/// The claim's controls stay out of the release executable.
#[cfg(test)]
#[path = "merge_record_claim_tests.rs"]
mod tests;
