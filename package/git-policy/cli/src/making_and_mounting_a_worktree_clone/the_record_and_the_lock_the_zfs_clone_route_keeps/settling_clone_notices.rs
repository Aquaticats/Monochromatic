//! What:
//!  The record of a proof-refused clone the service could not settle,
//!  the rule that the next wrapper command shows it once,
//!  and the marker that keeps the same slot from saying it again.
//!  The marker keeps the words,
//!  so `doctor` reads why a clone is still there after the person was told once.
//! Why:
//!  The service runs with nobody watching,
//!  so a reason printed only there would reach no person;
//!  the next command in the repository prints it on standard error instead,
//!  like the notice of a worktree a removal kept.
//!  A service pass runs again on its own schedule,
//!  so the shown marker survives the notice's removal:
//!  the reason is said once,
//!  not once per pass.
//!  A command whose output a program reads shows none and takes none,
//!  because its caller wires these notices only where a person reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! recordSettlingCloneNotice(commonDir, slot, words);
//! for (const notice of settlingCloneNotices(commonDir)) notice.show(stderr);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::wrapper_folder;
/// Import the writer that replaces a record in one step.
/// What:
///     `replace_private_file` writes beside the file and renames over it,
///     for the account alone.
/// Why:
///     A later pass states its reason over an earlier one,
///     and a command reading meanwhile sees one of them whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { replacePrivateFile } from './private-storage';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
/// Import the reader that never waits on anything but a plain file.
/// What:
///     `read_plain_text` opens without blocking,
///     checks the type and reads to a bound.
/// Why:
///     A notice is read while a person's command waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readPlainText } from './plain-file';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
use std::io::Write;
use std::path::{
    Path,
    PathBuf,
};

/// The folder under the wrapper's own Git-directory folder that holds the notices.
const NOTICES_FOLDER: &str = "settling-clone-notices";

/// The end of a notice record's name.
const NOTICE_SUFFIX: &str = ".settling-notice";

/// The end of the marker left once a notice was shown.
const SHOWN_SUFFIX: &str = ".settling-notice-shown";

/// What a notice starts with,
/// ahead of the sentence itself.
const PROGRAM_PREFIX: &str = "monochromatic-git-policy-cli: ";

/// What:
///  One notice a wrapper command shows and then removes.
/// Why:
///  The notice file carries the words a person reads,
///  and the shown marker is written only after the words reached the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SettlingCloneNotice = { path; shownPath; words };
/// ```
pub struct SettlingCloneNotice {
    path: PathBuf,
    shown_path: PathBuf,
    words: String,
}

impl SettlingCloneNotice {
    /// What:
    ///  Print the notice's words,
    ///  remove it,
    ///  and leave the marker that keeps it said once.
    /// Why:
    ///  A notice removed before its words reached the person would be silence,
    ///  so the marker is written only after the write succeeded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// notice.show(stderr);
    /// ```
    ///
    /// # Errors
    /// The terminal refused the words or the record could not be removed.
    pub fn show(
        &self,
        out: &mut impl Write,
    ) -> std::io::Result<()> {
        out.write_all(self.words.as_bytes())?;
        out.flush()?;
        let _shown: Result<(), std::io::Error> = write_private_file_unsynced(
            self.shown_path.as_path(),
            self.words.as_bytes(),
        );
        let _removed: std::io::Result<()> = std::fs::remove_file(self.path.as_path());
        return Ok(());
    }
}

/// The folder that holds one repository's settling notices.
pub(crate) fn settling_notice_folder(common_dir: &Path) -> PathBuf {
    return wrapper_folder(common_dir).join(NOTICES_FOLDER);
}

/// The notice file's name for one slot.
fn notice_name(slot: &str) -> String {
    return format!("{slot}{NOTICE_SUFFIX}");
}

/// The shown marker's name for one slot.
fn shown_name(slot: &str) -> String {
    return format!("{slot}{SHOWN_SUFFIX}");
}

/// What:
///  Record why the proof for one slot's settling clone could not be given.
/// Why:
///  A slot whose reason was already shown gets no second notice:
///  the new words go into the shown marker,
///  where `doctor` reads them.
///  Otherwise they become the standing notice.
///  Either way the record holds the last pass's reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordSettlingCloneNotice(commonDir, slot, sentence);
/// ```
///
/// # Errors
/// The folder cannot be made or the notice cannot be written.
pub(crate) fn record_settling_clone_notice(
    common_dir: &Path,
    slot: &str,
    sentence: &str,
) -> Result<(), String> {
    let folder: PathBuf = settling_notice_folder(common_dir);
    if let Err(error) = create_private_directory_all(folder.as_path()) {
        return Err(format!("creating the settling notice folder failed: {error}"));
    }
    let shown_path: PathBuf = folder.join(shown_name(slot));
    // Where this pass's words belong: over the shown marker once a person was told, else in the notice.
    let path: PathBuf = if shown_path.exists() {
        shown_path
    } else {
        folder.join(notice_name(slot))
    };
    // What:     `format!` builds the line, the program's name ahead of the sentence.
    // Why:      The notice is printed as it stands.
    let words: String = format!("{PROGRAM_PREFIX}{sentence}\n");
    // What:     `replace_private_file` puts these bytes in place of whatever stood there.
    //           `.as_bytes()` views the text as raw bytes.
    // Why:      A first pass makes the record and a later one brings it up to date.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // replacePrivateFile(path, words);
    // ```
    return match replace_private_file(path.as_path(), words.as_bytes()) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!("writing the settling notice failed: {error}")),
    };
}

/// What:
///  The sentence the service last recorded for one slot,
///  whether or not a person has been shown it,
///  or nothing when none is recorded.
///  `Option<String>` is a string or nothing.
/// Why:
///  `doctor` says why a clone is still there in the notice's own words,
///  and only reads:
///  it takes no notice and writes no marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keptSettlingSentence(commonDir: string, slot: string): string | undefined
/// ```
pub(crate) fn kept_settling_sentence(
    common_dir: &Path,
    slot: &str,
) -> Option<String> {
    let folder: PathBuf = settling_notice_folder(common_dir);
    // The standing notice first, then the marker a shown one left.
    for name in [notice_name(slot), shown_name(slot)] {
        // What:     `let Ok(..) = .. else` takes the text out, or goes on to the next name.
        // Why:      A missing file or anything but a plain file holds no sentence.
        let Ok(words) = read_plain_text(folder.join(name).as_path()) else {
            continue;
        };
        // What:     `.strip_prefix` answers the rest of the text, or nothing where it starts otherwise.
        //           `.trim_end()` drops the closing line feed.
        // Why:      The caller places the sentence inside a line of its own.
        if let Some(sentence) = words.strip_prefix(PROGRAM_PREFIX) {
            // `Some` is "a value is here"; `.to_string()` copies the slice into owned text.
            return Some(sentence.trim_end().to_string());
        }
    }
    // Nothing is recorded for this slot.
    return None;
}

/// What:
///  Every standing notice a wrapper command in this repository shows next.
/// Why:
///  Each record is one slot's sentence,
///  already worded when the service left it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notices = settlingCloneNotices(commonDir);
/// ```
pub fn settling_clone_notices(common_dir: &Path) -> Vec<SettlingCloneNotice> {
    let folder: PathBuf = settling_notice_folder(common_dir);
    let entries = match std::fs::read_dir(folder.as_path()) {
        Ok(listed) => listed,
        Err(_missing) => return Vec::new(),
    };
    let mut names: Vec<std::ffi::OsString> = Vec::new();
    for listed in entries.flatten() {
        names.push(listed.file_name());
    }
    names.sort();
    let mut notices: Vec<SettlingCloneNotice> = Vec::new();
    for name in names {
        let Some(text) = name.to_str() else {
            continue;
        };
        let Some(slot) = text.strip_suffix(NOTICE_SUFFIX) else {
            continue;
        };
        let path: PathBuf = folder.join(&name);
        // What:     `read_plain_text` answers the text of a plain file, or an error for anything else.
        // Why:      Opening a named pipe under this name would wait for a writer that may never come,
        //           and this runs in front of a person's command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const words = readPlainText(path);
        // ```
        let Ok(words) = read_plain_text(path.as_path()) else {
            continue;
        };
        notices.push(SettlingCloneNotice {
            path,
            shown_path: folder.join(shown_name(slot)),
            words,
        });
    }
    return notices;
}

/// What:
///  Remove the notice and the shown marker of one slot once its clone settled.
/// Why:
///  The marker belongs to the settling state,
///  so a later add at the same slot starts with no reason said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// forgetSettlingCloneNotice(commonDir, slot);
/// ```
pub(crate) fn forget_settling_clone_notice(
    common_dir: &Path,
    slot: &str,
) {
    let folder: PathBuf = settling_notice_folder(common_dir);
    let _notice: std::io::Result<()> = std::fs::remove_file(folder.join(notice_name(slot)));
    let _shown: std::io::Result<()> = std::fs::remove_file(folder.join(shown_name(slot)));
}
