//! What:
//!     one directory of the walk that removes a folder tree below a held parent:
//!     how it is opened,
//!     listed and,
//!     where it may not be,
//!     refused.
//! Why:
//!     The walk in `removing_a_folder_tree_below_a_held_parent_folder.rs` enters every directory through this one
//!     function,
//!     so none of its checks can be passed by.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const frame = enter(parent, name, device, rule, shown);
//! ```

/// The names below the held handle and the naming of a place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { handlePath, handleDirectoryAt, openDirectoryAt, Describe, failedAt } from './fileOperations';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::handle_path;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::{
    handle_directory_at,
    open_directory_at,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::naming_a_place_in_a_removal::{
    Describe,
    failed_at,
};
/// The rule of whose folders are entered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WhoseFolders } from './emptyingAHeldFolder';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::emptying_a_held_folder_step_by_step::WhoseFolders;
/// The standard types of names,
/// files and paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs, path
/// ```
use std::ffi::{
    OsStr,
    OsString,
};
use std::fs::File;
use std::os::unix::fs::{
    MetadataExt,
    PermissionsExt,
};
use std::path::PathBuf;

/// Tag used for diagnostics from this module.
const TAG: &str = "worktreeTrashRemove";

/// What:
///  The inode number btrfs gives the empty directory that stands for a nested subvolume in a snapshot
/// (`BTRFS_EMPTY_SUBVOL_DIR_OBJECTID`),
/// read from the module that owns the number.
/// Why:
///   Such a directory reports a device of its own and holds nothing,
/// so it is no boundary of the tree being removed;
///  the leave-out and the stand-in step read the same number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAND_IN_INODE = BTRFS_STAND_IN_INODE;
/// ```
const BTRFS_STAND_IN_INODE: u64 = crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::BTRFS_STAND_IN_INODE;

/// One directory of the walk:
/// its handle,
/// its name in the directory above,
/// and the entries still to remove.
pub(super) struct Frame {
    /// The directory,
    /// held open so every call below it names a plain entry of this object.
    pub(super) dir: File,
    /// Its name in the directory above.
    pub(super) name: OsString,
    /// The entries not yet removed,
    /// each with whether the listing says it is a directory.
    pub(super) entries: Vec<(OsString, bool)>,
}

/// The names in an open directory,
/// each with whether it is a directory (a link is not one).
fn list_entries(
    dir: &File,
    shown: Describe<'_>,
) -> Result<Vec<(OsString, bool)>, String> {
    let listing = failed_at(
        std::fs::read_dir(handle_path(dir)),
        &shown,
        "cannot be listed",
    )?;
    let mut entries: Vec<(OsString, bool)> = Vec::new();
    for listed in listing {
        let entry: std::fs::DirEntry = failed_at(listed, &shown, "cannot be listed")?;
        let name: OsString = entry.file_name();
        let is_directory: bool = failed_at(
            entry.file_type(),
            &shown.with_entry(name.as_os_str()),
            "cannot be examined",
        )?
        .is_dir();
        entries.push((name, is_directory));
    }
    return Ok(entries);
}

/// Give the owner read,
/// write and search permission on an open directory;
/// a directory it cannot be given them on keeps its
///  mode and the removal that follows reports the operating system's refusal.
fn make_writable(
    dir: &File,
    shown: Describe<'_>,
) {
    let Ok(metadata) = dir.metadata() else { return };
    let mode: u32 = metadata.permissions().mode();
    if mode & 0o700 == 0o700 {
        return;
    }
    if let Err(error) = dir.set_permissions(std::fs::Permissions::from_mode(mode | 0o700)) {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
            TAG,
            format!("{} keeps its mode ({error})", shown.path().display()).as_str(),
        );
    }
}

/// Open the directory `name` below `parent` and describe it as a frame;
/// the reason is the error.
/// A directory of another account than `owner` is not entered:
/// what it holds is not this account's to delete or to change.
pub(super) fn enter(
    parent: &File,
    name: &OsStr,
    device: u64,
    rule: WhoseFolders,
    shown: Describe<'_>,
) -> Result<Frame, String> {
    // What:     `if let Ok(..) = ..` runs the block only for success; the handle answers facts and nothing else.
    // Why:      Another account's folder that this one cannot even read is named as what it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!rule.mayBeEntered(statOrUndefined(name))) throw new Error('another account');
    // ```
    if let Ok(handle) = handle_directory_at(parent, name)
        && let Ok(facts) = handle.metadata()
        && !rule.may_be_entered(&facts)
    {
        return Err(format!(
            "{} belongs to another account, so it is left alone",
            shown.path().display()
        ));
    }
    let dir: File = failed_at(
        open_directory_at(parent, name),
        &shown,
        "is not a plain directory that can be entered, so it is left alone",
    )?;
    let facts: std::fs::Metadata = failed_at(dir.metadata(), &shown, "cannot be examined")?;
    // A stand-in of a nested subvolume is the one directory here with a device of its own that is no boundary: btrfs
    //  builds it for a subvolume a snapshot left out, it holds nothing, and it belongs to the tree being removed.
    if facts.dev() != device && facts.ino() != BTRFS_STAND_IN_INODE {
        return Err(format!(
            "{} is on another device, so it is left alone",
            shown.path().display()
        ));
    }
    // What:     `facts.uid() != owner` compares the account number that owns the directory with the one given.
    // Why:      A directory of another account is left alone, mode included.
    //           The btrfs stand-in is excepted because it holds nothing and takes its owner from the snapshot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (facts.uid !== owner && facts.ino !== BTRFS_STAND_IN_INODE) throw new Error('another owner');
    // ```
    if !rule.may_be_entered(&facts) {
        return Err(format!(
            "{} belongs to another account, so it is left alone",
            shown.path().display()
        ));
    }
    make_writable(&dir, shown);
    let entries: Vec<(OsString, bool)> = list_entries(&dir, shown)?;
    return Ok(Frame {
        dir,
        name: name.to_os_string(),
        entries,
    });
}

/// What:
///     keep the path of the first entry that could not be removed.
///     `&mut Option<PathBuf>` lends the caller's slot.
/// Why:
///     The first refusal is the one answered,
///     so its entry is the one a later look waits for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stayed.entry ??= place.path();
/// ```
pub(super) fn note_what_stayed(
    stayed_at: &mut Option<PathBuf>,
    place: Describe<'_>,
) {
    if stayed_at.is_none() {
        *stayed_at = Some(place.path());
    }
}
