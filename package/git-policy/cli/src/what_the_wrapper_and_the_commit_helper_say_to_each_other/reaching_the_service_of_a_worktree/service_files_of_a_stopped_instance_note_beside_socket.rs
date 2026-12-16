//! What:
//!  The note an instance's service leaves beside its address:
//! the file name it has,
//! the folder the instance's own files live in,
//! and the two functions that write it.
//! Why:
//!  A unit instance is a hash of its worktree's own Git directory (`service_instance.rs`),
//! so once the worktree is gone the note is the one record of whose service this is:
//! the command that starts a service writes it,
//! and a sweep reads it back (`service_files_of_a_stopped_instance.rs`).
//! It stands in the folder the instance's own files live in,
//! beside the socket and beside the note that names the service's process,
//! which is the folder round A1 names under the runtime directory
//! (`service_instance.rs`'s `SOCKET_DIRECTORY`),
//! so the note is where a reader looks for the instance and not in a folder of the manager's.
//! The real path of the Git directory is written,
//! because the instance is a hash of it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await noteWorktree(runtimeDir, instance, gitDir); // writes <runtime>/<socket folder>/<instance>.git-dir
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records as path_bytes;
use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::GITDIR_HEX_PREFIX;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::SOCKET_DIRECTORY;
use std::path::{
    Path,
    PathBuf,
};

/// Tag used for diagnostics from these files.
/// The removals in `service_files_of_a_stopped_instance.rs` name the same tag,
/// so a line about one instance reads as one line about it.
pub(crate) const TAG: &str = "serviceFilesOfAnInstance";

/// The ending of the note file that names the Git directory of an instance's worktree.
pub const NOTE_ENDING: &str = ".git-dir";

/// The folder of the notes:
/// the folder this instance's own files live in,
/// under the runtime directory,
/// which is where its socket and its process note stand too.
/// A worktree that is gone is found from these files and from nothing else,
/// so the three of them live together.
pub const NOTES_FOLDER: &str = SOCKET_DIRECTORY;

/// The note file of an instance.
pub fn note_path(
    runtime_dir: &Path,
    instance: &str,
) -> PathBuf {
    return runtime_dir
        .join(NOTES_FOLDER)
        .join(format!("{instance}{NOTE_ENDING}"));
}

/// What:
///  Writes `text` to `path` through a temporary file beside it and a rename.
/// Why:
///   A reader never sees half a note,
/// and the rename is atomic,
///  so the last writer's whole text is the one a reader finds.
/// The temporary file is the writer's own:
/// a name two writers shared let one rename the other's file away and made that one's write fail
/// (the sixth review of issue 6293,
///  finding 4,
///  and the same shape in `real_git_record.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(`${path}.${process.pid}.${n}.writing`, text); renameSync(`${path}.${process.pid}.${n}.writing`, path);
/// ```
fn write_atomically(
    path: &Path,
    text: &str,
) -> std::io::Result<()> {
    // What: The path's own bytes with this write's number appended, as the file a reader never sees.
    // Why:  `OsString` keeps a path that is not text intact, which a formatted `String` would not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const temporary = `${path}.${process.pid}.${nextTemporaryNumber()}.writing`;
    // ```
    let mut named: std::ffi::OsString = path.as_os_str().to_owned();
    named.push(format!(
        ".{}.{}.writing",
        std::process::id(),
        next_temporary_number()
    ));
    // The temporary file this write publishes from.
    let temporary: PathBuf = PathBuf::from(named);
    std::fs::write(&temporary, text)?;
    // The rename's own answer: the note is published, or its temporary file is left for this call to remove.
    let published: std::io::Result<()> = std::fs::rename(&temporary, path);
    if published.is_err() {
        // `let _left = ...` drops the removal's own answer: a temporary file that will not go is not the failure to report.
        let _left: std::io::Result<()> = std::fs::remove_file(&temporary);
    }
    return published;
}

/// What:
///  A number no other write of this process has taken,
///  so two writes at once never share a temporary file.
/// Why:
///  A process's number tells two processes apart and not two writes of one process,
/// and the notes this file writes are written by a command and,
///  at the same time,
///  by the service it started
/// (the sixth review of issue 6293,
///  finding 4).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nextTemporaryNumber() // a counter this process increments
/// ```
fn next_temporary_number() -> u64 {
    // The count of the writes this process has made, shared by its threads.
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    return COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// What:
/// Writes the note that names the worktree of an instance,
/// unless it already says so.
/// Why:
///   The note is the one record of whose service this is once the worktree is gone;
/// it is read before it is written so that a commit in a worktree whose service is in place writes nothing.
/// It lives in the folder the instance's own files live in,
/// which is under the runtime directory and removed with the session,
/// so no note outlives the service it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if ((await readText(notePath)) !== text) { mkdir(noteFolder, 0o700); await writeAtomically(notePath, text); }
/// ```
pub fn record_worktree(
    runtime_dir: &Path,
    instance: &str,
    git_dir: &Path,
) -> std::io::Result<()> {
    // The note's text: the bytes of the directory, because its text would name another place, or none, for a path
    //  that is not text.
    let text: String = format!("{GITDIR_HEX_PREFIX}{}\n", path_bytes::hex_of_path(git_dir));
    // The note of this instance.
    let path: PathBuf = note_path(runtime_dir, instance);
    // What: A note that already says this is this write's whole work.
    // Why:  a commit in a worktree whose service is in place writes nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (readPlainText(path) === text) return;
    // ```
    if matches!(crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(&path), Ok(current) if current == text)
    {
        return Ok(());
    }
    // The folder the note goes in, made private because it names this account's worktrees.
    let folder: PathBuf = runtime_dir.join(NOTES_FOLDER);
    create_private_directory_all(folder.as_path())?;
    return write_atomically(path.as_path(), text.as_str());
}

/// What:
/// Writes the note of an instance for the real Git directory of its worktree,
/// and logs a failure.
/// Why:
///   A note that cannot be written only means the service cannot be told apart from a removed worktree's later;
/// it never fails a commit.
/// The real path is written because the instance is a hash of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// noteWorktree(runtimeDir, instance, realpath(gitDir)).catch(log);
/// ```
pub fn note_worktree(
    runtime_dir: &Path,
    instance: &str,
    git_dir: &Path,
) {
    // What: The directory as the file system resolves it, and the one it was spelled as when it cannot be resolved.
    // Why:  the instance is a hash of the resolved bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const real = (() => { try { return realpathSync(gitDir); } catch { return gitDir; } })();
    // ```
    let real: PathBuf = match std::fs::canonicalize(git_dir) {
        Ok(resolved) => resolved,
        Err(_unresolvable) => git_dir.to_path_buf(),
    };
    if let Err(error) = record_worktree(runtime_dir, instance, real.as_path()) {
        warn(TAG, format!("the note of the worktree of {instance} could not be written ({error}); its service cannot be told apart from a removed worktree's later").as_str());
    }
}
