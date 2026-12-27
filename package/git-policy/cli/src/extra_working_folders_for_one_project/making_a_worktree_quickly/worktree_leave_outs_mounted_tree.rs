//! What:
//!  The mounted clone as the reconciliation's tree:
//!  listing folders beneath the clone root and giving each folder its ZFS identity.
//! Why:
//!  A changed or new left-out folder needs its object number,
//!  generation and mode in the list this add writes;
//!  the mount's inode number is the ZFS object number and the pool answer adds the generation and mode,
//!  with a zero generation fallback when the pool cannot be asked.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const tree = new MountedSnapshotTree(cloneRoot, ownSnapshotName);
//! tree.childrenOf('some/folder'); // [{ name, folder, standIn }]
//! tree.identityOf('node_modules'); // { object, generation, mode }
//! ```

use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_list_format::ObjectIdentity;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_changes::{
    LiveTwoSnapshots,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_pool_types::{
    ObjectsOfTwoSnapshots,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_leave_out_changes_reconciler::{
    ListedChild,
    TreeOfTheSnapshot,
};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// The mounted clone as the reconciliation's tree,
/// with each folder's ZFS identity from the add's own snapshot when the pool answers.
pub(crate) struct MountedSnapshotTree<'a> {
    /// The mounted clone's root.
    root: &'a Path,
    /// The add's own origin snapshot's name.
    snapshot: &'a str,
    /// The pool pair (the snapshot with itself),
    /// opened on first identity ask.
    live: Option<LiveTwoSnapshots>,
}

impl<'a> MountedSnapshotTree<'a> {
    /// The tree of the mounted clone for one add's own snapshot.
    pub(crate) fn new(
        root: &'a Path,
        snapshot: &'a str,
    ) -> MountedSnapshotTree<'a> {
        return MountedSnapshotTree {
            root,
            snapshot,
            live: None,
        };
    }

    /// The path of one relative folder.
    fn path_of(
        &self,
        relative: &[u8],
    ) -> PathBuf {
        if relative.is_empty() {
            return self.root.to_path_buf();
        }
        return self.root.join(OsStr::from_bytes(relative));
    }
}

impl TreeOfTheSnapshot for MountedSnapshotTree<'_> {
    fn children_of(
        &mut self,
        relative: &[u8],
    ) -> Result<Vec<ListedChild>, String> {
        let directory: PathBuf = self.path_of(relative);
        let listing = match std::fs::read_dir(directory.as_path()) {
            Ok(listing) => listing,
            Err(error) => {
                return Err(format!(
                    "the folder {} cannot be listed ({error})",
                    directory.display()
                ));
            }
        };
        let mut children: Vec<ListedChild> = Vec::new();
        for item in listing {
            let entry = match item {
                Ok(entry) => entry,
                Err(error) => {
                    return Err(format!(
                        "the folder {} cannot be listed ({error})",
                        directory.display()
                    ));
                }
            };
            let name: Vec<u8> = entry.file_name().as_bytes().to_vec();
            let kind = match entry.file_type() {
                Ok(kind) => kind,
                Err(error) => {
                    return Err(format!(
                        "the type of {} cannot be read ({error})",
                        entry.path().display()
                    ));
                }
            };
            let metadata = match entry.metadata() {
                Ok(metadata) => metadata,
                Err(error) => {
                    return Err(format!(
                        "the facts of {} cannot be read ({error})",
                        entry.path().display()
                    ));
                }
            };
            children.push(ListedChild {
                name,
                folder: kind.is_dir(),
                stand_in: metadata.ino() == 2,
            });
        }
        return Ok(children);
    }

    fn contains_folder(
        &mut self,
        relative: &[u8],
    ) -> Result<bool, String> {
        let path: PathBuf = self.path_of(relative);
        return match std::fs::symlink_metadata(path.as_path()) {
            Ok(_found) => Ok(true),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(format!(
                "the folder {} cannot be examined ({error})",
                path.display()
            )),
        };
    }

    fn identity_of(
        &mut self,
        relative: &[u8],
    ) -> Result<ObjectIdentity, String> {
        let path: PathBuf = self.path_of(relative);
        let metadata = match std::fs::symlink_metadata(path.as_path()) {
            Ok(metadata) => metadata,
            Err(error) => {
                return Err(format!(
                    "the folder {} cannot be examined ({error})",
                    path.display()
                ));
            }
        };
        let object: u64 = metadata.ino();
        let mode: u32 = metadata.mode();
        if self.live.is_none() {
            self.live = LiveTwoSnapshots::open(self.snapshot, self.snapshot).ok();
        }
        if let Some(live) = self.live.as_mut()
            && let Ok(Some(found)) = live.facts(false, object)
        {
            return Ok(found.identity);
        }
        return Ok(ObjectIdentity {
            object,
            generation: 0,
            mode,
        });
    }

    fn identities_of(
        &mut self,
        relatives: &[&[u8]],
    ) -> Vec<Result<ObjectIdentity, String>> {
        let mut results: Vec<Result<ObjectIdentity, String>> = Vec::with_capacity(relatives.len());
        let mut local: Vec<(usize, ObjectIdentity)> = Vec::new();
        for (index, relative) in relatives.iter().enumerate() {
            let path: PathBuf = self.path_of(relative);
            match std::fs::symlink_metadata(path.as_path()) {
                Ok(metadata) => {
                    let found: ObjectIdentity = ObjectIdentity {
                        object: metadata.ino(),
                        generation: 0,
                        mode: metadata.mode(),
                    };
                    local.push((index, found));
                    results.push(Ok(found));
                }
                Err(error) => results.push(Err(format!(
                    "the folder {} cannot be examined ({error})",
                    path.display()
                ))),
            }
        }
        if self.live.is_none() {
            self.live = LiveTwoSnapshots::open(self.snapshot, self.snapshot).ok();
        }
        let Some(live) = self.live.as_mut() else {
            return results;
        };
        let asks: Vec<(bool, u64)> = local
            .iter()
            .map(|(_index, found)| return (false, found.object))
            .collect();
        let answers = live.facts_many(asks.as_slice());
        for ((index, found), answer) in local.into_iter().zip(answers) {
            if let Ok(Some(asked)) = answer {
                results[index] = Ok(asked.identity);
            } else {
                results[index] = Ok(found);
            }
        }
        return results;
    }
}
