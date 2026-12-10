//! What:
//!  The folder a command's saved copy goes into:
//!  the one record of a saved path,
//!  the failure a save reports,
//!  the directory named for the second a save was made in,
//!  and the age and size limits applied after it.
//! Why:
//!  A save keeps what the command that follows would otherwise discard,
//!  so the pieces that name the place sit in one file:
//!  the move of a nested Git repository a clean would delete
//!  (`discarded_nested_repository.rs`) names its directory here,
//!  and the pass that bounds the folder (`discarded_prune.rs`) is reached from here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const place = await freshSavedDirectory(commonDir, milliseconds); // <discarded>/2026-11-02T14-01-07
//! ```

use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discarded_prune::{
    directory_name_of,
    prune,
};
/// The limits of the folder of saved copies,
/// and the pass that applies them.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::reading_the_limits_of_the_saved_copies::discarded_prune_limits::Limits;
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discarded_prune_problems::Problem;
/// Where the copies live,
/// below the common Git directory.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::where_discarded_copies_live::SAVED_DIRECTORY;
/// The private directories a save is made of.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::{
    create_private_directory,
    create_private_directory_all,
};
/// The debug log that says what a save refused.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The ISO form a save's directory name is taken from.
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::format_iso_milliseconds;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// Module tag for diagnostics.
const TAG: &str = "saveFailure";

/// What:
///  One saved path:
///  the repository-relative name it had,
///  and the place the save put it,
///  or nothing when there was nothing there to save.
/// Why:
///   The notice and the audit line name both,
///  so a person reads which path went where,
///  and a path that was not in the worktree is still accounted for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SavedCopy = { path: string; savedTo: string | undefined };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SavedCopy {
    /// The repository-relative path.
    pub path: String,
    /// Where the copy is,
    /// or nothing when there was nothing there to save.
    pub saved_to: Option<PathBuf>,
}

/// What:
///  The failure a save reports:
///  the path or place it is about,
///  and the system's own words for what refused.
/// Why:
///   A save that cannot be made stops the command,
///  and the rejection names what the person has to free or move,
///  so the two are carried as text and nothing is guessed at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SaveFailure = { subject: string; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SaveFailure {
    /// The repository-relative path being saved,
    /// or the place the copies go
    ///  when none was reached.
    pub subject: String,
    /// The operating system's words,
    /// or what the subject is.
    pub reason: String,
}

impl SaveFailure {
    /// What:
    ///  A failure of the system on `subject`,
    ///  logged.
    /// Why:
    ///   The refusal and the debug log say the same two things,
    ///  so one call states them once and a person reading the log sees what the command said.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const failure = SaveFailure.io(place, error.message);
    /// ```
    pub fn io(
        subject: String,
        reason: String,
    ) -> SaveFailure {
        debug(TAG, &format!("fail closed: {subject}: {reason}"));
        return SaveFailure {
            subject,
            reason,
        };
    }
}

/// The name of a directory for copies made at `milliseconds`:
/// `2026-11-02T14-01-07`.
fn stamp(milliseconds: i64) -> String {
    let mut name: String = String::new();
    for each in format_iso_milliseconds(milliseconds).chars().take(19) {
        name.push(if each == ':' { '-' } else { each });
    }
    return name;
}

/// The sort key that puts the deepest directory first.
pub(crate) fn depth_deepest_first(path: &&PathBuf) -> std::cmp::Reverse<usize> {
    return std::cmp::Reverse(path.components().count());
}

/// Create the directory for this invocation's copies,
/// never one that exists:
/// a second invocation in the same second
///  gets a numbered sibling,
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
///  A fresh directory for the copies one invocation saves,
///  named for `milliseconds`.
/// Why:
///  The move of a nested Git repository a clean would delete names its place here,
///  beside the audit log the clean's own record goes in,
///  so each save names its place the same way and the age and size limits have one folder to prune.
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

/// What:
///  Applies the age and size limits to the folder of saved copies,
/// now that a new save is complete and durable,
/// and gives
///  the sentences for whatever the pass could not do (empty when it did all it should).
/// Why:
///   Pruning after the save,
/// never before,
/// means a kill while copying costs no older copy;
/// the directory just written is
///  never chosen,
/// whatever its name says.
/// Nothing waits on the pass (another pass holding the folder makes this one do
///  nothing),
/// and a failure of it never changes the verdict;
/// it is said in the notice,
/// so the person sees that the limits
///  did not apply and why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await pruneAfterSave(commonDir, copies, milliseconds, limits)
/// ```
pub fn prune_after_save(
    common_dir: &Path,
    copies: &[SavedCopy],
    milliseconds: i64,
    limits: Limits,
) -> String {
    let saved_root: PathBuf = common_dir.join(SAVED_DIRECTORY);
    let mut keep: Option<String> = None;
    for copy in copies {
        if let Some(place) = copy.saved_to.as_deref() {
            keep = directory_name_of(saved_root.as_path(), place);
            if keep.is_some() {
                break;
            }
        }
    }
    if keep.is_none() {
        return String::new();
    }
    let outcome = prune(common_dir, milliseconds, limits, keep.as_deref());
    return outcome.problems.iter().map(Problem::message).collect();
}

/// The saved-copy folder's pieces and their refusals.
#[cfg(test)]
#[path = "conflict_sides_tests.rs"]
mod tests;
