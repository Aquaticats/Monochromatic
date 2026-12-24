//! What:
//!  The notice that a leftover folder was removed,
//!  its record and its once-only reader.
//! Why:
//!  The service removes a leftover folder with no person waiting,
//!  so the next wrapper command says what went and why it could go.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! recordLeftoverRemoved(commonDir, item);
//! for (const notice of leftoverRemovedNotices(commonDir)) notice.show(stderr);
//! ```

/// Import the private file writer shared by every durable record.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
/// Import the directory maker for private state folders.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
/// Import the reader that accepts only a plain record file.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
/// Import the reader of kept directory names.
use crate::names_kept_from_the_earlier_release::moving_kept_files_to_the_new_names::kept_names_in_the_git_directories::path_for_reading;
/// Import the one hash used by the record's name.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::file_name_of_one_branch::fnv_hex;
/// Import the claim helpers that make a notice show once.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_claimed_by_one_command::{
    ClaimToken,
    claim,
    claimed_by_a_live_command,
    record_of_claim,
    take_over,
};
/// Import the claimed notice type the wrapper shows.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_shown_then_removed::Notice;
/// Import the queue record type.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
/// Import paths.
use std::path::{
    Path,
    PathBuf,
};

/// Directory under the common Git directory that holds the notices of leftover folders that were removed.
/// Why:
///  A later command of any worktree shows the statement once,
/// as it shows the notices of other removals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REMOVED_NOTICE_DIRECTORY = 'monochromatic-git-policy-cli/leftover-removed-notices';
/// ```
const REMOVED_NOTICE_DIRECTORY: &str = "monochromatic-git-policy-cli/leftover-removed-notices";

/// First line of every removed notice,
/// so a file another writer left there is never read as this program's statement.
const NOTICE_MAGIC: &str = "monochromatic-git-policy-cli leftover removed 1";

/// The end of a notice record's own name,
/// which the claiming reader recognizes.
const NOTICE_SUFFIX: &str = ".txt";

/// Prefix of every line this program prints.
const PREFIX: &str = "monochromatic-git-policy-cli: ";

/// What:
///  The directory that holds the notices of removed leftover folders of one repository.
/// Why:
///  A reader visits a Git directory this process may not have settled,
///  so the path is spelled through the reader of kept names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directory = pathForReading(commonDir, REMOVED_NOTICE_DIRECTORY);
/// ```
pub(crate) fn removed_notice_directory(common_dir: &Path) -> PathBuf {
    return path_for_reading(common_dir, REMOVED_NOTICE_DIRECTORY);
}

/// What:
///  The file name one leftover folder's removed notice is written under.
/// Why:
///  A path is what the notice is about,
///  and its digest is a name two folders never share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = `removed-${fnvHex(target)}.txt`;
/// ```
fn removed_record_name(target: &str) -> String {
    return format!("removed-{}{NOTICE_SUFFIX}", fnv_hex(target));
}

/// What:
///  The words a later command prints for one leftover folder that was removed.
/// Why:
///  The service removed the folder with no person waiting,
///  so the next command says what went and why it could go.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = `${PREFIX}the leftover folder ${target} ... was removed ...`;
/// ```
fn removed_words(target: &str) -> String {
    return format!(
        "{PREFIX}the leftover folder {target} of a landed worktree held no file outside main's ignore rules or the \
         bytes main holds at the same path, so it was removed."
    );
}

/// What:
///  Write the notice that one leftover folder was removed,
///  replacing an earlier notice of the same path.
/// Why:
///  The removal happened in the service,
///  and this record is where the next command learns of it.
///  A write that cannot be made costs the person that line and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordLeftoverRemoved(commonDir: string, item: WorkItem): void // throws the words of a write failure
/// ```
///
/// # Errors
///
/// The words for a notice directory or record that could not be written.
pub(crate) fn record_leftover_removed(
    common_dir: &Path,
    item: &WorkItem,
) -> Result<(), String> {
    return write_notice(
        common_dir,
        item.parent.as_str(),
        removed_words(item.parent.as_str()).as_str(),
    );
}

/// What:
///     keep one sentence about a folder a removal could not delete for the next command,
///     which prints it once.
///     `&Path` and not `&str`:
///     the caller holds a path.
/// Why:
///     A removal the service made has no person watching it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordLeftoverStays(commonDir: string, target: string, words: string): void // throws the words of a failure
/// ```
///
/// # Errors
///
/// The words for a notice directory or record that could not be written.
pub(crate) fn record_leftover_stays(
    common_dir: &Path,
    target: &Path,
    words: &str,
) -> Result<(), String> {
    // A notice is read as one line of words, so a reason that spans lines is joined.
    let one_line: String = words.replace('\n', " ");
    return write_notice(
        common_dir,
        target.display().to_string().as_str(),
        one_line.as_str(),
    );
}

/// What:
///     publish one notice about `target`,
///     replacing an earlier notice of the same path.
/// Why:
///     Both sentences about a leftover folder are kept and shown the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeNotice(commonDir: string, target: string, words: string): void
/// ```
fn write_notice(
    common_dir: &Path,
    target: &str,
    words: &str,
) -> Result<(), String> {
    // What: the directory the notice is kept in.
    // Why: it is made before the record's exclusive publish.
    // In TS you'd write (pseudocode):
    // ```ts
    // const directory = removedNoticeDirectory(commonDir);
    // ```
    let directory: PathBuf = removed_notice_directory(common_dir);
    if let Err(error) = create_private_directory_all(directory.as_path()) {
        return Err(format!(
            "the directory of leftover removal notices cannot be made ({error})"
        ));
    }
    // What: the notice's own path.
    // Why: one path has one notice.
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = join(directory, removedRecordName(target));
    // ```
    let record: PathBuf = directory.join(removed_record_name(target));
    // What: the record's text: magic, target, blank line, words.
    // Why: the reader checks the magic and prints the words.
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = `${NOTICE_MAGIC}\nworktree: ${target}\n\n${words}\n`;
    // ```
    let text: String = format!("{NOTICE_MAGIC}\nworktree: {target}\n\n{words}\n");
    // What: remove an earlier notice at this path before publishing the new one.
    // Why: a repeated removal of the same path is one statement, and the write is exclusive.
    // In TS you'd write (pseudocode):
    // ```ts
    // try { unlinkSync(record); } catch (e) { if (e.code !== 'ENOENT') return; }
    // ```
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
            "the notice {} of a removed leftover folder cannot be written ({error})",
            record.display()
        )),
    };
}

/// What:
///  The parts of one removed notice record:
///  the folder path and the words.
///  `Option<(String, String)>` is the pair or nothing when the file is not this program's record.
/// Why:
///  A reader that moved a file first and found it unreadable would take a person's file out of its own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseRemovedNotice(text: string): [worktree: string, words: string] | undefined
/// ```
fn parse_removed_notice(text: &str) -> Option<(String, String)> {
    let mut lines = text.splitn(5, '\n');
    if lines.next()? != NOTICE_MAGIC {
        return None;
    }
    let worktree: &str = lines.next()?.strip_prefix("worktree: ")?;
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
///  The notices this repository holds for removed leftover folders,
///  oldest name first,
///  each claimed by this command so only one command shows it.
/// Why:
///  A notice is shown once and goes only after its words are out,
///  and a claim left by a killed command is taken over when its holder is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notices = leftoverRemovedNotices(commonDir); // Notice[]
/// ```
pub(crate) fn leftover_removed_notices(common_dir: &Path) -> Vec<Notice> {
    // What: the directory's listing, or nothing when it is absent.
    // Why: a repository with no notice pays one failed open.
    // In TS you'd write (pseudocode):
    // ```ts
    // let listing; try { listing = readdirSync(directory); } catch { return []; }
    // ```
    let Ok(listing) = std::fs::read_dir(removed_notice_directory(common_dir)) else {
        return Vec::new();
    };
    // What: the token this command claims records under.
    // Why: two commands that read one notice must not both show it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const token = ClaimToken.ofThisCommand();
    // ```
    let token: ClaimToken = ClaimToken::of_this_command();
    // What: the paths of every entry, sorted by name.
    // Why: one order over records makes two commands show them alike.
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = [...listing].map((e) => e.path).sort();
    // ```
    let mut paths: Vec<PathBuf> = Vec::new();
    for entry in listing.flatten() {
        paths.push(entry.path());
    }
    paths.sort();
    // What: the notices this command holds a claim on.
    // Why: each is shown by the caller before its claim goes.
    // In TS you'd write (pseudocode):
    // ```ts
    // const notices = [];
    // ```
    let mut notices: Vec<Notice> = Vec::new();
    for path in paths {
        // What: the entry's own file name.
        // Why: the claim readers parse the name.
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = basename(path);
        // ```
        let Some(file_name) = path.file_name() else {
            continue;
        };
        let name: String = file_name.to_string_lossy().into_owned();
        // What: whether this entry is another command's claim.
        // Why: a live command's claim is left alone, and a dead one's is taken over.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (recordOfClaim(name) !== undefined) { if (claimedByALiveCommand(name)) continue; const taken = takeOver(path, token); if (taken) notices.push(noticeAt(taken)); continue; }
        // ```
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
        // What: whether this entry names a record.
        // Why: another file in the directory is left where it is.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!name.endsWith('.txt')) continue;
        // ```
        if !name.ends_with(NOTICE_SUFFIX) {
            continue;
        }
        // What: the text of the record, read before it is claimed.
        // Why: an unreadable file is not moved out of its own name.
        // In TS you'd write (pseudocode):
        // ```ts
        // let text; try { text = readPlainText(path); } catch { continue; }
        // ```
        let Ok(text) = read_plain_text(path.as_path()) else {
            continue;
        };
        // What: the parsed record.
        // Why: another program's file is not shown as this program's sentence.
        // In TS you'd write (pseudocode):
        // ```ts
        // const parsed = parseRemovedNotice(text); if (!parsed) continue;
        // ```
        let Some((_worktree, words)) = parse_removed_notice(text.as_str()) else {
            continue;
        };
        // What: this command's claim on the record.
        // Why: only one command shows a notice.
        // In TS you'd write (pseudocode):
        // ```ts
        // const claimed = claim(path, token); if (!claimed) continue;
        // ```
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
///  The notice one claimed removed record stands for,
///  or nothing when the file is not one this program wrote.
/// Why:
///  A claimed file nothing can read is left where it is,
///  because deleting it would take a statement nobody has read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noticeAt(claimed: string): Notice | undefined
/// ```
fn notice_at(claimed: &Path) -> Option<Notice> {
    let text: String = read_plain_text(claimed).ok()?;
    let (_worktree, words) = parse_removed_notice(text.as_str())?;
    let record: PathBuf = claimed.with_file_name(record_of_claim(
        claimed.file_name()?.to_string_lossy().as_ref(),
    )?);
    return Some(Notice {
        record,
        claim: claimed.to_path_buf(),
        text: words,
    });
}
