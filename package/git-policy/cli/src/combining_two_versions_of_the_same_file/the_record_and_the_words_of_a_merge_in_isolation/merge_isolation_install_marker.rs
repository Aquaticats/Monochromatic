//! What:
//!  The sibling marker that says an install of one merge record began and has not finished,
//!  and whether that record's writer leaves it.
//! Why:
//!  Git's fast-forward and `read-tree -u` write worktree files before the index,
//!  so a worktree file over the branch's old entry is only this install's when the marker stood before it;
//!  a held commit's own file has no marker,
//!  and a record left by 0.6.1-alpha.148 has no marker and is judged as that release judged it.
//!  It lives beside the journal so the journal stays inside the package's code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const installingMarker = (record: string) => record.replace(/\.json$/, '.installing');
//! ```

/// Exclusive private files and directories.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
/// The plain-file reader and its bound.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
/// The compact JSON reader and the schema version constant.
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::{
    decode_fatal,
    parse_object,
};
/// Borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// The extension of the sibling that says an install of this record began and has not finished.
const INSTALL_MARKER_SUFFIX: &str = "installing";

/// The extension of the sibling that says an install of this record is being put back.
const PUT_BACK_MARKER_SUFFIX: &str = "putting-back";

/// The record field that says its writer places the install marker before its first write.
/// Why:
///  The record schema stays version 5,
/// which 0.6.1-alpha.148 reads and ignores unknown fields of;
///  a record without this field is one that release wrote and is judged as that release judged it.
pub(crate) const INSTALL_MARKER_FIELD: &str = "installMarker";

/// What:
///  The sibling file that says the install of this record began and has not finished.
/// Why:
///   Git's fast-forward and `read-tree -u` write worktree files before the index,
///  so a worktree file over the branch's old entry is only this install's when the marker was placed before it;
///  a held commit's own uncommitted file has no marker beside its record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const installingMarker = (record: string) => record.replace(/\.json$/, '.installing');
/// ```
pub(crate) fn install_marker(record: &Path) -> PathBuf {
    return record.with_extension(INSTALL_MARKER_SUFFIX);
}

/// What:
///  Mark that the install of this record is about to make its first write.
/// Why:
///  Recovery reads whether this marker stands to tell a killed install from a held commit's own file;
///  writing it before the first write leaves it standing for every kill after that instant,
///  and making it idempotent lets two commands share one record's marker as they already share its finish marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(dirname(record), { recursive: true, mode: 0o700 }); writeFileExclusiveNoWait(installMarker(record), new Uint8Array());
/// ```
pub(crate) fn mark_install_started(record: &Path) -> std::io::Result<()> {
    if let Some(directory) = record.parent() {
        match create_private_directory(directory) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    return match write_private_file_unsynced(install_marker(record).as_path(), b"") {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(error),
    };
}

/// What:
///  Whether the install of this record began and has not finished.
/// Why:
///  A worktree file holding the merge's content over the branch's old index entry is evidence only while this stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// existsSync(installMarker(record))
/// ```
pub(crate) fn install_marker_exists(record: &Path) -> bool {
    return install_marker(record).exists();
}

/// What:
///  Take the install marker away once the install is whole or everything is put back.
/// Why:
///  A marker that outlived its install would make a later held commit's file look like this merge's work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { rmSync(installMarker(record)) } catch {}
/// ```
pub(crate) fn clear_install_marker(record: &Path) {
    let _removed: Result<(), _> = std::fs::remove_file(install_marker(record));
}

/// What:
///  The sibling file that says the install of this record is being put back.
/// Why:
///  A kill during the putting back leaves a state recovery must finish as a putting back,
///  never read as a new install or as nothing installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const puttingBackMarker = (record: string) => record.replace(/\.json$/, '.putting-back');
/// ```
pub(crate) fn put_back_marker(record: &Path) -> PathBuf {
    return record.with_extension(PUT_BACK_MARKER_SUFFIX);
}

/// What:
///  Mark that the putting back of this record's install is about to make its first write.
/// Why:
///  Recovery reads this marker to finish the putting back,
///  including restoring captured edits,
///  before any lock wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeExclusive(puttingBackMarker(record), new Uint8Array());
/// ```
pub(crate) fn mark_put_back_started(record: &Path) -> std::io::Result<()> {
    if let Some(directory) = record.parent() {
        match create_private_directory(directory) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    return match write_private_file_unsynced(put_back_marker(record).as_path(), b"") {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(error) => Err(error),
    };
}

/// Whether the install of this record is being put back.
pub(crate) fn put_back_marker_exists(record: &Path) -> bool {
    return put_back_marker(record).exists();
}

/// Take the putting-back marker away once the install is wholly put back.
pub(crate) fn clear_put_back_marker(record: &Path) {
    let _removed: Result<(), _> = std::fs::remove_file(put_back_marker(record));
}

/// What:
///  Whether this record names a writer of this release that places the install marker before its first write.
/// Why:
///   A record left by 0.6.1-alpha.148 has schema version 5 and no such field;
///  such a record is judged as alpha.148 judged it,
///  never as one that did not begin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseRecord(readFileSync(record)).installMarker === true
/// ```
pub(crate) fn record_uses_install_marker(record: &Path) -> bool {
    let Ok(bytes) = read_plain_file(record, SMALL_FILE_LIMIT) else {
        return false;
    };
    let Some(map) = decode_fatal(bytes.as_slice()).and_then(parse_object) else {
        return false;
    };
    return map
        .get(INSTALL_MARKER_FIELD)
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
}

/// What:
///  Whether a worktree file holding the merge's content may be evidence that its install began.
/// Why:
///  A record written by this release needs the marker to stand;
///  one left by 0.6.1-alpha.148,
///  which has no marker and no word that its writer places none,
///  keeps that release's rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const worktreeMayBeEvidence = (record) => !recordUsesInstallMarker(record) || installMarkerExists(record);
/// ```
pub(crate) fn worktree_file_may_be_evidence(record: &Path) -> bool {
    return !record_uses_install_marker(record) || install_marker_exists(record);
}
