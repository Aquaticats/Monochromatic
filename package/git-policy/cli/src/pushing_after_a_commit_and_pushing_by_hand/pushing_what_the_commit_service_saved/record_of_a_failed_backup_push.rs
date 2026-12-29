//! What:
//!  The record of a backup push that failed after its commit was saved,
//! and the rule for when the wrapper shows it:
//!  the resident service writes one record per failed push under the Git directory of the worktree whose commit it was,
//! a later wrapper command in that worktree shows each record once on standard error,
//! and a later push of the same branch
//!  that succeeds removes the records of that branch.
//! Why:
//!  The push runs in the service after the commit command returned,
//! so nothing is attached to the command that could print its failure;
//! without a record the person would never learn that their backup push was refused
//!  (`doc/planning/cli-git-resident-service.md`,
//! "After-commit work").
//! Records are plain files in the worktree's
//!  own Git directory so the check on every command is one directory read that finds nothing when nothing failed.
//! A record holds the branch,
//! the whole commit name and Git's words with credentials already masked;
//! the wrapper words the notice when it shows it,
//! so the commit name is abbreviated the way Git abbreviates it in the repository as it is then.
//! A record is removed only once its words have been written out,
//! and only while the file still holds the text that was worded,
//! so a command killed before it prints loses nothing and a
//!  record the service replaced meanwhile is kept for the person.
//! Before a record is shown,
//! the command asks Git whether any remote-tracking reference of this repository contains its commit;
//! one that does means a remote has the commit,
//! so the record ends without a word,
//! and no record means no question is asked.
//! Records are shown on standard error only,
//! and not at all to a command whose output a program reads (`--porcelain`,
//! `-z`,
//!  plumbing),
//! so that program neither sees the text in its output nor consumes the record before a person can read it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await recordPushFailure(gitDir, { branchRef, oid, reason }); stderr.write(await takePushFailures(gitDir));
//! ```
/// Import the reading of a record's lines back into its kind,
/// and the first line of a report of a push that succeeded,
/// which the reading compares against.
use super::push_failure_notice_record_parsed::{
    ParsedRecord,
    parse_record,
};
/// Import the part of a record's name that belongs to one branch,
/// which the controls read.
#[cfg(test)]
use super::push_failure_notice_record_text::branch_prefix;
/// Import the first lines a record can carry,
/// the kinds they name,
/// and the record's name in its directory.
use super::push_failure_notice_record_text::{
    LOST_MAGIC,
    NO_REMOTE_AT_THE_ADDRESS_MAGIC,
    RECORD_MAGIC,
    REFUSED_WITH_RETRY_MAGIC,
    RecordKind,
    SKIPPED_MAGIC,
    UNFINISHED_MAGIC,
    UNFINISHED_NO_RETRY_MAGIC,
    file_name_of,
};
/// Import the rule that says a record is the asking worktree's.
use super::push_failure_notice_worktrees::{
    FullCommitName,
    is_for,
};
/// Import the question whether Git's record of a remote-tracking reference already contains a record's commit.
use super::held_push_commit_on_the_remote::{
    NothingAsked,
    OnTheRemote,
    RemoteRecord,
};
/// Import the private storage a record is written through,
/// which makes the directory and replaces the file in one rename.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
/// Import the one test of the staging name every writer of this folder fills beside its record.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::is_a_staging_name;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file_unsynced;
#[cfg(test)]
use crate::waits_logs_names_and_checksums_used_everywhere::lines_about_worktrees_and_large_files::hiding_passwords_in_urls::mask_url_secrets_text;
/// Import the name a command holds a record under while it shows it,
/// and who may take one over.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_claimed_by_one_command::{
    ClaimToken,
    claim,
    claimed_by_a_live_command,
    give_back,
    record_of_claim,
    take_over,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::ADDRESS_FIELD;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::BRANCH_FIELD;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::COMMIT_FIELD;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::ORPHAN_NOTICE_DIRECTORY;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::clean_reason;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::notice_directory;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::record_name;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_reports::REPORT_MAGIC;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_shown_then_removed::Notice;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_words::PushOutcome;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_words::worded;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_words::worded_lost;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_words::worded_no_remote_address;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_words::worded_report;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_words::worded_skipped;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_worktrees::CommitNamer;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_worktrees::Worktrees;
/// Import the borrowed and owned path types a record's directory is named with.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Leaves the record of one push the service did not make,
/// replacing an earlier record of the same commit on the same branch.
/// Why:
///   The service settles such a push as done because nothing is left for it to retry,
/// and the person would otherwise never learn that the backup does not exist.
/// The name is the failure record's,
/// so a later successful push of the branch removes it with the failures.
/// The record is replaced in one rename,
/// so a kill between one try and the next leaves the record that was there rather than none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recordPushSkip(gitDir, { branchRef, commit, said })
/// ```
pub fn record_push_skip(
    git_dir: &Path,
    branch_ref: &str,
    commit: &str,
    said: &str,
) -> Result<(), String> {
    let directory: PathBuf = notice_directory(git_dir);
    if let Err(error) = create_private_directory_all(directory.as_path()) {
        return Err(format!("creating the notice directory failed: {error}"));
    }
    let path: PathBuf = directory.join(record_name(branch_ref, commit));
    let text: String = format!(
        "{SKIPPED_MAGIC}\n{BRANCH_FIELD}{branch_ref}\n{COMMIT_FIELD}{commit}\n\n{}",
        clean_reason(said)
    );
    return match replace_private_file_unsynced(path.as_path(), text.as_bytes()) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!("writing the notice failed: {error}")),
    };
}

/// What:
///  Leaves the record of one push that went to an address this release asks no later try of,
///  naming that address beside the branch and the commit.
/// Why:
///   The plan of that branch ends at once,
/// so this record is the only thing that carries the failure to the person,
/// and the address is half of what they need to act on:
/// the other half is Git's own words,
/// which the record carries below it.
/// The name is the failure record's,
/// so a later successful push of the branch removes it with the failures.
/// The record is replaced in one rename,
/// so a kill while a later try writes its record leaves the earlier one whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recordNoRemoteAtTheAddress(gitDir, { branchRef, commit, address, said })
/// ```
pub(crate) fn record_no_remote_at_the_address(
    git_dir: &Path,
    branch_ref: &str,
    commit: &str,
    address: &str,
    said: &str,
) -> Result<(), String> {
    let directory: PathBuf = notice_directory(git_dir);
    if let Err(error) = create_private_directory_all(directory.as_path()) {
        return Err(format!("creating the notice directory failed: {error}"));
    }
    let path: PathBuf = directory.join(record_name(branch_ref, commit));
    let text: String = format!(
        "{NO_REMOTE_AT_THE_ADDRESS_MAGIC}\n{BRANCH_FIELD}{branch_ref}\n{COMMIT_FIELD}{commit}\n{ADDRESS_FIELD}{address}\n\n{}",
        clean_reason(said)
    );
    return match replace_private_file_unsynced(path.as_path(), text.as_bytes()) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!("writing the notice failed: {error}")),
    };
}

/// What:
///  Leaves the record of one failed push,
/// replacing an earlier record of the same commit on the same branch.
/// Why:
///   The name is derived from the branch and the commit,
/// so a push that is tried again and fails again leaves one record.
///  The reason is cleaned before it is written,
/// so no credential reaches the disk.
/// The record is replaced in one rename,
/// so a kill while a second try writes its record leaves the first record whole rather than none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recordPushFailure(gitDir, { branchRef, commit, outcome, said })
/// ```
pub fn record_push_failure(
    git_dir: &Path,
    branch_ref: &str,
    commit: &str,
    outcome: PushOutcome,
    said: &str,
) -> Result<(), String> {
    let directory: PathBuf = notice_directory(git_dir);
    if let Err(error) = create_private_directory_all(directory.as_path()) {
        return Err(format!("creating the notice directory failed: {error}"));
    }
    let path: PathBuf = directory.join(record_name(branch_ref, commit));
    let magic: &str = match outcome {
        PushOutcome::Refused => RECORD_MAGIC,
        PushOutcome::RefusedWithRetry => REFUSED_WITH_RETRY_MAGIC,
        PushOutcome::Unfinished => UNFINISHED_MAGIC,
        PushOutcome::UnfinishedWithNoRetry => UNFINISHED_NO_RETRY_MAGIC,
    };
    let text: String = format!(
        "{magic}\n{BRANCH_FIELD}{branch_ref}\n{COMMIT_FIELD}{commit}\n\n{}",
        clean_reason(said)
    );
    return match replace_private_file_unsynced(path.as_path(), text.as_bytes()) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!("writing the notice failed: {error}")),
    };
}

/// What:
///  Leaves the record of a push that was lost with its worktree,
/// unless a record of that commit on that branch is already there.
/// Why:
///   An existing record holds Git's own words about a failed push,
/// which say more than this one does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recordLostPush(commonDir, { branchRef, commit })
/// ```
pub fn record_lost_push(
    common_dir: &Path,
    branch_ref: &str,
    commit: &str,
) -> Result<(), String> {
    let directory: PathBuf = common_dir.join(ORPHAN_NOTICE_DIRECTORY);
    if let Err(error) = create_private_directory_all(directory.as_path()) {
        return Err(format!("creating the notice directory failed: {error}"));
    }
    let path: PathBuf = directory.join(record_name(branch_ref, commit));
    if path.exists() {
        return Ok(());
    }
    let text: String =
        format!("{LOST_MAGIC}\n{BRANCH_FIELD}{branch_ref}\n{COMMIT_FIELD}{commit}\n\n");
    return match write_private_file_unsynced(path.as_path(), text.as_bytes()) {
        Err(error) if error.kind() != std::io::ErrorKind::AlreadyExists => {
            Err(format!("writing the notice failed: {error}"))
        }
        Ok(()) | Err(_) => Ok(()),
    };
}

/// What:
///  Reads the records that are for the asking worktree (all of them when no worktree is given),
/// oldest name first,
/// words each with the commit named by `abbreviate`,
/// and answers what the person is to be shown.
/// Why:
///   A record is shown once,
/// to the worktree whose commit it is about;
/// another worktree's command leaves it where it is,
/// and a record the words still need is not removed here:
/// the removal waits until the words are out,
/// which only the caller knows.
///  A record whose commit a remote-tracking reference already contains ends here without words,
/// because a remote has the commit and the notice would say otherwise;
/// a question that finds none or cannot be answered leaves the record for the caller to show.
///  When nothing failed the notice directory does not exist,
/// and this is one directory read that asks no question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notices = await readPushFailuresFor(gitDir, worktrees, abbreviate, remote)
/// ```
pub fn push_failures_for(
    git_dir: &Path,
    worktrees: Option<&Worktrees>,
    abbreviate: &dyn CommitNamer,
    remote: &dyn RemoteRecord,
) -> Vec<Notice> {
    return read_records_from(
        notice_directory(git_dir).as_path(),
        worktrees,
        abbreviate,
        remote,
    );
}

/// What:
///  Reads the records of removed worktrees,
/// which belong to no worktree and so are shown to the first command
///  that asks,
/// unless a remote-tracking reference already contains the record's commit.
/// Why:
///   The worktree a record was made for is gone,
/// so nobody else could ever be shown it;
/// the branch may be gone too,
///  which is why the remote question looks at every remote-tracking reference;
/// one directory read when none exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notices = await readOrphanedPushFailures(commonDir, abbreviate, remote)
/// ```
pub fn orphaned_push_failures(
    common_dir: &Path,
    abbreviate: &dyn CommitNamer,
    remote: &dyn RemoteRecord,
) -> Vec<Notice> {
    return read_records_from(
        common_dir.join(ORPHAN_NOTICE_DIRECTORY).as_path(),
        None,
        abbreviate,
        remote,
    );
}

/// Reads the records in one directory that are for the asking worktree,
/// oldest name first,
/// removing a record whose commit a remote-tracking reference already contains,
/// and leaving every record whose words are still to be shown,
///  and never a staging file a writer of this folder is still filling.
/// Why:
///  The folder's writers stage each record's bytes in a file beside it:
/// `replace_private_file_unsynced` and `write_private_file_unsynced` both do.
/// This look claims every name that is no claim by renaming it,
/// so a staging file taken for a record would be moved out of the writer's own publication,
/// and the notice those bytes were is lost whole.
/// A name the maker's own test accepts is skipped before anything is read of it,
/// and every other name is treated exactly as before.
fn read_records_from(
    directory: &Path,
    worktrees: Option<&Worktrees>,
    abbreviate: &dyn CommitNamer,
    remote: &dyn RemoteRecord,
) -> Vec<Notice> {
    let Ok(listing) = std::fs::read_dir(directory) else {
        return Vec::new();
    };
    let token: ClaimToken = ClaimToken::of_this_command();
    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in listing.flatten() {
        paths.push(entry.path());
    }
    paths.sort();
    let mut notices: Vec<Notice> = Vec::new();
    for path in paths {
        let name: String = file_name_of(path.as_path());
        // A staging file belongs to the command filling it,
        // and this look renames every name it does not read as a claim.
        if is_a_staging_name(name.as_str()) {
            continue;
        }
        // A claim belongs to the command that made it: one whose command still runs is left alone, and one whose command is
        //  gone is taken over, which is how a notice a killed command held reaches the person.
        if record_of_claim(name.as_str()).is_some() {
            if claimed_by_a_live_command(name.as_str()) {
                continue;
            }
            let Some(claimed) = take_over(path.as_path(), &token) else {
                continue;
            };
            notices.extend(word_records_at(
                claimed.as_path(),
                worktrees,
                abbreviate,
                remote,
            ));
            continue;
        }
        // A notice that is a named pipe answers as unreadable at once instead of holding the command that shows notices.
        let Ok(text) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(path.as_path()) else {
            continue;
        };
        let parsed: Option<ParsedRecord<'_>> = parse_record(text.as_str(), REPORT_MAGIC);
        if let (Some(read), Some(asking)) = (&parsed, worktrees)
            && !is_for(asking, read.branch)
        {
            continue;
        }
        // The record is claimed before its words are made: two commands that start together both read it, and only the one
        //  whose rename wins shows it. A command killed while it words the notice leaves the claim, which a later command takes
        //  over once this one is gone.
        let Some(claimed) = claim(path.as_path(), &token) else {
            continue;
        };
        notices.extend(word_records_at(
            claimed.as_path(),
            worktrees,
            abbreviate,
            remote,
        ));
    }
    return notices;
}

/// What:
///  The notice the claim at `path` carries,
/// worded,
/// or nothing when the claim holds no record this command reads.
/// Why:
///   The claim is read after the rename,
/// so the words are made from exactly the text this command holds;
/// a claim that cannot be read is left where it is for a later command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = await readFile(claim); const parsed = parseRecord(text); return parsed ? worded(parsed) : text
/// ```
fn word_records_at(
    path: &Path,
    worktrees: Option<&Worktrees>,
    abbreviate: &dyn CommitNamer,
    remote: &dyn RemoteRecord,
) -> Vec<Notice> {
    let Ok(text) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(path) else {
        return Vec::new();
    };
    let parsed: Option<ParsedRecord<'_>> = parse_record(text.as_str(), REPORT_MAGIC);
    if let (Some(read), Some(asking)) = (&parsed, worktrees)
        && !is_for(asking, read.branch)
    {
        // A claim of another worktree's branch goes back to its own name, where that worktree's command reads it.
        let record: String = file_name_of(path);
        let record_name: &str = record_of_claim(record.as_str()).unwrap_or(record.as_str());
        give_back(path, path.with_file_name(record_name).as_path());
        return Vec::new();
    }
    // What: A record whose commit a remote-tracking reference already contains ends here without words.
    // Why:  The notice says the commit exists only on this computer,
    //       and a remote-tracking reference of this repository is Git's own proof that one remote has it;
    //       answering unknown or not there keeps the notice as before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parsed && remote.onARemoteTrackingReference(parsed.commit) === 'there') { unlink(path); return []; }
    // ```
    if let Some(read) = &parsed
        && remote.on_a_remote_tracking_reference(read.commit) == OnTheRemote::There
    {
        let _removed = std::fs::remove_file(path);
        return Vec::new();
    }
    let shown: String = match parsed {
        Some(record) => {
            let named: String = abbreviate.name_of(record.commit);
            worded_record(record.branch, record.address, named.as_str(), record.kind)
        }
        // The finished text an earlier release wrote.
        None => text.clone(),
    };
    let record: String = file_name_of(path);
    let record_name: &str = record_of_claim(record.as_str()).unwrap_or(record.as_str());
    return vec![Notice {
        record: path.with_file_name(record_name),
        claim: path.to_path_buf(),
        text: shown,
    }];
}

/// What:
///  One record's words,
///  with its commit named as the caller's repository names it.
/// Why:
///   One place decides which kind gets which sentence,
/// so a kind that is added cannot be shown as another one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// wordedRecord(branch, address, shown, kind)
/// ```
fn worded_record(
    branch: &str,
    address: &str,
    shown: &str,
    kind: RecordKind<'_>,
) -> String {
    return match kind {
        RecordKind::Failed(reason) => worded(branch, shown, PushOutcome::Refused, reason),
        RecordKind::RefusedWithRetry(reason) => {
            worded(branch, shown, PushOutcome::RefusedWithRetry, reason)
        }
        RecordKind::Unfinished(reason) => worded(branch, shown, PushOutcome::Unfinished, reason),
        RecordKind::UnfinishedWithNoRetry(reason) => {
            worded(branch, shown, PushOutcome::UnfinishedWithNoRetry, reason)
        }
        RecordKind::NoRemoteAtTheAddress(reason) => {
            worded_no_remote_address(branch, shown, address, reason)
        }
        RecordKind::Skipped(reason) => worded_skipped(branch, shown, reason),
        RecordKind::Reported(reason) => worded_report(branch, shown, reason),
        RecordKind::Lost => worded_lost(branch, shown),
    };
}

/// What:
///  Reads every record,
/// with each commit named in full.
/// Why:
///   The service's own controls and a repository with no worktree to ask need all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notices = await readPushFailures(gitDir)
/// ```
pub fn push_failures(git_dir: &Path) -> Vec<Notice> {
    return push_failures_for(git_dir, None, &FullCommitName, &NothingAsked);
}

/// Record controls stay out of the release executable.
#[cfg(test)]
#[path = "record_of_a_failed_backup_push_tests.rs"]
mod tests;
