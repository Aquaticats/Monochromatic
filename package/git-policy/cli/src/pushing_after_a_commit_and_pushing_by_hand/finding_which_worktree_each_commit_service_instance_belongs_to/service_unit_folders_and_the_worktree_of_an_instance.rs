//! What:
//!  The two folders every question about an instance's units is asked of,
//!  which worktree a unit instance belongs to,
//!  and whether that worktree is certainly gone.
//! Why:
//!  A unit instance is named by a hash of its worktree's own Git directory,
//!  and a hash names nothing once the directory is gone,
//! so the mapping is read back from this program's own records:
//! the note beside the socket,
//!  the `gitdir=` lines of the service journal,
//! and the notes of its claim watch,
//!  each only when the text hashes to the instance.
//! The proof that a worktree is gone stands beside the mapping because a survey,
//!  a service and a sweep must never disagree about it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const worktree = worktreeOf({ runtimeDir, stateDir }, instance); // { known: gitDir } or 'unmapped'
//! const gone = worktreeIsGone(gitDir);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records as path_bytes;
use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::{
    GITDIR_HEX_PREFIX,
    path_of_hex,
};
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::SERVICE_UNIT;
use crate::pushing_after_a_commit_and_pushing_by_hand::keeping_the_git_directories_the_service_was_woken_for::service_claim_watch::WATCH_DIRECTORY;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_claim_watch_watched_repositories::named_repositories;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_files_of_a_stopped_instance_note_beside_socket::{
    note_path,
    place_recorded_beside_socket,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::unreachable_git_dir_proven_gone::FilesystemInstance;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_journal_folder_of_an_instance::journal_of;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use std::path::{
    Path,
    PathBuf,
};

/// Where the units of the user's instances are told apart from one another.
#[derive(Clone, Copy, Debug)]
pub struct UnitFolders<'a> {
    /// The user's runtime directory,
    /// which holds the sockets and the notes.
    pub runtime_dir: &'a Path,
    /// The user's state directory,
    /// whose `monochromatic-git-policy-cli/service/<instance>` folders hold the service journals.
    pub state_dir: Option<&'a Path>,
}

/// What a unit instance's worktree is,
/// as far as the notes and the journals say.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum UnitWorktree {
    /// The worktree's Git directory,
    /// whose text hashes to the instance.
    Known(PathBuf),
    /// Nothing maps the instance to a worktree.
    Unmapped,
}

/// What:
/// Whether the worktree whose own Git directory is `git_dir` is certainly gone.
/// Why:
///   A Git directory that is missing while the place that holds it is there is the worktree Git removed:
/// a linked worktree's directory is `<common>/worktrees/<id>`,
/// and Git removes `worktrees` itself with the last one,
/// so the common directory is the place that must be there;
/// a main checkout's Git directory is held by the checkout.
/// A directory that is on a drive which is not mounted has a missing Git directory too,
/// and its worktree is not gone,
/// so a place that is missing as well is read by the same proof the pushes waiting for a new try are read by
/// (`unreachable_git_dir_proven_gone.rs`):
/// the nearest directory above the Git directory that exists,
/// which proves the repository deleted when it is the root of a mounted filesystem or holds other entries,
/// and proves nothing when it holds nothing at all,
/// unless the instance's note records the mounted filesystem the Git directory stood on and that empty directory is on
/// the same filesystem instance.
/// Both questions are asked here,
/// so the service,
/// the survey,
/// the sweep,
/// `doctor` and the retry plans never disagree about a gone worktree:
/// they all read the filesystem recorded in the instance's note.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// worktreeIsGone('/repo/.git/worktrees/topic') // true when /repo/.git is a directory and topic is not there
/// ```
pub fn worktree_is_gone(git_dir: &Path) -> bool {
    return worktree_is_gone_with_place(git_dir, None);
}

/// What:
///  Whether the worktree whose Git directory is `git_dir` is certainly gone,
///  with the mounted filesystem the Git directory stood on when that was recorded.
/// Why:
///   An empty directory above a missing Git directory may be the mount point of a drive that is not mounted;
///  when it is on the same mounted filesystem instance the Git directory stood on,
///  the drive is still there and the repository is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// worktreeIsGoneWithPlace('/repo/.git', place) // true when the empty folder is on place's own filesystem
/// ```
pub(crate) fn worktree_is_gone_with_place(
    git_dir: &Path,
    place: Option<&FilesystemInstance>,
) -> bool {
    match std::fs::symlink_metadata(git_dir) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        _ => return false,
    }
    let Some(parent) = git_dir.parent() else {
        return false;
    };
    let anchor: Option<&Path> = if parent.file_name() == Some(std::ffi::OsStr::new("worktrees")) {
        parent.parent()
    } else {
        Some(parent)
    };
    // A linked worktree's place is the common Git directory, whose presence is enough. A main checkout's place is the folder
    //  that held `.git`, which may be the mount point of a drive that is not mounted, so it has to hold something.
    let linked: bool = parent.file_name() == Some(std::ffi::OsStr::new("worktrees"));
    if let Some(folder) = anchor
        && folder.is_dir()
        && (linked || holds_an_entry(folder))
    {
        return true;
    }
    // The place that held the Git directory is missing too: the whole repository may have been deleted, or it may be on a
    //  drive that is not mounted. The proof the retry plans use is what tells the two apart, and it reads no worktree of its
    //  own: a worktree that is still there is one whose Git directory moved, which the caller of the proof names where it knows it.
    return match crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::unreachable_git_dir_proven_gone::prove_with_place(
        git_dir,
        None,
        &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::unreachable_git_dir_proven_gone::the_mounts(),
        place,
    ) {
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::unreachable_git_dir_proven_gone::Proof::Gone(gone) => {
            match gone.because {
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::unreachable_git_dir_proven_gone::GoneBecause::MountedFilesystemRoot
                | crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::unreachable_git_dir_proven_gone::GoneBecause::SameMountedFilesystem => true,
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::unreachable_git_dir_proven_gone::GoneBecause::OrdinaryDirectory => {
                    !is_where_drives_are_mounted(gone.nearest.as_path())
                }
            }
        }
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::unreachable_git_dir_proven_gone::Proof::MayReturn(_) => false,
    };
}

/// What:
///  Whether the worktree of `instance` is certainly gone,
///  asking the mounted filesystem recorded in its note.
/// Why:
///   The survey,
///  the sweep,
///  `doctor` and the service all ask this,
///  so they agree about a repository deleted from a folder left empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// worktreeIsGoneFor(folders, instance, gitDir)
/// ```
pub(crate) fn worktree_is_gone_for(
    folders: &UnitFolders<'_>,
    instance: &str,
    git_dir: &Path,
) -> bool {
    let place: Option<FilesystemInstance> =
        place_recorded_beside_socket(folders.runtime_dir, instance);
    return worktree_is_gone_with_place(git_dir, place.as_ref());
}

/// What:
///  The mounted filesystem recorded in the note of the instance named by `git_dir`'s hash.
/// Why:
///   A retry plan knows only its Git directory;
///  the note under the session's runtime directory names the same filesystem the service and the sweep ask,
///  so the plans and the service never disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordedPlaceOfGitDir(gitDir)
/// ```
pub(crate) fn recorded_place_of_git_dir(git_dir: &Path) -> Option<FilesystemInstance> {
    let runtime_dir: PathBuf =
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::runtime_directory_of_this_session()?;
    let instance: String = instance_of(git_dir);
    return place_recorded_beside_socket(runtime_dir.as_path(), instance.as_str());
}

/// What:
///  Whether a directory has at least one entry.
/// Why:
///   An empty directory may be a mount point waiting for its drive,
///  and one that cannot be listed proves nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsAnEntry = (dir: string): boolean => readdirSync(dir).length > 0;
/// ```
fn holds_an_entry(folder: &Path) -> bool {
    return match std::fs::read_dir(folder) {
        // `next().is_some()`: the listing has a first entry.
        Ok(mut listing) => listing.next().is_some(),
        Err(_unlisted) => false,
    };
}

/// What:
///  Whether a folder is one the system mounts drives in:
///  the root,
///  `/mnt`,
///  `/run`,
///  `/media` and `/run/media`,
///  and the folder of one account in the last two.
/// Why:
///   A mount point under them is removed when its drive goes (`udisks` does this),
///  so what is left above a repository on that drive looks like the folder of a deleted one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isWhereDrivesAreMounted = (dir: string): boolean => /^\/(mnt|run|(run\/)?media(\/[^/]+)?)?$/.test(dir);
/// ```
pub(crate) fn is_where_drives_are_mounted(folder: &Path) -> bool {
    // `parent()` is `None` for the root alone; `matches!` asks whether a value fits one of the patterns after it.
    let account_folder: bool = match folder.parent() {
        Some(parent) => parent == Path::new("/media") || parent == Path::new("/run/media"),
        None => false,
    };
    return account_folder
        || matches!(
            folder.to_str(),
            Some("/" | "/mnt" | "/run" | "/media" | "/run/media")
        );
}

/// What:
///  The Git directory a note or a record line names for an instance,
/// when the path it names hashes to that instance.
/// Why:
///   A note of this release holds the bytes of the directory on its first line and the filesystem on a later one;
/// a note of an earlier release holds its text and nothing after it,
/// so the last byte of that text is the path's even when it is a line break.
/// A note whose bytes do not decode names nothing,
/// and its units stay where they are rather than being stopped on a guess.
fn named_for(
    instance: &str,
    text: &str,
) -> Option<PathBuf> {
    let (bytes, plain): (Option<&str>, Option<&str>) = match text.strip_prefix(GITDIR_HEX_PREFIX) {
        Some(hexadecimal) => (
            Some(hexadecimal.split('\n').next().unwrap_or(hexadecimal)),
            None,
        ),
        None if text.is_empty() => (None, None),
        None => (None, Some(text)),
    };
    let path: PathBuf = path_bytes::path_of_the_two_fields(bytes, plain)
        .ok()
        .flatten()?;
    return (instance_of(path.as_path()) == instance).then_some(path);
}

/// The records of a service journal,
/// sorted by name.
fn journal_records(journal: &Path) -> Vec<PathBuf> {
    let Ok(listing) = std::fs::read_dir(journal) else {
        return Vec::new();
    };
    let mut records: Vec<PathBuf> = Vec::new();
    for entry in listing.flatten() {
        let path: PathBuf = entry.path();
        if path.extension() == Some(std::ffi::OsStr::new("done")) {
            records.push(path);
        }
    }
    records.sort();
    return records;
}

/// The `gitdir=` text of the first record of the instance's service journal that has one,
/// and names a directory that hashes to the instance.
fn from_journal(
    state_dir: &Path,
    instance: &str,
) -> Option<PathBuf> {
    let journal: PathBuf = state_dir
        .join(SERVICE_UNIT.current)
        .join("service")
        .join(instance);
    for record in journal_records(journal.as_path()) {
        // A journal record that is a named pipe answers as unreadable at once, where a plain read would wait for a writer.
        let Ok(text) = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(&record) else {
            continue;
        };
        // A line of this release names the bytes of the directory, which is the only spelling that keeps a path that is not
        //  text; a line of an earlier release names its plain text.
        let mut plain: Option<PathBuf> = None;
        for line in text.lines() {
            if let Some(hexadecimal) = line.strip_prefix(GITDIR_HEX_PREFIX) {
                if let Some(found) = path_of_hex(hexadecimal)
                    && instance_of(found.as_path()) == instance
                {
                    return Some(found);
                }
                continue;
            }
            if plain.is_none()
                && let Some(named) = line.strip_prefix("gitdir=")
            {
                plain = named_for(instance, named);
            }
        }
        if plain.is_some() {
            return plain;
        }
    }
    return None;
}

/// What:
/// The worktree of an instance:
/// its note,
/// else the Git directory in a record of its service journal,
/// else a Git directory the notes of its claim watch name,
/// each only when its text hashes to the instance.
/// Why:
///   A text that does not hash to the instance names some other directory,
/// and stopping the units of a worktree on a wrong guess would cut a live one.
/// The claim watch's notes are the third record because a sweep that stopped an instance it could not finish took
/// the note beside the socket with it and kept the journal:
/// a journal kept for the claim watch of a removed worktree then names that worktree in the only file left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// worktreeOf(folders, instance) // { known: gitDir } or unmapped
/// ```
pub fn worktree_of(
    folders: &UnitFolders<'_>,
    instance: &str,
) -> UnitWorktree {
    // The note is this program's own record of whose units these are, so a note that is a named pipe names nobody and answers
    // at once instead of holding the command that asks.
    if let Ok(text) =
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text(&note_path(folders.runtime_dir, instance))
        && let Some(found) = named_for(instance, text.as_str())
    {
        return UnitWorktree::Known(found);
    }
    if let Some(state) = folders.state_dir {
        if let Some(found) = from_journal(state, instance) {
            return UnitWorktree::Known(found);
        }
        let journal: PathBuf = journal_of(state.join(SERVICE_UNIT.current).as_path(), instance);
        for git_dir in named_repositories(journal.join(WATCH_DIRECTORY).as_path()) {
            if instance_of(git_dir.as_path()) == instance {
                return UnitWorktree::Known(git_dir);
            }
        }
    }
    return UnitWorktree::Unmapped;
}
