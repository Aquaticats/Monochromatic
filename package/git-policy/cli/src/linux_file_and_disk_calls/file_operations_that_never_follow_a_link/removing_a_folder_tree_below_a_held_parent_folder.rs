//! What:
//!  Remove a directory tree beneath a held parent directory:
//! every directory is opened by one plain name below the handle of its parent without following a link,
//! and every entry is unlinked from the handle of the directory that holds it.
//! Why:
//!  A path string is resolved again by every call that takes it,
//! so a directory replaced by a link between a check and the removal redirects the removal.
//! Here no call resolves a path:
//! a link,
//! a mount point or a directory on another device is an error that names it,
//! and the identity of the top directory is compared with the recorded one on the object that is opened,
//! so a replacement is never emptied.
//! A whole first pass looks at every directory below the tree and deletes nothing
//!  (`subvolume_remove_walk.rs`):
//! a nested subvolume or a mount point anywhere in it refuses the removal
//!  before one entry is unlinked,
//! so the ordinary directories beside it are still there when the reason comes back and the person
//!  decides what happens to the tree.
//! A boundary that appears after that pass is refused again at the directory where it is met:
//! the listing of a directory is read once,
//! so the kernel's `Directory not empty` on a directory whose listing was removed is answered with what stands
//!  there now,
//! named with the ways forward (`subvolume_remove_walk.rs`).
//! The one directory of another device that is no boundary is the stand-in btrfs shows where a snapshot left a nested
//!  subvolume out:
//! it holds nothing and belongs to the tree being removed,
//! so it is removed as the empty directory it
//!  is (`subvolume_remove_walk.rs` makes the same exception for the same reason).
//! A directory the owner cannot write to is given the owner's permission bits through its descriptor on the way down,
//! as `subvolume_remove.rs` does for the old tree of a conversion.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await removeTreeBeneath({ label, parent, name, expected }); // throws a reason; the entry is left as it is when it is not the expected object
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::remove_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::{
    ObjectId,
    device_of,
    identity_at,
    identity_of,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::handle_path;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::{
    handle_directory_at,
    open_directory_at,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::emptying_a_held_folder_step_by_step::{
    refused_because_not_empty,
    WhoseFolders,
    verify_below_entering,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_walk_boundary_and_refusal::refused_as_not_empty;
/// Import the naming of a place in a removal.
/// What:
///     `Describe` says which entry a message is about and `failed_at` words a failed step with it.
/// Why:
///     The walk makes its refusals with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Describe, failedAt } from './namingAPlaceInARemoval';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::naming_a_place_in_a_removal::{
    Describe,
    failed_at,
};
use crate::waits_logs_names_and_checksums_used_everywhere::lines_about_worktrees_and_large_files::message_when_a_step_on_a_path_fails::path_failure;
use std::ffi::{
    OsStr,
    OsString,
};
use std::fs::File;
use std::os::unix::fs::{
    MetadataExt,
    PermissionsExt,
};
use std::path::{
    Path,
    PathBuf,
};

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

/// What a removal found.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Removal {
    /// The tree was removed.
    Removed,
    /// Nothing was at the name.
    Absent,
}

/// One directory of the walk:
/// its handle,
/// its name in the directory above,
/// and the entries still to remove.
struct Frame {
    /// The directory,
    /// held open so every call below it names a plain entry of this object.
    dir: File,
    /// Its name in the directory above.
    name: OsString,
    /// The entries not yet removed,
    /// each with whether the listing says it is a directory.
    entries: Vec<(OsString, bool)>,
}

/// Whether an error says the entry is already gone.
fn is_gone(error: &std::io::Error) -> bool {
    return error.kind() == std::io::ErrorKind::NotFound;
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
fn enter(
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
///  Remove the directory `name` below `parent` with everything in it;
/// `label` is the path of `parent`,
/// used only in messages.
/// Why:
///   With `expected` set,
/// the directory is removed only when it is that object:
/// the identity is compared by name before the directory is opened and again on the opened object,
/// so a replacement made between the two is left alone.
/// The top directory must be on the device of `parent`.
/// Nothing is followed and nothing outside the directory is touched.
/// An entry
///  that vanishes meanwhile counts as removed.
/// A boundary below the top directory is refused before one entry is unlinked,
/// and one that appears afterwards is refused again where it is met.
/// An entry that cannot be removed or a directory that cannot be entered does not stop the walk:
/// everything else is removed,
/// and the first such refusal is the error.
/// A directory of another account is never entered.
/// Directories are entered with a work stack,
/// so depth costs no recursion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removal = await removeTreeBeneath({ label, parent, name, expected }); // 'removed' | 'absent'
/// ```
pub fn remove_tree_beneath(
    label: &Path,
    parent: &File,
    name: &OsStr,
    expected: Option<ObjectId>,
) -> Result<Removal, String> {
    // What:     `unsafe { libc::geteuid() }` asks the kernel which account this process acts as; `unsafe` marks a call
    //           into C, which the compiler cannot check, and this one cannot fail.
    // Why:      The walk enters only directories of this account.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const owner = process.geteuid();
    // ```
    let rule: WhoseFolders = WhoseFolders {
        owner: unsafe { libc::geteuid() },
        also_another: None,
    };
    return remove_tree_of_one_owner(label, parent, name, expected, rule, &mut None);
}

/// What:
///     `remove_tree_beneath`,
///     which also says at which entry the first refusal was met.
///     `&mut Option<PathBuf>` lends
///     the caller's empty slot for the walk to fill.
/// Why:
///     A later look waits for that entry to change,
///     so it must know which one it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeTreeBeneathNotingWhatStayed(request, stayed: { entry?: string }): Removal
/// ```
pub(crate) fn remove_tree_beneath_noting_what_stayed(
    label: &Path,
    parent: &File,
    name: &OsStr,
    expected: Option<ObjectId>,
    stayed_at: &mut Option<PathBuf>,
) -> Result<Removal, String> {
    // What:     `unsafe` marks the call into C that answers which account this process acts as; it cannot fail.
    // Why:      The walk enters only directories of this account.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = { owner: process.geteuid() };
    // ```
    let rule: WhoseFolders = WhoseFolders {
        owner: unsafe { libc::geteuid() },
        also_another: None,
    };
    return remove_tree_of_one_owner(label, parent, name, expected, rule, stayed_at);
}

/// What:
///     the walk behind `remove_tree_beneath`,
///     with the account number whose directories it may enter stated.
/// Why:
///     A test without root cannot make a directory of another account,
///     so it states another number instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeTreeOfOneOwner({ label, parent, name, expected, owner }): Removal
/// ```
fn remove_tree_of_one_owner(
    label: &Path,
    parent: &File,
    name: &OsStr,
    expected: Option<ObjectId>,
    rule: WhoseFolders,
    stayed_at: &mut Option<PathBuf>,
) -> Result<Removal, String> {
    // What:     `test_only_switches::text` reads one environment variable, and only in a build made for tests; a
    //           release build answers `None`.
    // Why:      A test names one entry whose deletion the walk then refuses, which no account without root can
    //           arrange with a real file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refused = testOnlyText('CLI_GIT_TEST_ONLY_REMOVAL_REFUSES_ENTRY');
    // ```
    let refused: Option<String> = crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::text("CLI_GIT_TEST_ONLY_REMOVAL_REFUSES_ENTRY");
    // The second name is one at which a test ends the process, as a kill in the middle of a deletion does.
    let dies_at: Option<String> = crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::text("CLI_GIT_TEST_ONLY_REMOVAL_DIES_AT_ENTRY");
    let top: PathBuf = label.join(name);
    let device: u64 = failed_at(
        device_of(parent),
        &Describe::new(label, &[]),
        "cannot be examined",
    )?;
    match identity_at(parent, name) {
        Ok(found) => {
            if let Some(wanted) = expected
                && found != wanted
            {
                return Err(format!(
                    "{} is not the object that was set aside ({} instead of {}), so it is left alone",
                    top.display(),
                    found.encode(),
                    wanted.encode()
                ));
            }
        }
        Err(error) if is_gone(&error) => return Ok(Removal::Absent),
        Err(error) => return Err(format!("{} cannot be examined ({error})", top.display())),
    }
    let first: Frame = enter(
        parent,
        name,
        device,
        rule,
        Describe::new(top.as_path(), &[]),
    )?;
    if let Some(wanted) = expected {
        let opened: ObjectId = failed_at(
            identity_of(&first.dir),
            &Describe::new(top.as_path(), &[]),
            "cannot be examined",
        )?;
        if opened != wanted {
            return Err(format!(
                "{} is not the object that was set aside ({} instead of {}), so it is left alone",
                top.display(),
                opened.encode(),
                wanted.encode()
            ));
        }
    }
    // The whole tree is looked at first, and nothing is deleted: a nested subvolume or a mount point anywhere in it
    //  refuses the removal before one entry is unlinked, so the person still has every file the removal was not allowed
    //  to destroy. The walk below checks the same boundary again at each directory, which catches one that appeared in
    //  between.
    path_failure(
        verify_below_entering(&first.dir, top.as_path(), rule),
        top.as_path(),
        "cannot be removed",
    )?;
    // The first thing that could not be removed; the walk goes on past it and answers it at the end.
    let mut first_refusal: Option<String> = None;
    let mut stack: Vec<Frame> = vec![first];
    // The names from the top directory down to the frame being worked on, for messages.
    let mut shown: Vec<OsString> = Vec::new();
    // The path of the frame being worked on, from the names kept in `shown`.
    loop {
        let Some(frame) = stack.last_mut() else { break };
        match frame.entries.pop() {
            Some((entry, true)) => match enter(
                &frame.dir,
                entry.as_os_str(),
                device,
                rule,
                Describe::new(top.as_path(), shown.as_slice()).with_entry(entry.as_os_str()),
            ) {
                Ok(next) => {
                    shown.push(entry);
                    stack.push(next);
                    #[cfg(test)]
                    crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_listing_test_support::after_listing(
                        Describe::new(top.as_path(), shown.as_slice())
                            .path()
                            .as_path(),
                    );
                }
                // What:     `get_or_insert` stores `reason` only while the slot is still empty.
                // Why:      The first refusal is the one answered, and the walk goes on with the other entries.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // firstRefusal ??= reason;
                // ```
                Err(reason) => {
                    stayed_at.get_or_insert_with(|| {
                        return Describe::new(top.as_path(), shown.as_slice()).with_entry(entry.as_os_str()).path();
                    });
                    first_refusal.get_or_insert(reason);
                }
            },
            Some((entry, false)) => {
                if dies_at.as_deref().map(OsStr::new) == Some(entry.as_os_str()) {
                    // What:     `libc::kill(libc::getpid(), libc::SIGKILL)` ends this very process at once, with nothing
                    //           run after it; `unsafe` marks the call into C.
                    // Why:      Only a build made for tests can name an entry here.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // process.kill(process.pid, 'SIGKILL');
                    // ```
                    unsafe {
                        libc::kill(libc::getpid(), libc::SIGKILL);
                    }
                }
                // A test's named entry answers as the kernel answers a deletion it does not allow.
                let outcome: std::io::Result<()> =
                    if refused.as_deref().map(OsStr::new) == Some(entry.as_os_str()) {
                        Err(std::io::Error::from_raw_os_error(libc::EPERM))
                    } else {
                        remove_at(&frame.dir, entry.as_os_str(), false)
                    };
                match outcome {
                    Ok(()) => {}
                    Err(error) if is_gone(&error) => {}
                    Err(error) => {
                        stayed_at.get_or_insert_with(|| {
                            return Describe::new(top.as_path(), shown.as_slice()).with_entry(entry.as_os_str()).path();
                        });
                        first_refusal.get_or_insert(format!(
                            "{} cannot be removed ({error})",
                            Describe::new(top.as_path(), shown.as_slice())
                                .with_entry(entry.as_os_str())
                                .path()
                                .display()
                        ));
                    }
                }
            }
            None => {
                let Some(done) = stack.pop() else { break };
                let holder: &File = match stack.last() {
                    Some(above) => &above.dir,
                    None => parent,
                };
                match remove_at(holder, done.name.as_os_str(), true) {
                    Ok(()) => {}
                    Err(error) if is_gone(&error) => {}
                    // A directory above a refused entry is not empty for that reason, which is already kept.
                    Err(error) if refused_as_not_empty(&error) && first_refusal.is_some() => {}
                    // A directory that was listed and emptied is not the directory the kernel was asked to remove when it is not
                    //  empty there, so the reason says what stands there now rather than the kernel's words alone.
                    Err(error) if refused_as_not_empty(&error) => {
                        stayed_at.get_or_insert_with(|| return Describe::new(top.as_path(), shown.as_slice()).path());
                        first_refusal = Some(
                            refused_because_not_empty(
                                &done.dir,
                                Describe::new(top.as_path(), shown.as_slice())
                                    .path()
                                    .as_path(),
                                top.as_path(),
                            )
                            .to_string(),
                        );
                    }
                    Err(error) => {
                        stayed_at.get_or_insert_with(|| return Describe::new(top.as_path(), shown.as_slice()).path());
                        first_refusal.get_or_insert(format!(
                            "{} cannot be removed ({error})",
                            Describe::new(top.as_path(), shown.as_slice())
                                .path()
                                .display()
                        ));
                    }
                }
                shown.pop();
            }
        }
    }
    // What:     `match` takes the kept refusal apart: `Some(reason)` becomes the failure value `Err(reason)`, and
    //           `None` the success value `Ok(Removal::Removed)`.
    // Why:      A walk that left anything behind must not answer that the tree is gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (firstRefusal !== undefined) throw firstRefusal; return 'removed';
    // ```
    return match first_refusal {
        Some(reason) => Err(reason),
        None => Ok(Removal::Removed),
    };
}

/// Tree removal controls stay out of the release executable.
#[cfg(test)]
#[path = "removing_a_folder_tree_below_a_held_parent_folder_tests.rs"]
mod tests;
