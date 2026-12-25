//! What:
//!  The record of a proof-refused clone the service could not settle,
//!  the rule that the next wrapper command shows it once,
//!  and the marker that keeps the same clone from saying it again.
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
/// Import where the records of a given-up clone are kept.
/// What:
///     `given_up_folder` answers the folder that holds one folder for each clone an add gave up.
/// Why:
///     A notice about such a clone has no binding among the slots' own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { givenUpFolder } from './given_up_clone_records';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::given_up_folder;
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
/// Import the reader of a slot's binding and the words it is made of.
/// What:
///     `read_binding` reads the record one slot's add wrote,
///     `Phase` and `SettleReason` are the closed lists of states it names.
/// Why:
///     A notice stands only as long as the binding says its clone is settling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readBinding, Phase, SettleReason } from './binding';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::{
    Phase,
    SettleReason,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::read_binding;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    home_folder,
};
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
        let _shown: Result<(), std::io::Error> =
            write_private_file_unsynced(self.shown_path.as_path(), self.words.as_bytes());
        let _removed: std::io::Result<()> = std::fs::remove_file(self.path.as_path());
        return Ok(());
    }
}

/// The folder that holds one repository's settling notices.
pub(crate) fn settling_notice_folder(common_dir: &Path) -> PathBuf {
    return wrapper_folder(common_dir).join(NOTICES_FOLDER);
}

/// What:
///     The word that names one clone in a notice's file name:
///     its GUID,
///     or the add's nonce for a record that names no clone.
///     `match` takes the two variants of an `Option` apart.
/// Why:
///     A dataset name is used again by the next add at a slot and a GUID never is,
///     so a mark made for one clone says nothing about the next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theCloneOf = (record) => record.cloneGuid?.toString() ?? record.nonce;
/// ```
fn the_clone_of(record: &BindingRecord) -> String {
    return match record.clone_guid {
        Some(guid) => guid.file_name(),
        // `String::from` copies the borrowed nonce into owned text.
        None => String::from(record.nonce.as_str()),
    };
}

/// The notice file's name for one clone of one slot.
fn notice_name(
    slot: &str,
    clone: &str,
) -> String {
    return format!("{slot}.{clone}{NOTICE_SUFFIX}");
}

/// The shown marker's name for one clone of one slot.
fn shown_name(
    slot: &str,
    clone: &str,
) -> String {
    return format!("{slot}.{clone}{SHOWN_SUFFIX}");
}

/// What:
///     Whether the slot's binding is still the proof settle of that clone.
/// Why:
///     Only an absent binding,
///     or one that reads as something else,
///     ends a settling:
///     a binding that cannot be read keeps its notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theSettlingStillStands(commonDir, slot, clone): boolean
/// ```
fn the_settling_still_stands(
    common_dir: &Path,
    slot: &str,
    clone: &str,
) -> bool {
    // A clone an add gave up is noticed under the name its records are filed under,
    // and its notice stands while those records do.
    let given_up: PathBuf = given_up_folder(common_dir).join(slot);
    // `is_ok` answers whether the question about the name succeeded.
    if std::fs::symlink_metadata(given_up.join(binding_name(slot))).is_ok() {
        return true;
    }
    let home: PathBuf = home_folder(common_dir);
    // `symlink_metadata` asks about the name itself; `if let Err(error)` runs only when it cannot.
    if let Err(error) = std::fs::symlink_metadata(home.join(binding_name(slot)))
        && error.kind() == std::io::ErrorKind::NotFound
    {
        return false;
    }
    // `match` takes the read record or the refusal.
    return match read_binding(home.as_path(), slot) {
        Ok(record) => {
            record.phase == Phase::Settling
                && record.settle_reason == Some(SettleReason::Proof)
                && the_clone_of(&record) == clone
        }
        Err(_unreadable) => true,
    };
}

/// What:
///     Remove every notice and mark whose settling has ended.
/// Why:
///     The service,
///     the settling command,
///     `git worktree remove` and a new add each end a settling,
///     and a process can die between ending it and clearing its notice.
///     Asking the binding itself covers all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endTheNoticesOfEndedSettlings(commonDir): void
/// ```
pub(crate) fn end_the_notices_of_ended_settlings(common_dir: &Path) {
    let folder: PathBuf = settling_notice_folder(common_dir);
    // `let Ok(x) = ... else` leaves when there is no folder to list.
    let Ok(entries) = std::fs::read_dir(folder.as_path()) else {
        return;
    };
    // `.flatten()` skips the entries that could not be read.
    for listed in entries.flatten() {
        let name = listed.file_name();
        let Some(text) = name.to_str() else {
            continue;
        };
        // `.or(...)` takes the second ending when the first is not there.
        let Some(stem) = text
            .strip_suffix(NOTICE_SUFFIX)
            .or(text.strip_suffix(SHOWN_SUFFIX))
        else {
            continue;
        };
        // `.rsplit_once('.')` cuts at the last dot: a slot's name may hold dots, a clone's word none.
        // `match` takes the two halves when there is a dot.
        let stands: bool = match stem.rsplit_once('.') {
            Some((slot, clone)) => the_settling_still_stands(common_dir, slot, clone),
            None => false,
        };
        if !stands {
            let _removed: std::io::Result<()> = std::fs::remove_file(folder.join(&name));
        }
    }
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
    record: &BindingRecord,
    sentence: &str,
) -> Result<(), String> {
    let folder: PathBuf = settling_notice_folder(common_dir);
    if let Err(error) = create_private_directory_all(folder.as_path()) {
        return Err(format!(
            "creating the settling notice folder failed: {error}"
        ));
    }
    let clone: String = the_clone_of(record);
    let shown_path: PathBuf = folder.join(shown_name(slot, clone.as_str()));
    // Where this pass's words belong: over the shown marker once a person was told, else in the notice.
    let path: PathBuf = if shown_path.exists() {
        shown_path
    } else {
        folder.join(notice_name(slot, clone.as_str()))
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
///  The sentence the service last recorded for the clone one binding names,
///  whether or not a person has been shown it,
///  or nothing when none is recorded.
///  `Option<String>` is a string or nothing.
/// Why:
///  `doctor` says why a clone is still there in the notice's own words,
///  and only reads:
///  it takes no notice and writes no marker.
///  It asks what every other reader asks,
///  whether the binding is still the proof settle of that clone,
///  and removes nothing when it is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keptSettlingSentence(commonDir: string, slot: string, record: Binding): string | undefined
/// ```
pub(crate) fn kept_settling_sentence(
    common_dir: &Path,
    slot: &str,
    record: &BindingRecord,
) -> Option<String> {
    // A clone that is not settling a refused proof has no sentence: what stands is an ended settling's.
    if record.phase != Phase::Settling || record.settle_reason != Some(SettleReason::Proof) {
        return None;
    }
    let folder: PathBuf = settling_notice_folder(common_dir);
    let clone: String = the_clone_of(record);
    // The standing notice first, then the marker a shown one left.
    for name in [
        notice_name(slot, clone.as_str()),
        shown_name(slot, clone.as_str()),
    ] {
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
    // A person is never told of a settling that has ended.
    end_the_notices_of_ended_settlings(common_dir);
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
        let Some(stem) = text.strip_suffix(NOTICE_SUFFIX) else {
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
            // The mark stands under the same slot and clone as its notice.
            shown_path: folder.join(format!("{stem}{SHOWN_SUFFIX}")),
            words,
        });
    }
    return notices;
}
