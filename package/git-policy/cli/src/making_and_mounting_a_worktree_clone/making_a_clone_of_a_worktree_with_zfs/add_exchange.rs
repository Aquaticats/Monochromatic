//! What:
//!  The pointer's exchange with the copied Git administration:
//!  the one call that swaps the two entries,
//!  and the check that each name holds what the preparation proved.
//! Why:
//!  The slot's path must hold a `.git` at every moment:
//!  the copied directory
//!  until the exchange and the saved pointer after it
//!  (`doc/decision/cli-git-zfs-dirty-main-restore-fallback-proof-window-and-slot.md`,
//!  "What the slot holds while the add fills it").
//!  One `renameat2(RENAME_EXCHANGE)` changes the two entries in one instant,
//!  so no kill leaves the folder without one
//!  (`doc/planning/cli-git-zfs-dirty-main-restore-on-rung-1-design.md`,
//!  "The restore",
//!  step 8).
//!  What the swap is given is `add_exchange_preparation.rs`'s,
//!  and the trash it swaps with is `add_exchange_trash.rs`'s,
//!  so this file is the swap and its own check.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! exchangeTheGitEntry(cloneRoot, prepared); // .git <-> trash/dN in one call
//! ```

use super::add_exchange_preparation::read_the_entry;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::{
    open_directory_at,
    open_root,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_exchange_preparation::PreparedExchange;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};

/// Exchange two entries that live in different held folders,
/// in one `RENAME_EXCHANGE` call.
fn exchange_between(
    first_dir: &std::fs::File,
    first: &OsStr,
    second_dir: &std::fs::File,
    second: &OsStr,
) -> std::io::Result<()> {
    use std::os::fd::AsRawFd as _;
    use std::os::unix::ffi::OsStrExt as _;
    let first_name: std::ffi::CString = match std::ffi::CString::new(first.as_bytes()) {
        Ok(name) => name,
        Err(_nul) => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "the first name holds a NUL",
            ));
        }
    };
    let second_name: std::ffi::CString = match std::ffi::CString::new(second.as_bytes()) {
        Ok(name) => name,
        Err(_nul) => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "the second name holds a NUL",
            ));
        }
    };
    // SAFETY: both names outlive the call and both folders are open descriptors.
    let answer: libc::c_int = unsafe {
        libc::renameat2(
            first_dir.as_raw_fd(),
            first_name.as_ptr(),
            second_dir.as_raw_fd(),
            second_name.as_ptr(),
            libc::RENAME_EXCHANGE,
        )
    };
    if answer != 0 {
        return Err(std::io::Error::last_os_error());
    }
    return Ok(());
}

/// What:
///  Exchange the pointer file in the trash with the slot's copied `.git`.
/// Why:
///  One call changes both names in one instant,
///  so the slot holds one of them
///  and never neither.
///
/// # Errors
/// The two entries are not what the preparation found,
/// the exchange is refused,
/// or either name does not hold what the swap should have put there.
pub fn exchange_the_git_entry(
    clone_root: &Path,
    prepared: &PreparedExchange,
) -> Result<(), String> {
    if prepared.already_swapped {
        return Ok(());
    }
    let root: std::fs::File = match open_root(clone_root) {
        Ok(root) => root,
        Err(error) => {
            return Err(format!(
                "the clone root {} cannot be opened without a link ({error})",
                clone_root.display()
            ));
        }
    };
    let trash_path: PathBuf = clone_root
        .join(TRASH_PARENT)
        .join(prepared.manifest.name.as_str());
    let claude: std::fs::File = match open_directory_at(&root, OsStr::new(".claude")) {
        Ok(claude) => claude,
        Err(error) => {
            return Err(format!(
                "the trash {} cannot be opened ({error})",
                trash_path.display()
            ));
        }
    };
    let trash_parent: std::fs::File = match open_directory_at(&claude, OsStr::new("cli-git-trash"))
    {
        Ok(parent) => parent,
        Err(error) => {
            return Err(format!(
                "the trash {} cannot be opened ({error})",
                trash_path.display()
            ));
        }
    };
    let trash: std::fs::File =
        match open_directory_at(&trash_parent, OsStr::new(prepared.manifest.name.as_str())) {
            Ok(trash) => trash,
            Err(error) => {
                return Err(format!(
                    "the trash {} cannot be opened ({error})",
                    trash_path.display()
                ));
            }
        };
    let Some(copied) = read_the_entry(&root, OsStr::new(".git"), clone_root)? else {
        return Err(String::from(
            "the slot holds no .git, so the exchange has nothing to swap",
        ));
    };
    let Some(pointer_file) =
        read_the_entry(&trash, OsStr::new(prepared.entry.as_str()), &trash_path)?
    else {
        return Err(format!(
            "the trash entry {} does not stand, so nothing was exchanged",
            prepared.entry
        ));
    };
    if copied.is_file
        || copied.identity != prepared.copied
        || !pointer_file.is_file
        || pointer_file.identity != prepared.pointer_file
    {
        return Err(String::from(
            "the slot's .git or the trash entry is not what the preparation found, so nothing was exchanged",
        ));
    }
    if let Err(error) = exchange_between(
        &root,
        OsStr::new(".git"),
        &trash,
        OsStr::new(prepared.entry.as_str()),
    ) {
        return Err(format!(
            "the exchange of .git with the trash entry {} was refused ({error})",
            prepared.entry
        ));
    }
    let Some(after_git) = read_the_entry(&root, OsStr::new(".git"), clone_root)? else {
        return Err(String::from("the slot holds no .git after the exchange"));
    };
    let Some(after_entry) =
        read_the_entry(&trash, OsStr::new(prepared.entry.as_str()), &trash_path)?
    else {
        return Err(format!(
            "the trash entry {} does not stand after the exchange",
            prepared.entry
        ));
    };
    if !after_git.is_file
        || after_git.identity != prepared.pointer_file
        || after_entry.is_file
        || after_entry.identity != prepared.copied
    {
        return Err(format!(
            "the exchange left .git as {} and {} as {}, so neither name holds the object the preparation proved",
            if after_git.is_file {
                "a file"
            } else {
                "a folder"
            },
            prepared.entry,
            if after_entry.is_file {
                "a file"
            } else {
                "a folder"
            }
        ));
    }
    if let Err(error) = root.sync_all() {
        return Err(format!(
            "the clone root cannot be flushed after the exchange ({error})"
        ));
    }
    if let Err(error) = trash.sync_all() {
        return Err(format!(
            "the trash cannot be flushed after the exchange ({error})"
        ));
    }
    return Ok(());
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_exchange_tests.rs"]
mod tests;
