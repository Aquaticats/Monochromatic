//! What:
//!  Remove a directory tree,
//! making each directory the user owns writable on the way down,
//! and never going into a nested
//!  subvolume or a mount point.
//! Why:
//!  The migration preserves permission bits,
//! so a checkout can hold a mode-555 directory with files in it.
//! Unlinking a
//!  file needs write permission on its directory,
//! so `std::fs::remove_dir_all` stops at the first such directory and
//!  both the deletion of the old tree and the emptying of a subvolume fail partway.
//! Every directory is opened below its
//!  parent's descriptor without following links and given the owner's read,
//! write and search bits through its
//!  descriptor before the tree is removed;
//! a directory the user does not own keeps its mode and the removal reports the
//!  operating system's refusal.
//! A nested subvolume or a mount point inside the tree is not part of it (to the kernel it is
//!  a directory,
//! and `remove_dir_all` would delete what it holds),
//! so the removal refuses before it deletes anything
//!  (`subvolume_remove_walk.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await rm(path, { recursive: true, force: true }); // after chmod u+rwx on every directory, never into a nested subvolume
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::remove_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_permissions::open_directory_widening;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::emptying_a_held_folder_step_by_step::{
    empty_directory,
    verify_below,
};
use std::path::Path;

/// What:
///  Remove `path`,
/// whatever it is:
/// a file or link is unlinked,
/// a directory is emptied and removed.
/// Why:
///   Links are never followed;
/// see the module description for the permissions and the boundaries.
/// The empty directory
///  that remains is removed by name from the parent that was opened first,
/// which succeeds only if it is still empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await removeTree(path);
/// ```
pub fn remove_tree(path: &Path) -> std::io::Result<()> {
    let metadata: std::fs::Metadata = std::fs::symlink_metadata(path)?;
    if !metadata.is_dir() {
        return std::fs::remove_file(path);
    }
    let Some(name) = path.file_name() else {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("{} has no last component to remove", path.display()),
        ));
    };
    let parent_path: &Path = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    let parent: std::fs::File = std::fs::File::open(parent_path)?;
    let top: std::fs::File = match open_directory_widening(&parent, name) {
        Ok(opened) => opened,
        Err(error) if error.raw_os_error() == Some(libc::EXDEV) => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::CrossesDevices,
                format!(
                    "{} is a mount point, so its content is not part of any tree to remove; unmount it first (`umount {}`)",
                    path.display(),
                    monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(
                        path.as_os_str().as_encoded_bytes()
                    )
                ),
            ));
        }
        Err(error) => return Err(error),
    };
    verify_below(&top, path)?;
    empty_directory(&top, path)?;
    drop(top);
    return remove_at(&parent, name, true);
}

/// Removal controls stay out of the release executable.
#[cfg(test)]
#[path = "removing_a_folder_tree_after_making_folders_writable_tests.rs"]
mod tests;
