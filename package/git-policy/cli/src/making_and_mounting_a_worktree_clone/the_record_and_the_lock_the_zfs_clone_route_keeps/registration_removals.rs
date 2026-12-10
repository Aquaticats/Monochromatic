//! What:
//!  The removals the recipe makes below held descriptors:
//!  a file or a tree,
//!  the ref store's files before its folders,
//!  every entry a listing shows,
//!  the names one run works from,
//!  and why a run stopped.
//! Why:
//!  Every call is descriptor-relative and treats `ENOENT` as the step's own success,
//!  so one run serves every row the table clears
//!  (`doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  "The recipe that clears rows 1 to 5,
//!  7 and 8").
//!  Kept apart from the order so both stay under the file limit,
//!  and the names and the refusal sit here rather than beside the order,
//!  so the recipe's two files use each other in one direction only
//!  (`AGENTS.md` rule LYF).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await emptyAndRemove(parent, 'logs', 'HEAD'); await removeOneBelow(parent, name);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::entry_names;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::{
    entry_metadata_at,
    remove_at,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_directory_at;
use std::ffi::OsStr;
use std::io::Read as _;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The names one recipe run works from,
///  each a name below a descriptor the caller already holds.
/// Why:
///  A path read at the wrong moment names another object,
///  so the walk never leaves the two pinned parents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ToClear = { slotParent: fd; slotName: string; slot: string; worktreesParent: fd; registrationName: string; registration: string };
/// ```
pub struct ToClear<'a> {
    /// The `.claude/worktrees` parent's descriptor.
    pub slot_parent: &'a std::fs::File,
    /// The slot's own name below that parent,
    /// and the file the pointer is removed from.
    pub slot_pointer_name: &'a OsStr,
    /// The slot's path,
    /// which the pointer's bytes must name this registration from.
    pub slot: &'a Path,
    /// The `worktrees` parent's descriptor.
    pub worktrees_parent: &'a std::fs::File,
    /// The registration's name below that parent.
    pub registration_name: &'a OsStr,
    /// The registration's path,
    /// which the slot's pointer must name.
    pub registration: &'a Path,
}

/// What:
///  Whether one run of the recipe may delete a registration's `modules` folder.
/// Why:
///  That folder is where `git submodule update` keeps each submodule's own
///  repository,
///  and Git refuses a worktree holding one before it reads any gitlink
///  (`validate_no_submodules` in `check_clean_worktree`,
///  Git's `builtin/worktree.c`).
///  A removal that carried the force Git asks for passes that refusal,
///  and its settle deletes the folder as Git's own forced removal does;
///  a run that carried no force keeps it and refuses,
///  because a commit in one of those repositories may exist nowhere else.
///  The add's own rollback is told `Kept` as well:
///  `git worktree add` puts no such folder in a registration,
///  so one standing there is not the add's to delete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheSubmodulesFolder = 'kept' | 'goes';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TheSubmodulesFolder {
    /// Nothing this run carried is the force Git asks for,
    /// so the folder and the repositories in it stay.
    Kept,
    /// The command carried a force,
    /// which is Git's own way past that folder.
    Goes,
}

/// What:
///  Why a recipe run stopped without finishing.
/// Why:
///  Every stop names the name it refused and the way forward,
///  and nothing it removed is put back:
///  the row that stands is one the finder still recognises.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Refusal = { message: string };
/// ```
#[derive(Debug)]
pub enum RecipeRefusal {
    /// The slot's pointer names another registration,
    /// so it is not this add's to remove.
    PointerNamesAnother {
        /// The pointer's words.
        found: String,
    },
    /// A name still stands where the recipe expected an empty registration.
    EntryLeft {
        /// The name that stands.
        name: String,
    },
    /// The registration holds a `modules` folder,
    /// where a submodule's own repository stands,
    /// and this run carried no force to delete it.
    SubmoduleRepositoryStands {
        /// The folder that stands,
        /// which is the one a person copies a repository out of.
        folder: String,
        /// The slot whose removal asked for the run.
        slot: String,
    },
    /// The system refused a call.
    Io(std::io::Error),
}

impl RecipeRefusal {
    /// The sentence a person reads.
    pub fn message(&self) -> String {
        return match self {
            RecipeRefusal::PointerNamesAnother {
                found,
            } => format!(
                "the slot's `.git` holds `{found}` and not this add's registration, so nothing was removed. Ways forward: inspect the registration it names and remove the entry by hand if it is not a worktree."
            ),
            RecipeRefusal::EntryLeft {
                name,
            } => format!(
                "the registration still holds `{name}` after the recipe removed the names it knew, so it was not removed. Nothing else was changed. Ways forward: inspect the entry, remove what it is once you know, and run the command again."
            ),
            RecipeRefusal::SubmoduleRepositoryStands {
                folder,
                slot,
            } => format!(
                "the registration holds the `modules` folder `{folder}`, where `git submodule update` puts each submodule's own repository, and this removal carried no force to delete it, so nothing else was removed. Ways forward: copy each submodule's repository out of that folder first, because a commit there may exist nowhere else, then run `git worktree remove --force {slot}`, whose one force takes that folder with the registration."
            ),
            RecipeRefusal::Io(error) => format!(
                "a removal was refused ({error}), so the recipe stopped at that name and changed nothing else. Ways forward: fix the refusal and run the command again."
            ),
        };
    }
}

/// One system call's answer,
/// with `ENOENT` read as the step's own success.
pub(super) fn done_if_missing(result: std::io::Result<()>) -> std::io::Result<()> {
    return match result {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        other => other,
    };
}

/// Whether the bytes of a slot's `.git` name `registration`.
/// Why:
///  Git removes only the carriage returns and line feeds at the file's end
///  (`read_gitfile_raw` in `setup.c`),
///  so the name is compared as Git reads it.
///  A registration whose name ends in a space is that registration,
///  and a relative name is resolved against the slot that holds the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesIt = (slot, bytes, registration) => directoryNamedBy(slot, bytes) === registration;
/// ```
pub(super) fn pointer_names(
    slot: &Path,
    bytes: &[u8],
    registration: &Path,
) -> bool {
    // Git's own rule for the pointer, so a name Git keeps whole is compared whole.
    let named: Option<PathBuf> =
        crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::reading_the_git_directory_a_pointer_file_names::git_directory_of_a_pointer_file::directory_named_by(slot, bytes);
    return named.as_deref() == Some(registration);
}

/// The slot's pointer,
/// removed only when its bytes name this registration.
pub(super) fn remove_the_slot_pointer(to: &ToClear) -> Result<(), RecipeRefusal> {
    let Some(slot_name) = to.slot.file_name() else {
        return Ok(());
    };
    let slot: std::fs::File = match open_directory_at(to.slot_parent, slot_name) {
        Ok(opened) => opened,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(RecipeRefusal::Io(error)),
    };
    let mut pointer: std::fs::File =
        match crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::open_entry_for_reading(
            &slot,
            OsStr::new(".git"),
        ) {
            Ok(opened) => opened,
            Err(crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::ReadRefusal::Missing) => return Ok(()),
            Err(refusal) => {
                return Err(RecipeRefusal::Io(std::io::Error::other(format!(
                    "the slot's `.git` could not be read ({refusal:?})"
                ))));
            }
        };
    let mut bytes: Vec<u8> = Vec::new();
    pointer.read_to_end(&mut bytes).map_err(RecipeRefusal::Io)?;
    if !pointer_names(to.slot, &bytes, to.registration) {
        return Err(RecipeRefusal::PointerNamesAnother {
            found: String::from_utf8_lossy(&bytes)
                .trim_end_matches('\n')
                .to_string(),
        });
    }
    return done_if_missing(remove_at(&slot, OsStr::new(".git"), false)).map_err(RecipeRefusal::Io);
}

/// Remove one directory's whole contents below a descriptor,
/// then the directory itself.
pub(super) fn empty_and_remove(
    parent: &std::fs::File,
    name: &OsStr,
    first: Option<&OsStr>,
) -> std::io::Result<()> {
    let folder: std::fs::File = match open_directory_at(parent, name) {
        Ok(opened) => opened,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    if let Some(first_name) = first {
        done_if_missing(remove_at(&folder, first_name, false))?;
    }
    for child in entry_names(&folder)? {
        remove_one_below(&folder, child.as_os_str())?;
    }
    return remove_at(parent, name, true);
}

/// Remove one entry below a descriptor,
/// a directory's whole tree when it is one.
pub(super) fn remove_one_below(
    folder: &std::fs::File,
    name: &OsStr,
) -> std::io::Result<()> {
    let metadata: std::fs::Metadata = match entry_metadata_at(folder, name) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    if metadata.is_dir() {
        return empty_and_remove(folder, name, None);
    }
    return done_if_missing(remove_at(folder, name, false));
}

/// Remove `refs/` and `logs/`,
/// the files first and `logs/HEAD` first among them.
pub(super) fn remove_the_ref_store(registration: &std::fs::File) -> std::io::Result<()> {
    empty_and_remove(registration, OsStr::new("logs"), Some(OsStr::new("HEAD")))?;
    return empty_and_remove(registration, OsStr::new("refs"), None);
}

/// What:
///  Whether `name` below `folder` is a directory,
///  read without following a symbolic link.
/// Why:
///  The check below refuses a run that would delete a folder where a submodule's own
///  repository stands;
///  a link of that name is unlinked as a link,
///  which deletes no file of whatever it names,
///  so the repository a link reaches is never gone with the registration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kind = await isADirectoryBelow(folder, 'modules');
/// ```
fn is_a_directory_below(
    folder: &std::fs::File,
    name: &OsStr,
) -> std::io::Result<bool> {
    return match entry_metadata_at(folder, name) {
        Ok(metadata) => Ok(metadata.is_dir()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    };
}

/// What:
///  The refusal of a run that may not delete a registration's `modules` folder while
///  one stands,
///  asked before the first name is removed.
/// Why:
///  That folder is a submodule's own repository,
///  and a recipe that found it after the first steps had gone would leave a
///  half-cleared registration behind,
///  which is one only a person can finish.
///  So the question is asked first,
///  and a run that may not delete the folder changes nothing at all.
///
/// # Errors
/// The folder that stands,
/// named with the slot the removal was asked for,
/// or the system's answer for a registration that cannot be opened.
pub(super) fn refuse_while_a_submodule_repository_stands(
    to: &ToClear,
    the_submodules_folder: TheSubmodulesFolder,
) -> Result<(), RecipeRefusal> {
    if matches!(the_submodules_folder, TheSubmodulesFolder::Goes) {
        return Ok(());
    }
    let registration: std::fs::File =
        match open_directory_at(to.worktrees_parent, to.registration_name) {
            Ok(opened) => opened,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(RecipeRefusal::Io(error)),
        };
    return match is_a_directory_below(&registration, OsStr::new("modules")) {
        Ok(false) => Ok(()),
        Ok(true) => Err(RecipeRefusal::SubmoduleRepositoryStands {
            folder: to.registration.join("modules").display().to_string(),
            slot: to.slot.display().to_string(),
        }),
        Err(error) => Err(RecipeRefusal::Io(error)),
    };
}

/// Remove every other entry the listing shows,
/// keeping `locked` for its own last step.
pub(super) fn remove_the_other_entries(
    registration: &std::fs::File,
    the_submodules_folder: TheSubmodulesFolder,
) -> std::io::Result<()> {
    for child in entry_names(registration)? {
        if child == OsStr::new("locked") {
            continue;
        }
        if child == OsStr::new("modules")
            && matches!(the_submodules_folder, TheSubmodulesFolder::Kept)
            && is_a_directory_below(registration, child.as_os_str())?
        {
            // The question was asked before the first name went and this folder arrived since: a removal that carried no
            // force stops here rather than delete a submodule's own repository, and the registration keeps the names the
            // steps above removed.
            return Err(std::io::Error::other(
                "a `modules` folder stands here, and this run may not delete a submodule's own repository",
            ));
        }
        remove_one_below(registration, child.as_os_str())?;
    }
    return Ok(());
}
