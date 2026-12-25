use super::subvolume_remove_walk_boundary_and_refusal::{
    WalkRefusal,
    boundary_met_after_the_listing,
    refused_words,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::remove_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::device_of;
/// Import the opening of a folder for its facts alone.
/// What:
///     `handle_directory_at` opens a name below a held folder without asking to read it,
/// following no link and crossing no mount.
/// Why:
///     The owner is read before anything opens a folder up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { handleDirectoryAt } from './openBeneath';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::handle_directory_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::handle_path;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_permissions::{
    open_directory_widening,
    widen_directory,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_walk_boundary_and_refusal::A_MOUNT_POINT;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_walk_boundary_and_refusal::ANOTHER_FILESYSTEM;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_walk_boundary_and_refusal::Boundary;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_walk_boundary_and_refusal::refused_as_not_empty;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_walk_boundary_and_refusal::what_is_there_now;
use std::ffi::{
    OsStr,
    OsString,
};
use std::fs::File;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};

/// The inode number btrfs gives the empty directory that stands for a nested subvolume in a snapshot (`BTRFS_EMPTY_SUBVOL_DIR_OBJECTID`):
///  it reports a device of its own,
/// yet holds nothing and belongs to the snapshot being removed.
pub(crate) const EMPTY_SUBVOLUME_PLACEHOLDER_INODE: u64 = 2;

/// Which of the two passes is running.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Pass {
    /// Visit every directory and delete nothing.
    Check,
    /// Delete every entry,
    /// directories last.
    Remove,
}

/// One directory on the work stack:
/// its handle,
/// its name in the parent,
/// its path for a message,
/// and the entries still to visit.
struct Frame {
    /// The directory's descriptor.
    directory: File,
    /// The name in the parent frame's directory;
    /// absent for the top.
    name: Option<OsString>,
    /// The directory's own path,
    /// which a message about an entry below it needs and which the stack's own borrow cannot give.
    path: PathBuf,
    /// Entries not visited yet,
    /// each with whether it is a directory (a link is not one).
    pending: Vec<(OsString, bool)>,
}

/// The entries of an open directory,
/// each with whether it is a directory;
/// only the directories when `directories_only`.
pub(crate) fn list(
    directory: &File,
    directories_only: bool,
) -> std::io::Result<Vec<(OsString, bool)>> {
    let mut entries: Vec<(OsString, bool)> = Vec::new();
    for found in std::fs::read_dir(handle_path(directory))? {
        let item: std::fs::DirEntry = found?;
        let is_directory: bool = item.file_type()?.is_dir();
        if is_directory || !directories_only {
            entries.push((item.file_name(), is_directory));
        }
    }
    return Ok(entries);
}

/// What:
///  Whether the caller named `path` as a folder it owns,
/// so the walk neither visits nor deletes it.
/// Why:
///   A caller that keeps its own state below the top removes it by itself,
/// and the answer is asked of every entry the walk meets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const own = isTheCallersOwn(except, path); // boolean
/// ```
fn is_the_callers_own(
    except: &[&Path],
    path: &Path,
) -> bool {
    for owned in except {
        if *owned == path {
            return true;
        }
    }
    return false;
}

/// The path of the entry `name` inside the directory the frame holds,
/// for messages and for the question whether a caller owns it.
fn shown_path(
    frame: &Frame,
    name: &OsStr,
) -> PathBuf {
    return frame.path.join(name);
}

/// What:
///  The refusal of a directory the kernel would not remove because it is not empty,
///  although the removal listed that directory and removed every entry of the listing.
/// Why:
///   A directory is listed once,
/// so a nested subvolume,
/// a mount point or an entry that appears after that listing is not among what the removal removes;
/// the kernel then refuses the emptied directory as not empty,
/// and its words alone tell the person nothing about what stands there or what to do about it.
/// The directory is looked at again through the descriptor the removal still holds:
/// a boundary below it is named with the ways forward,
/// and the entries that appeared are named as what the removal deletes nothing of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = refusedBecauseNotEmpty(dir, listed, top); // names the boundary, the entries that appeared, or the name that changed
/// ```
pub(crate) fn refused_because_not_empty(
    directory: &File,
    listed: &Path,
    top: &Path,
) -> std::io::Error {
    return match walk(directory, listed, Pass::Check, &[], None) {
        Err(WalkRefusal::Boundary(found)) => boundary_met_after_the_listing(listed, top, &found),
        Err(WalkRefusal::Failed(error)) => std::io::Error::new(
            error.kind(),
            format!(
                "{listed} cannot be removed although the entries it listed are already removed, and what is in it now cannot be examined ({error})",
                listed = listed.display()
            ),
        ),
        Ok(()) => what_is_there_now(directory, listed, top),
    };
}

/// What:
///  Walk the tree below `top` and,
/// in the removal pass,
/// delete it (not `top` itself),
/// answering the first boundary that stops the walk.
/// Why:
///   Both passes stop at a boundary,
/// and what a caller does with it differs:
/// the removal words it as the refusal of `top`,
/// and a caller that refuses before it starts needs the path itself.
///  A boundary stops the walk in either pass,
/// because nothing below it is part of the tree being removed.
/// A caller that owns folders below `top` names them as `except`:
/// they are neither visited nor deleted here,
/// because what stands in them is that caller's own to remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stopped = walk(top, shown, Pass.Remove, []); // a WalkRefusal, or nothing refused when the whole tree went
/// ```
fn walk(
    top: &File,
    shown: &Path,
    pass: Pass,
    except: &[&Path],
    only: Option<WhoseFolders>,
) -> Result<(), WalkRefusal> {
    let baseline: u64 = device_of(top).map_err(WalkRefusal::Failed)?;
    // A directory the user does not own keeps its mode; the removal below then reports the operating system's refusal.
    let _top_widened = widen_directory(top);
    let mut stack: Vec<Frame> = vec![Frame {
        directory: top.try_clone().map_err(WalkRefusal::Failed)?,
        name: None,
        path: shown.to_path_buf(),
        pending: list(top, pass == Pass::Check).map_err(WalkRefusal::Failed)?,
    }];
    while let Some(frame) = stack.last_mut() {
        let Some((name, is_directory)) = frame.pending.pop() else {
            let Some(done) = stack.pop() else { break };
            if pass == Pass::Remove
                && let (Some(name), Some(parent)) = (done.name.as_ref(), stack.last())
                && let Err(error) = remove_at(&parent.directory, name, true)
            {
                // A directory that was listed and emptied is not the directory the kernel was asked to remove when it is not
                //  empty there, so the look below says what stands there now and leaves it as it is.
                if refused_as_not_empty(&error) {
                    return Err(WalkRefusal::Failed(refused_because_not_empty(
                        &done.directory,
                        done.path.as_path(),
                        shown,
                    )));
                }
                return Err(WalkRefusal::Failed(std::io::Error::new(
                    error.kind(),
                    format!("{} cannot be removed ({error})", done.path.display()),
                )));
            }
            continue;
        };
        // The entry's own path decides two things: whether the caller owns it, and what a message names.
        let path: PathBuf = shown_path(frame, &name);
        if is_the_callers_own(except, path.as_path()) {
            continue;
        }
        if !is_directory {
            if let Err(error) = remove_at(&frame.directory, &name, false) {
                return Err(WalkRefusal::Failed(std::io::Error::new(
                    error.kind(),
                    format!("{} cannot be removed ({error})", path.display()),
                )));
            }
            continue;
        }
        // What:     `if let Some(..) = .. && let Ok(..) = ..` runs the block only when each step succeeds;
        //           `handle_directory_at` opens the folder for its facts alone, which needs no permission on it.
        // Why:      A folder of another account is passed over before anything would open it up or list it. An
        //           opening that fails here, as at a mount point, is judged by the opening that follows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (only && !only.mayBeEntered(statOrUndefined(name))) continue;
        // ```
        if let Some(rule) = only
            && let Ok(handle) = handle_directory_at(&frame.directory, &name)
            && let Ok(facts) = handle.metadata()
            && !rule.may_be_entered(&facts)
        {
            continue;
        }
        let opened: std::io::Result<File> = open_directory_widening(&frame.directory, &name);
        let child: File = match opened {
            Ok(child) => child,
            Err(error) if error.raw_os_error() == Some(libc::EXDEV) => {
                return Err(WalkRefusal::Boundary(Boundary {
                    path,
                    what: A_MOUNT_POINT,
                }));
            }
            Err(error) => {
                return Err(WalkRefusal::Failed(std::io::Error::new(
                    error.kind(),
                    format!(
                        "{} cannot be opened without following a link ({error})",
                        path.display()
                    ),
                )));
            }
        };
        let child_facts: std::fs::Metadata = child.metadata().map_err(WalkRefusal::Failed)?;
        if child_facts.dev() != baseline && child_facts.ino() != EMPTY_SUBVOLUME_PLACEHOLDER_INODE {
            return Err(WalkRefusal::Boundary(Boundary {
                path,
                what: ANOTHER_FILESYSTEM,
            }));
        }
        let _child_widened = widen_directory(&child);
        let pending: Vec<(OsString, bool)> =
            list(&child, pass == Pass::Check).map_err(WalkRefusal::Failed)?;
        #[cfg(test)]
        let just_listed: PathBuf = path.clone();
        stack.push(Frame {
            directory: child,
            name: Some(name),
            path,
            pending,
        });
        #[cfg(test)]
        {
            if pass == Pass::Remove {
                crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_listing_test_support::after_listing(
                    just_listed.as_path(),
                );
            }
        }
    }
    return Ok(());
}

/// What:
///  Visit every directory below `top` and fail on the first nested subvolume or mount point;
/// delete nothing.
///  Directories the owner cannot read get the owner's access first (a change of mode,
/// never of content).
/// Why:
///   The removal that follows is refused as a whole before it changes anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await verifyBelow(top, shown);
/// ```
pub fn verify_below(
    top: &File,
    shown: &Path,
) -> std::io::Result<()> {
    return refused_words(walk(top, shown, Pass::Check, &[], None), shown);
}

/// What:
///     the same look as `verify_below`,
///     passing over every folder the walk that follows will not enter.
/// Why:
///     A folder of another account is left alone by both,
///     so it does not keep the rest of the tree from being deleted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// verifyBelowEntering(top, shown, rule);
/// ```
pub(super) fn verify_below_entering(
    top: &File,
    shown: &Path,
    rule: WhoseFolders,
) -> std::io::Result<()> {
    return refused_words(walk(top, shown, Pass::Check, &[], Some(rule)), shown);
}

/// What:
///  Delete everything below `top` (not `top` itself),
/// refusing a nested subvolume or mount point wherever one is met.
/// Why:
///   See the module description.
/// `shown` is the path that messages use for `top`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await emptyDirectory(top, shown);
/// ```
pub fn empty_directory(
    top: &File,
    shown: &Path,
) -> std::io::Result<()> {
    return refused_words(walk(top, shown, Pass::Remove, &[], None), shown);
}

/// What:
///     `empty_directory`,
///     with the entry `last` of `top` deleted after every other entry is gone.
/// Why:
///     A worktree registration is told apart by its `gitdir` record.
///     A walk that deleted it early and was then cut short would leave a registration that names no folder,
///     which nothing can finish.
///     With the record going last,
///     what a cut-off walk leaves still names its worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await emptyDirectoryTakingLast(top, shown, 'gitdir');
/// ```
pub(crate) fn empty_directory_taking_last(
    top: &File,
    shown: &Path,
    last: &str,
) -> std::io::Result<()> {
    // What:     `join` appends a name to a path; `PathBuf` is the owned path, `Path` the borrowed one.
    // Why:      the walk leaves out the entry at exactly this path.
    let kept: PathBuf = shown.join(last);
    // What:     `?` returns the error to our caller at once.
    // Why:      `last` stays when anything else could not be deleted.
    refused_words(
        walk(top, shown, Pass::Remove, &[kept.as_path()], None),
        shown,
    )?;
    // What:     `match` on the deletion: an entry that is not there is no failure.
    // Why:      not every folder holds it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { unlinkSync(join(shown, last)); } catch (error) { if (error.code !== 'ENOENT') throw error; }
    // ```
    return match remove_at(top, OsStr::new(last), false) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(std::io::Error::new(
            error.kind(),
            format!("{} cannot be removed ({error})", kept.display()),
        )),
        _gone => Ok(()),
    };
}

/// What:
///  The first subvolume or mount point below `top`,
/// or nothing when the tree holds neither;
/// deletes nothing.
/// Why:
///   A caller that refuses before it starts needs the path it found,
/// not the sentence `verify_below` words it as,
/// and it needs the same walk the emptying makes,
/// so the two cannot disagree about what is below.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const found = findBoundaryBelow(top, shown); // Boundary | undefined
/// ```
pub fn find_boundary_below(
    top: &File,
    shown: &Path,
) -> std::io::Result<Option<Boundary>> {
    return find_boundary_below_except(top, shown, &[]);
}

/// What:
///  The same walk with the folders the caller owns left out of it,
/// or nothing when the rest of the tree holds neither a subvolume nor a mount point.
/// Why:
///   A caller that keeps its own state in folders below `top` and removes them by itself needs the proof of
///  everything else:
/// a volume a fill made there in the moments since that folder was cleared is the caller's own,
/// and refusing it
///  as somebody else's would stop a removal over state this program made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const found = findBoundaryBelowExcept(top, shown, [callingFolder]); // Boundary | undefined
/// ```
pub fn find_boundary_below_except(
    top: &File,
    shown: &Path,
    except: &[&Path],
) -> std::io::Result<Option<Boundary>> {
    return match walk(top, shown, Pass::Check, except, None) {
        Ok(()) => Ok(None),
        Err(WalkRefusal::Boundary(found)) => Ok(Some(found)),
        Err(WalkRefusal::Failed(error)) => Err(error),
    };
}

/// What:
///     which folders a walk may enter:
///     those of one account,
///     less one more named by its inode.
///     `u32` is the width of an account number and `u64` of an inode.
/// Why:
///     A folder of another account is not this account's to open up,
///     list or empty.
///     The second field is for a test without root,
///     which cannot give a folder away and names one instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhoseFolders = { owner: number; alsoAnother?: bigint };
/// ```
#[derive(Clone, Copy)]
pub(super) struct WhoseFolders {
    /// The account whose folders are entered.
    pub(super) owner: u32,
    /// One folder treated as another account's.
    pub(super) also_another: Option<u64>,
}

impl WhoseFolders {
    /// What:
    ///     whether the folder these facts describe may be entered.
    ///     `&self` borrows the rule.
    /// Why:
    ///     The btrfs stand-in of a nested subvolume holds nothing and takes its owner from the snapshot.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mayBeEntered(facts: Stats): boolean
    /// ```
    pub(super) fn may_be_entered(
        &self,
        facts: &std::fs::Metadata,
    ) -> bool {
        if facts.ino() == EMPTY_SUBVOLUME_PLACEHOLDER_INODE {
            return true;
        }
        return facts.uid() == self.owner && self.also_another != Some(facts.ino());
    }
}

/// Walk controls stay out of the release executable.
#[cfg(test)]
#[path = "emptying_a_held_folder_step_by_step_tests.rs"]
mod tests;
