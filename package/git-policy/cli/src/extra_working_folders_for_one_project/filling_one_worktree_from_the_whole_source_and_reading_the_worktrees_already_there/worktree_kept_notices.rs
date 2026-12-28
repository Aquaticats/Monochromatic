//! What:
//!  The record of a worktree a removal kept,
//!  and the rule for when a person reads it:
//!  the next wrapper command in the repository names it once,
//!  with the path,
//!  the branch and the reason.
//! Why:
//!  A landed sweep hands a removal to the commit service and returns,
//! so the proof that the worktree may go is made again there,
//!  immediately before the destruction,
//!  and one of those readings may fail long after the merge printed its own line.
//!  The worktree then stays,
//! and the command that would have made the decision is over:
//! without a record the person would never learn that their worktree is still there,
//  or why,
//  which is the silence the sweep's own notice exists to prevent.
//!  The record lives in the common Git directory because the worktree it names is still registered,
//  and a person may well never run anything in it again:
//! every worktree's command shows it,
//  once,
//  before it runs.
//!  It is written before the removal's answer is settled,
//  so a service killed in between leaves a statement rather than silence.
//!  A record is removed only once its words have been written out,
//!  and only while the file still holds the text that was worded,
//!  exactly as a push failure notice is
//!  (`push_failure_notice_shown_then_removed.rs`),
//!  and a command whose output a program reads shows none and takes none.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await recordKeptWorktree(commonDir, { worktree, branch, why });
//! for (const notice of keptWorktreeNotices(commonDir)) notice.show(stderr);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
use crate::names_kept_from_the_earlier_release::moving_kept_files_to_the_new_names::kept_names_in_the_git_directories::path_for_reading;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::file_name_of_one_branch::fnv_hex;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_claimed_by_one_command::{
    ClaimToken,
    claim,
    claimed_by_a_live_command,
    record_of_claim,
    take_over,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_shown_then_removed::Notice;
/// Import the listing of registrations whose folder cannot be told.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { registrationsWhoseWorktreeCannotBeTold } from './worktreeLandedRegistrations';
/// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::registrations_whose_worktree_cannot_be_told;
use std::path::{
    Path,
    PathBuf,
};

/// Directory under the common Git directory that holds the worktrees a removal kept.
pub const KEPT_NOTICE_DIRECTORY: &str = "monochromatic-git-policy-cli/kept-worktree-notices";

/// First line of every record,
/// which tells it from anything else written there.
const MAGIC: &str = "monochromatic-git-policy-cli kept worktree 1";

/// First line of a record that names a leftover registration;
/// the line a person reads follows it.
const LEFTOVER_MAGIC: &str = "monochromatic-git-policy-cli leftover registration 1\n";

/// The file in a leftover registration that says its line was already said.
/// It stands in the registration,
/// so it goes when the registration does.
const LEFTOVER_SAID: &str = "monochromatic-git-policy-cli/leftover-said";

/// The line that names the worktree the record is about.
const WORKTREE_FIELD: &str = "worktree: ";

/// The line that names the branch it had checked out.
const BRANCH_FIELD: &str = "branch: ";

/// The end of a record's own name,
/// which the claim names of `push_failure_notice_claimed_by_one_command` recognise.
const RECORD_SUFFIX: &str = ".txt";

/// The prefix every line this program prints carries.
const PREFIX: &str = "monochromatic-git-policy-cli: ";

/// What:
///  The directory that holds the records of a repository.
/// Why:
///   A reader visits a Git directory this process may not have settled,
///  so the folder is spelled through the reader of kept names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directory = noticeDirectory(commonDir);
/// ```
pub fn kept_notice_directory(common_dir: &Path) -> PathBuf {
    return path_for_reading(common_dir, KEPT_NOTICE_DIRECTORY);
}

/// What:
///  The file one worktree's record is written under.
/// Why:
///  A second removal of the same worktree reaches the record the first one left,
/// and a path is what the record is about,
/// so the name is the path's digest:
/// two worktrees never share one,
/// and the name is one no person has to read.
///  A control that asks what this repository recorded about a worktree names the file by this,
/// which is the one place the name is made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = `kept-${fnvHex(path)}${RECORD_SUFFIX}`;
/// ```
pub(crate) fn record_name(worktree: &Path) -> String {
    return format!(
        "kept-{}{RECORD_SUFFIX}",
        fnv_hex(worktree.display().to_string().as_str())
    );
}

/// What:
///  What the person is told about one worktree a removal kept.
/// Why:
///   The line names the worktree,
///  the branch,
///  the reason,
///  and the one command that removes it,
///  because a person who expected the worktree to be gone has to be able to act on it at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = `${PREFIX}the commit service left the worktree ${worktree} of branch ${branch} in place after its branch landed: ${why}. Remove it with ...`
/// ```
pub(crate) fn words_of(
    worktree: &Path,
    branch: &str,
    why: &str,
) -> String {
    let operand: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(
        worktree.as_os_str().as_encoded_bytes(),
    );
    return format!(
        "{PREFIX}the commit service left the worktree {} of branch {} in place though its branch landed: {}. Remove it with `git worktree remove {operand}` when nothing there is yours.",
        worktree.display(),
        branch,
        trim_reason(why)
    );
}

/// What:
///  The line about each leftover registration that has not been said yet,
///  recorded for the next command and answered for the log.
///  A leftover is an unlocked registration whose record names no folder.
/// Why:
///  It keeps no other worktree,
///  so nothing else would ever mention it;
///  one line once names it and the commands that clear it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const line of leftoverRegistrationsSaidOnce(commonDir)) log(line);
/// ```
pub(crate) fn leftover_registrations_said_once(common_dir: &Path) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    // What:     `unwrap_or_default()` takes the list out of a success and answers an empty list for a failure.
    // Why:      a listing that fails keeps worktrees in its own words; there is no leftover to name then.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let untold = []; try { untold = registrationsWhoseWorktreeCannotBeTold(commonDir); } catch {}
    // ```
    for one in registrations_whose_worktree_cannot_be_told(common_dir).unwrap_or_default() {
        // What:     `continue` goes to the next registration.
        // Why:      Git keeps a locked one, and a stray file in the folder is no registration to speak of.
        if !one.admin.is_dir() || one.admin.join("locked").exists() {
            continue;
        }
        let said: PathBuf = one.admin.join(LEFTOVER_SAID);
        // What:     `if let Some(folder) = ..` runs the block when the path has a parent; the writer refuses a file
        //           that is already there with the `AlreadyExists` kind.
        // Why:      that refusal is what makes the line said once, with no lock between two sweeps. Any other failure
        //           leaves the line said again by a later sweep, which is better than never.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { writeFileSync(said, '', { flag: 'wx' }); } catch (error) { if (error.code === 'EEXIST') continue; }
        // ```
        if let Some(folder) = said.parent() {
            let _made: std::io::Result<()> = create_private_directory_all(folder);
        }
        if write_private_file_unsynced(said.as_path(), b"")
            .is_err_and(|error| return error.kind() == std::io::ErrorKind::AlreadyExists)
        {
            continue;
        }
        let line: String = format!(
            "the worktree registration {} names no worktree (the record of its folder {}), so it keeps no other worktree from being removed. If its folder still stands, `git worktree repair <folder>` writes the record again; otherwise `git worktree prune` forgets it, with every commit only it names (`git worktree prune --dry-run --verbose` lists what would go).",
            one.admin.display(),
            one.cause
        );
        // What:     the record of this line in the directory every command shows once.
        // Why:      the service's log is not where a person looks.
        let directory: PathBuf = kept_notice_directory(common_dir);
        let record: PathBuf = directory.join(format!(
            "leftover-{}{RECORD_SUFFIX}",
            fnv_hex(one.admin.display().to_string().as_str())
        ));
        let written: std::io::Result<()> = create_private_directory_all(directory.as_path())
            .and_then(|()| {
                return write_private_file_unsynced(
                    record.as_path(),
                    format!("{LEFTOVER_MAGIC}{PREFIX}{line}\n").as_bytes(),
                );
            });
        // What:     `if let Err(error) = ..` runs only for a failed write.
        // Why:      the line still goes to the log below, with what kept it from the person.
        if let Err(error) = written {
            lines.push(format!(
                "the notice about a leftover registration could not be written ({error})"
            ));
        }
        lines.push(line);
    }
    return lines;
}

/// What:
///  The words one record stands for,
///  or nothing when this release did not write it.
/// Why:
///  A record is either a kept worktree's or a leftover registration's,
///  and both are claimed and shown the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordsIn(text: string): string | undefined;
/// ```
fn words_in(text: &str) -> Option<String> {
    // What:     `if let Some(line) = text.strip_prefix(..)` runs the block when the text starts with that line.
    // Why:      a leftover record holds its words ready.
    if let Some(line) = text.strip_prefix(LEFTOVER_MAGIC) {
        return Some(line.trim_end_matches('\n').to_owned());
    }
    let (worktree, branch, why) = parse_record(text)?;
    return Some(words_of(worktree.as_path(), branch.as_str(), why.as_str()));
}

/// The reason without the trailing sentence break a caller may have given it.
fn trim_reason(why: &str) -> &str {
    return why.trim_end_matches(['.', ' ']);
}

/// What:
///  Write the record that this worktree was kept,
///  with its branch and the reason,
///  or finish over the record that already says it.
/// Why:
///   The words are made when the notice is shown,
/// so the record holds what was decided and not a sentence about a repository that has moved on,
///  and a write that fails says so,
///  because the caller logs it and the person is otherwise never told.
///  A removal of one worktree runs more than once,
///  so the name the record takes may already hold one:
///  the same three facts twice are one statement,
///  and a record that says something else is the words of a removal nobody has read yet,
///  which this write never replaces
///  (issue 6686).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recordKeptWorktree(commonDir, { worktree, branch, why });
/// ```
///
/// # Errors
///
/// The words for a directory that cannot be made,
/// a record that cannot be written,
/// and a record that already says something else,
/// which names both statements.
pub fn record_kept_worktree(
    common_dir: &Path,
    worktree: &Path,
    branch: &str,
    why: &str,
) -> Result<(), String> {
    let directory: PathBuf = kept_notice_directory(common_dir);
    if let Err(error) = create_private_directory_all(directory.as_path()) {
        return Err(format!("creating the notice directory failed: {error}"));
    }
    let path: PathBuf = directory.join(record_name(worktree));
    let text: String = format!(
        "{MAGIC}\n{WORKTREE_FIELD}{}\n{BRANCH_FIELD}{branch}\n\n{why}\n",
        worktree.display()
    );
    return match write_private_file_unsynced(path.as_path(), text.as_bytes()) {
        Ok(()) => Ok(()),
        // The publish is exclusive, so a name another writer holds answers with the system's own `AlreadyExists`: what
        //  stands there is read and compared, never removed and written over.
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            settle_over_the_record_at(path.as_path(), worktree, branch, why)
        }
        Err(error) => Err(format!("writing the notice failed: {error}")),
    };
}

/// What:
///  Whether the record that already holds `path` says what this removal would have written,
///  or the refusal that names both statements.
/// Why:
///  A removal of one worktree runs more than once,
///  and the record is the only thing a person reads about a worktree that stayed,
///  so a second removal finishes where the record already says the same thing,
///  and leaves the record that says something else as it is:
///  the words a person has not read yet are the whole of what their decision rests on,
///  and a file this program did not write is not its own to replace either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// settleOverTheRecordAt(path, { worktree, branch, why }): void // throws when the record says something else
/// ```
fn settle_over_the_record_at(
    path: &Path,
    worktree: &Path,
    branch: &str,
    why: &str,
) -> Result<(), String> {
    let theirs: String = match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(path) {
        Ok(text) => text,
        Err(error) => {
            return Err(format!(
                "writing the notice failed: {} is taken by something this program cannot read as a record of its \
                 own ({error}), so it was left as it is and this removal's words are \"{}\"",
                path.display(),
                trim_reason(why)
            ));
        }
    };
    let Some((their_worktree, their_branch, their_why)) = parse_record(theirs.as_str()) else {
        return Err(format!(
            "writing the notice failed: {} is taken by a file that is no record of this program's, so it was left as \
             it is and this removal's words are \"{}\"",
            path.display(),
            trim_reason(why)
        ));
    };
    // The record's own text ends with the newline a reason of the caller's may already carry.
    if their_worktree.as_path() == worktree
        && their_branch == branch
        && their_why == why.trim_end_matches('\n')
    {
        return Ok(());
    }
    return Err(format!(
        "writing the notice failed: {} already holds the record of the worktree {} of branch {} left in place \
         because \"{}\", and this removal would have recorded the worktree {} of branch {branch} left in place \
         because \"{}\", so nothing was written over and the next command of this repository shows the record \
         that stands",
        path.display(),
        their_worktree.display(),
        their_branch,
        their_why,
        worktree.display(),
        trim_reason(why)
    ));
}

/// What:
///  The record's parts,
///  or nothing when the file is not one this release wrote.
/// Why:
///   A file that is not a record says nothing to a person,
///  and a reader that guessed would print another program's text as its own sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed = parseRecord(text); // {worktree, branch, why} | undefined
/// ```
pub(crate) fn parse_record(text: &str) -> Option<(PathBuf, String, String)> {
    let mut lines = text.splitn(5, '\n');
    if lines.next()? != MAGIC {
        return None;
    }
    let worktree: &str = lines.next()?.strip_prefix(WORKTREE_FIELD)?;
    let branch: &str = lines.next()?.strip_prefix(BRANCH_FIELD)?;
    if !lines.next()?.is_empty() {
        return None;
    }
    let why: &str = lines.next()?.trim_end_matches('\n');
    if why.is_empty() {
        return None;
    }
    return Some((PathBuf::from(worktree), branch.to_owned(), why.to_owned()));
}

/// What:
///  The kept-worktree records as lines the doctor prints,
///  read without claiming or removing any record.
/// Why:
///  A person asking why a finished worktree stayed reads the worktree,
///  its branch,
///  the file that kept it and the reason,
///  and the doctor changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// doctorKeptWorktreeLines(commonDir) // 'git monochromatic-git-policy-cli doctor: kept worktree: ...\n'
/// ```
pub(crate) fn doctor_kept_worktree_lines(common_dir: &Path) -> String {
    let Ok(listing) = std::fs::read_dir(kept_notice_directory(common_dir)) else {
        return String::new();
    };
    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in listing.flatten() {
        paths.push(entry.path());
    }
    paths.sort();
    let mut lines: String = String::new();
    for path in paths {
        let Some(file_name) = path.file_name() else {
            continue;
        };
        let name: String = file_name.to_string_lossy().into_owned();
        if !name.ends_with(RECORD_SUFFIX) || record_of_claim(name.as_str()).is_some() {
            continue;
        }
        let text: String = match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(path.as_path()) {
            Ok(text) => text,
            Err(_) => continue,
        };
        let Some((worktree, branch, why)) = parse_record(text.as_str()) else {
            continue;
        };
        lines.push_str(doctor_line(worktree.as_path(), branch.as_str(), why.as_str()).as_str());
    }
    return lines;
}

/// What:
///  One kept worktree's doctor line,
///  for the pending record and the retry record alike.
/// Why:
///  Doctor names every kept worktree with its reason each time it is asked,
///  also after a command consumed the notice.
///
pub(crate) fn doctor_line(
    worktree: &Path,
    branch: &str,
    why: &str,
) -> String {
    let words: String = words_of(worktree, branch, why);
    let body: &str = words.strip_prefix(PREFIX).unwrap_or(words.as_str());
    return format!("git monochromatic-git-policy-cli doctor: kept worktree: {body}\n");
}

/// What:
///  The records this repository holds,
///  oldest name first,
///  each claimed by this command so only one command shows it.
/// Why:
///   A record is shown once;
///  two commands that read it before either showed it must not both print it,
///  and the claim is the rename only one of them can win.
///  A claim its command abandoned is taken over,
///  so a killed command loses nothing.
///  Nothing is removed here:
///  the removal waits until the words are out,
///  which only the caller knows.
///  A directory that is not there is one failed look,
///  and it is the usual case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notices = keptWorktreeNotices(commonDir); // Notice[], each claimed
/// ```
pub fn kept_worktree_notices(common_dir: &Path) -> Vec<Notice> {
    let Ok(listing) = std::fs::read_dir(kept_notice_directory(common_dir)) else {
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
        // The record is read before it is claimed, so a file this program did not write is neither shown nor moved:
        // renaming it first and finding it unreadable would take something of the person's out of its own name.
        let Some(words) = words_of_file(path.as_path()) else {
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

/// What:
///  The words of the record at `path`,
///  or nothing when it is not one this release wrote.
/// Why:
///   A reader that moved the file first and found it unreadable would take a person's file out of its own name,
///  so the reading comes first and the claim after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = wordsOfFile(path); // string | undefined
/// ```
fn words_of_file(path: &Path) -> Option<String> {
    // A named pipe at a notice's name answers as unreadable at once instead of holding the command that shows notices.
    let text: String = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(path).ok()?;
    return words_in(text.as_str());
}

/// What:
///  The notice one claimed record stands for,
///  or nothing when it is not a record this release wrote.
/// Why:
///   A claimed file nothing can read is left where it is:
///  deleting it would take away a statement nobody has read,
///  and it costs one look per command until a person removes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notice = noticeAt(claimed); // Notice | undefined
/// ```
fn notice_at(claimed: &Path) -> Option<Notice> {
    let text: String = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(claimed).ok()?;
    let words: String = words_in(text.as_str())?;
    let record: PathBuf = claimed.with_file_name(record_of_claim(
        claimed.file_name()?.to_string_lossy().as_ref(),
    )?);
    return Some(Notice {
        record,
        claim: claimed.to_path_buf(),
        text: words,
    });
}

/// Notice controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_kept_notices_tests.rs"]
mod tests;
