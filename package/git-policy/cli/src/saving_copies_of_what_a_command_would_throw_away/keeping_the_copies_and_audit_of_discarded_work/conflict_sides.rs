//! What:
//!  The operation in progress,
//! the paths the index marks as unmerged,
//! and the directory a set-aside file is put in beside the audit log.
//! Why:
//!  The reading of the operation and of the conflicted set decides what a refusal may claim,
//!  and the same-second rule decides whether a second save lands on the first one's folder;
//!  a folder that is silently lost is work a person was told was kept.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const place = await freshSavedDirectory(commonDir, milliseconds); // <discarded>/2026-11-02T14-01-07
//! ```

/// Where the copies live,
/// below the common Git directory.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::where_discarded_copies_live::SAVED_DIRECTORY;
/// The private directories a save is made of.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::{
    create_private_directory,
    create_private_directory_all,
};
/// The ISO form a save's directory name is taken from.
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::format_iso_milliseconds;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// The name of a directory for copies made at `milliseconds`:
/// `2026-11-02T14-01-07`.
fn stamp(milliseconds: i64) -> String {
    let mut name: String = String::new();
    for each in format_iso_milliseconds(milliseconds).chars().take(19) {
        name.push(if each == ':' { '-' } else { each });
    }
    return name;
}

/// Create the directory for this invocation's copies,
/// never one that exists:
/// a second invocation in the same second gets a numbered sibling,
/// so no copy overwrites another.
fn fresh_directory(
    saved_root: &Path,
    name: &str,
) -> std::io::Result<PathBuf> {
    create_private_directory_all(saved_root)?;
    for number in 0_u32..1000 {
        let candidate: PathBuf = if number == 0 {
            saved_root.join(name)
        } else {
            saved_root.join(format!("{name}-{number}"))
        };
        match create_private_directory(candidate.as_path()) {
            Ok(()) => return Ok(candidate),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
    return Err(std::io::Error::other(
        "a thousand copies were saved in this second",
    ));
}

/// What:
///  A fresh directory for the files one invocation sets aside,
///  named for `milliseconds`.
/// Why:
///  The files must leave their old names without overwriting anything,
///  stay on the same file system for the rename,
///  and be cleared with the other discarded copies after the configured limits.
///  A directory that already exists is never reused,
///  so no copy overwrites another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function freshSavedDirectory(commonDir: string, milliseconds: number): string; // throws
/// ```
pub(crate) fn fresh_saved_directory(
    common_dir: &Path,
    milliseconds: i64,
) -> std::io::Result<PathBuf> {
    let saved_root: PathBuf = common_dir.join(SAVED_DIRECTORY);
    return fresh_directory(saved_root.as_path(), stamp(milliseconds).as_str());
}

/// The saved-copy folder's pieces and their refusals.
#[cfg(test)]
#[path = "conflict_sides_tests.rs"]
mod tests;
