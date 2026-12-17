//! What:
//!  The notice that the commit service removed a worktree whose branch landed,
//!  its record,
//!  and its once-only reader.
//! Why:
//!  A merge no longer examines or prints one line per worktree before it returns,
//!  so the service removes a worktree after the command that asked for it is over.
//!  The next command of the repository says what went,
//!  with the worktree's path and branch,
//!  as it says a worktree the service kept.
//!  A record is removed only once its words have been written out,
//!  and only while the file still holds the text that was worded,
//!  exactly as a kept-worktree notice is.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! recordRemovedWorktree(commonDir, worktree, branch, landedBranch, extra);
//! for (const notice of removedWorktreeNotices(commonDir)) notice.show(stderr);
//! ```

use crate::names_kept_from_the_earlier_release::moving_kept_files_to_the_new_names::kept_names_in_the_git_directories::path_for_reading;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::file_name_of_one_branch::fnv_hex;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_claimed_by_one_command::{
    ClaimToken,
    claim,
    claimed_by_a_live_command,
    record_of_claim,
    take_over,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_shown_then_removed::Notice;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
use std::path::{
    Path,
    PathBuf,
};

/// Directory under the common Git directory that holds the notices of removed worktrees.
const REMOVED_NOTICE_DIRECTORY: &str = "monochromatic-git-policy-cli/removed-worktree-notices";

/// Directory under the common Git directory that holds the lines a handed-over
/// worktree removal must put beside its outcome,
/// such as where a held commit was kept.
const REMOVAL_EXTRA_DIRECTORY: &str = "monochromatic-git-policy-cli/removal-extras";

/// First line of every removed notice,
/// which tells it from anything else written there.
const MAGIC: &str = "monochromatic-git-policy-cli removed worktree 1";

/// The line that names the worktree the notice is about.
const WORKTREE_FIELD: &str = "worktree: ";

/// The line that names the branch it had checked out.
const BRANCH_FIELD: &str = "branch: ";

/// The line that names the branch the commits landed on.
const LANDED_FIELD: &str = "landed: ";

/// The end of a record's own name,
/// which the claim names of a notice's reader recognise.
const RECORD_SUFFIX: &str = ".txt";

/// The prefix every line this program prints carries.
const PREFIX: &str = "monochromatic-git-policy-cli: ";

/// What:
///  The directory that holds the records of a repository.
/// Why:
///   A reader visits a Git directory this process may not have settled,
///  so the folder is spelled through the reader of kept names.
fn removed_notice_directory(common_dir: &Path) -> PathBuf {
    return path_for_reading(common_dir, REMOVED_NOTICE_DIRECTORY);
}

/// What:
///  The file one worktree's removed notice is written under.
/// Why:
///  A path is what the notice is about,
///  and its digest is a name two worktrees never share.
fn record_name(worktree: &Path) -> String {
    return format!(
        "removed-{}{RECORD_SUFFIX}",
        fnv_hex(worktree.display().to_string().as_str())
    );
}

/// What:
///  The words a later command prints for one worktree the service removed.
/// Why:
///  A person who expected the worktree to be gone reads which worktree went and why it could go,
///  and any held commit lines the sweep kept come beside it so the person still learns where the commit is.
fn words_of(
    worktree: &Path,
    branch: &str,
    landed_branch: &str,
    extra: &[String],
) -> String {
    let tail: String = match extra.is_empty() {
        true => String::new(),
        false => format!(" {}", extra.join(" ")),
    };
    let landed: String = match landed_branch.is_empty() {
        true => String::new(),
        false => format!(" on {landed_branch}"),
    };
    return format!(
        "{PREFIX}the commit service removed the worktree {} of branch {branch} after its branch landed{landed}.{tail}",
        worktree.display()
    );
}

/// What:
///  Keep the lines one handed-over worktree removal must show beside its outcome.
/// Why:
///   The sweep may keep a held commit before it hands the removal to the service,
///  and the removal's own outcome is recorded later by another handler,
///  so the lines travel by a file keyed by the removal record's id.
///
/// # Errors
///
/// The words for an extras directory or file that cannot be written.
pub(crate) fn record_removal_extra(
    common_dir: &Path,
    removal_id: &str,
    lines: &[String],
) -> Result<(), String> {
    if lines.is_empty() {
        return Ok(());
    }
    let directory: PathBuf = path_for_reading(common_dir, REMOVAL_EXTRA_DIRECTORY);
    if let Err(error) = create_private_directory_all(directory.as_path()) {
        return Err(format!(
            "the directory of removal extras cannot be made ({error})"
        ));
    }
    let path: PathBuf = directory.join(removal_id);
    return match write_private_file_unsynced(
        path.as_path(),
        format!("{}\n", lines.join("\n")).as_bytes(),
    ) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(format!(
            "the removal extras {} cannot be written ({error})",
            path.display()
        )),
    };
}

/// What:
///  Take the lines one handed-over removal stored for its outcome,
///  removing the file so no later outcome names them again.
/// Why:
///   The removal handler shows them in the notice it records for the worktree it removes or keeps.
pub(crate) fn take_removal_extra(
    common_dir: &Path,
    removal_id: &str,
) -> Vec<String> {
    let path: PathBuf = path_for_reading(common_dir, REMOVAL_EXTRA_DIRECTORY).join(removal_id);
    let Ok(text) = read_plain_text(path.as_path()) else {
        return Vec::new();
    };
    let _removed = std::fs::remove_file(path.as_path());
    let mut lines: Vec<String> = Vec::new();
    for line in text.lines() {
        if !line.is_empty() {
            lines.push(String::from(line));
        }
    }
    return lines;
}

/// What:
///  Write the notice that one worktree was removed,
///  replacing an earlier notice of the same path.
/// Why:
///  The removal happened in the service,
///  and this record is where the next command learns of it.
///  A write that cannot be made costs the person that line and nothing else.
///
/// # Errors
///
/// The words for a notice directory or record that could not be written.
pub(crate) fn record_removed_worktree(
    common_dir: &Path,
    worktree: &Path,
    branch: &str,
    landed_branch: &str,
    extra: &[String],
) -> Result<(), String> {
    let directory: PathBuf = removed_notice_directory(common_dir);
    if let Err(error) = create_private_directory_all(directory.as_path()) {
        return Err(format!(
            "the directory of removed worktree notices cannot be made ({error})"
        ));
    }
    let record: PathBuf = directory.join(record_name(worktree));
    let text: String = format!(
        "{MAGIC}\n{WORKTREE_FIELD}{}\n{BRANCH_FIELD}{branch}\n{LANDED_FIELD}{landed_branch}\n\n{}\n",
        worktree.display(),
        words_of(worktree, branch, landed_branch, extra)
    );
    match std::fs::remove_file(record.as_path()) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!(
                "the earlier notice {} could not be replaced ({error})",
                record.display()
            ));
        }
    }
    return match write_private_file_unsynced(record.as_path(), text.as_bytes()) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!(
            "the notice {} of a removed worktree cannot be written ({error})",
            record.display()
        )),
    };
}

/// The parts of one removed notice record:
/// the worktree path and the words.
fn parse_record(text: &str) -> Option<(String, String)> {
    let mut lines = text.splitn(6, '\n');
    if lines.next()? != MAGIC {
        return None;
    }
    let worktree: &str = lines.next()?.strip_prefix(WORKTREE_FIELD)?;
    let _branch: &str = lines.next()?.strip_prefix(BRANCH_FIELD)?;
    let _landed: &str = lines.next()?.strip_prefix(LANDED_FIELD)?;
    if !lines.next()?.is_empty() {
        return None;
    }
    let words: &str = lines.next()?.trim_end_matches('\n');
    if words.is_empty() {
        return None;
    }
    return Some((worktree.to_owned(), words.to_owned()));
}

/// What:
///  The notices this repository holds for removed worktrees,
///  oldest name first,
///  each claimed by this command so only one command shows it.
/// Why:
///  A notice is shown once and goes only after its words are out,
///  and a claim left by a killed command is taken over when its holder is gone.
pub(crate) fn removed_worktree_notices(common_dir: &Path) -> Vec<Notice> {
    let Ok(listing) = std::fs::read_dir(removed_notice_directory(common_dir)) else {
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
        let Some(file_name) = path.file_name() else {
            continue;
        };
        let name: String = file_name.to_string_lossy().into_owned();
        if record_of_claim(name.as_str()).is_some() {
            if claimed_by_a_live_command(name.as_str()) {
                continue;
            }
            let Some(claimed) = take_over(path.as_path(), &token) else {
                continue;
            };
            if let Some(notice) = notice_at(claimed.as_path()) {
                notices.push(notice);
            }
            continue;
        }
        if !name.ends_with(RECORD_SUFFIX) {
            continue;
        }
        let Ok(text) = read_plain_text(path.as_path()) else {
            continue;
        };
        let Some((_worktree, words)) = parse_record(text.as_str()) else {
            continue;
        };
        let Some(claimed) = claim(path.as_path(), &token) else {
            continue;
        };
        notices.push(Notice {
            record: path,
            claim: claimed,
            text: words,
        });
    }
    return notices;
}

/// The notice one claimed removed record stands for,
/// or nothing when the file is not one this program wrote.
fn notice_at(claimed: &Path) -> Option<Notice> {
    let text: String = read_plain_text(claimed).ok()?;
    let (_worktree, words) = parse_record(text.as_str())?;
    let record: PathBuf = claimed.with_file_name(record_of_claim(
        claimed.file_name()?.to_string_lossy().as_ref(),
    )?);
    return Some(Notice {
        record,
        claim: claimed.to_path_buf(),
        text: words,
    });
}
