//! What:
//!  The record of a proof-refused clone the service could not settle,
//!  the rule that the next wrapper command shows it once,
//!  and the marker that keeps the same slot from saying it again.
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
            b"shown\n",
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
///  Record that the proof for one slot's settling clone could not be given,
///  unless this slot's reason was already shown.
/// Why:
///  The words are written when the notice is made,
///  and a second service pass over the same slot leaves the standing notice
///  or the shown marker as it is:
///  one reason is said once.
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
    if shown_path.exists() {
        return Ok(());
    }
    let path: PathBuf = folder.join(notice_name(slot));
    let words: String = format!("monochromatic-git-policy-cli: {sentence}\n");
    return match write_private_file_unsynced(path.as_path(), words.as_bytes()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(format!("writing the settling notice failed: {error}")),
    };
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
