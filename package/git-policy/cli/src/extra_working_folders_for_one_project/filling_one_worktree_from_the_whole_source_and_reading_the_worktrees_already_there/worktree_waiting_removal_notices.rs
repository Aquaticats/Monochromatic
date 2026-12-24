//! What:
//!  The notice that a removal waits for a commit service that sees every program:
//!  its record,
//!  the mark that it was written once,
//!  and its once-only reader.
//! Why:
//!  A service that cannot see every program removes nothing,
//!  and if no other service ever comes,
//!  the person has to hear of it,
//!  once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! tellOnce(commonDir, id, words);
//! for (const notice of waitingRemovalNotices(commonDir)) notice.show(stderr);
//! ```

/// Import the private file writer shared by every durable record.
/// What:
///  It creates the file and refuses one that is already there.
/// Why:
///  That refusal is how the mark says "told already".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(path, text, { flag: 'wx', mode: 0o600 });
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
/// Import the maker of private state folders.
/// What:
///  It makes every missing folder,
/// readable by the account alone.
/// Why:
///  The notices' folder may not exist yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(directory, { recursive: true, mode: 0o700 });
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
/// Import the reader that accepts only a plain record file.
/// What:
///  It never waits on a named pipe or a device.
/// Why:
///  A notice folder is a place another program can write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync(path, 'utf8');
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
/// Import the reader of kept directory names.
/// What:
///  It spells a path under the Git directory,
/// honouring the names an earlier release used.
/// Why:
///  Every notice folder is spelled this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pathForReading(commonDir, name);
/// ```
use crate::names_kept_from_the_earlier_release::moving_kept_files_to_the_new_names::kept_names_in_the_git_directories::path_for_reading;
/// Import the claim helpers that make a notice show once.
/// What:
///  A command renames a record to a name carrying itself before it prints it.
/// Why:
///  Two commands at once must not print one notice twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClaimToken, claim, takeOver } from './push_failure_notice_claimed_by_one_command';
/// ```
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_claimed_by_one_command::{
    ClaimToken,
    claim,
    claimed_by_a_live_command,
    record_of_claim,
    take_over,
};
/// Import the claimed notice the wrapper shows.
/// What:
///  `Notice` is the text with the record that is removed once it was printed.
/// Why:
///  The wrapper shows every notice through this one type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Notice } from './push_failure_notice_shown_then_removed';
/// ```
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_shown_then_removed::Notice;
/// Import the borrowed and the owned path.
/// What:
///  `Path` is borrowed and `PathBuf` owned.
/// Why:
///  Callers lend a directory and get new paths back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The folder under the common Git directory that holds these notices and marks.
const WAITING_DIRECTORY: &str = "monochromatic-git-policy-cli/removals-waiting-notices";
/// The first line of a record,
/// so another writer's file is never printed as this program's words.
const WAITING_MAGIC: &str = "monochromatic-git-policy-cli removal waits 1";
/// The end of a record's name,
/// which the claiming reader recognizes.
const NOTICE_SUFFIX: &str = ".txt";
/// The start of the name of the mark that one piece of work was told of.
const TOLD_PREFIX: &str = "told-";
/// The start of the name of a notice record.
const NOTICE_PREFIX: &str = "waiting-";

/// What:
///  Keep the words about one waiting piece of work for the next command,
///  unless that work was told of already.
///  `Result<(), String>`:
///  nothing on success,
///  else the words of what failed.
/// Why:
///  The service meets the same waiting work at every round and tells once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordWaitingRemoval(commonDir: string, id: string, words: string): void
/// ```
pub(crate) fn record_waiting_removal(
    common_dir: &Path,
    id: &str,
    words: &str,
) -> Result<(), String> {
    let directory: PathBuf = path_for_reading(common_dir, WAITING_DIRECTORY);
    // `if let Err(..)` handles only the failure.
    if let Err(error) = create_private_directory_all(directory.as_path()) {
        return Err(format!("creating the notice directory failed: {error}"));
    }
    // `format!` builds the two file names; `join` appends one to the folder.
    let mark: PathBuf = directory.join(format!("{TOLD_PREFIX}{id}"));
    // What: the mark is created and never overwritten; `b""` is an empty run of bytes.
    // Why:  "it is there already" means the person was told.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { writeFileSync(mark, '', { flag: 'wx' }); } catch (error) { if (error.code === 'EEXIST') return; }
    // ```
    match write_private_file_unsynced(mark.as_path(), b"") {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => return Ok(()),
        Err(error) => return Err(format!("marking the notice failed: {error}")),
    }
    let record: PathBuf = directory.join(format!("{NOTICE_PREFIX}{id}{NOTICE_SUFFIX}"));
    let text: String = format!("{WAITING_MAGIC}\n{words}\n");
    // `as_bytes` lends the text as bytes.
    if let Err(error) = write_private_file_unsynced(record.as_path(), text.as_bytes()) {
        // The mark goes, so a later round tries the notice again; `let _` drops the answer.
        let _removed = std::fs::remove_file(mark.as_path());
        return Err(format!("writing the notice failed: {error}"));
    }
    return Ok(());
}

/// What:
///  Drop the mark and the unshown notice of one piece of work.
/// Why:
///  Work a service has settled waits for nothing,
///  and the same work queued anew may be told of again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forgetWaitingRemoval(commonDir: string, id: string): void
/// ```
pub(crate) fn forget_waiting_removal(
    common_dir: &Path,
    id: &str,
) {
    let directory: PathBuf = path_for_reading(common_dir, WAITING_DIRECTORY);
    // Either file is most often absent, and its absence is the wanted state.
    let _record =
        std::fs::remove_file(directory.join(format!("{NOTICE_PREFIX}{id}{NOTICE_SUFFIX}")));
    let _mark = std::fs::remove_file(directory.join(format!("{TOLD_PREFIX}{id}")));
}

/// What:
///  The unshown notices of waiting removals,
///  each claimed for this command.
///  `Vec<Notice>` is TS's `Notice[]`.
/// Why:
///  A wrapper command prints them once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitingRemovalNotices(commonDir: string): Notice[]
/// ```
pub(crate) fn waiting_removal_notices(common_dir: &Path) -> Vec<Notice> {
    // `let .. else` leaves early when there is no folder to list.
    let Ok(listing) = std::fs::read_dir(path_for_reading(common_dir, WAITING_DIRECTORY)) else {
        return Vec::new();
    };
    let token: ClaimToken = ClaimToken::of_this_command();
    let mut paths: Vec<PathBuf> = Vec::new();
    // `flatten` skips entries that could not be read.
    for entry in listing.flatten() {
        paths.push(entry.path());
    }
    paths.sort();
    let mut notices: Vec<Notice> = Vec::new();
    for path in paths {
        let Some(file_name) = path.file_name() else {
            continue;
        };
        // `to_string_lossy` makes text of a name that may not be; `into_owned` owns it.
        let name: String = file_name.to_string_lossy().into_owned();
        // A record a command claimed and then died with is taken over.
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
        if !name.ends_with(NOTICE_SUFFIX) {
            continue;
        }
        let Some(claimed) = claim(path.as_path(), &token) else {
            continue;
        };
        if let Some(notice) = notice_at(claimed.as_path()) {
            notices.push(notice);
        }
    }
    return notices;
}

/// What:
///  The notice a claimed record holds,
///  or nothing for a file that is no record of this program.
/// Why:
///  A claimed record is read the same way whether it was fresh or taken over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noticeAt(claimed: string): Notice | undefined
/// ```
fn notice_at(claimed: &Path) -> Option<Notice> {
    // `.ok()?` turns a failed read into "nothing" and returns it at once.
    let text: String = read_plain_text(claimed).ok()?;
    // `strip_prefix(..)?` leaves with nothing when the first line is not this program's.
    let words: &str = text
        .strip_prefix(WAITING_MAGIC)?
        .strip_prefix('\n')?
        .strip_suffix('\n')?;
    let record: PathBuf = claimed.with_file_name(record_of_claim(
        claimed.file_name()?.to_string_lossy().as_ref(),
    )?);
    // `Some(..)` is the present case; `to_path_buf` and `to_owned` copy what was borrowed.
    return Some(Notice {
        record,
        claim: claimed.to_path_buf(),
        text: words.to_owned(),
    });
}
