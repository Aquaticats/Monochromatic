//! What:
//!  The entries a snapshot's leave-out sets aside:
//! the record of where they go and how many were moved,
//! the checks and sweeps it applies to them,
//! whether a name is another command's stage container,
//! the sweep that removes those from a directory moved whole,
//! whether an entry is a directory at all,
//! and which trash in the trash parent is this add's own.
//! Why:
//!  The leave-out moves other checkouts and caches whole,
//! and a container stands beside the destination of one add,
//!  so it can sit inside such a directory:
//! the sweep is what finds it there.
//! A container holds another worktree's ignored state,
//! credentials included,
//! and the trash stands inside the new worktree until the emptying runs,
//! so it is removed while the leave-out runs rather than moved.
//! These are the checks the walk asks about one entry at a time,
//! and the record the walk keeps of them,
//! kept in a file of their own so the walk itself stays readable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { namesTheContainer, sweepContainers, inheritedTrashEntries } = setAsideEntries;
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::{
    ObjectId, identity_of,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::plain_components;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_directory_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_walk_chain::open_directory_beneath;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_about_worktrees_and_large_files::message_when_a_step_on_a_path_fails::path_failure;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::{
    entry_name,
    is_trash_name,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::removing_a_folder_tree_below_a_held_parent_folder::remove_tree_beneath;
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_set_aside::Trash;
use std::ffi::OsString;
use std::fs::File;
use std::os::unix::fs::MetadataExt as _;
use std::path::{
    Path,
    PathBuf,
};

#[path = "worktree_trash_sweep_containers_in_worktree_folders.rs"]
pub(super) mod sweep_containers_in_worktree_folders;

use sweep_containers_in_worktree_folders::{
    Sweep,
    is_dir_kind,
    names_the_container,
    sweep_containers,
};

/// What:
/// A copied worktree held open across the wait for its neighbours.
/// Why:
/// The caller must check the held directory even when a private stage needs removal.
/// A change to the directory itself also calls for a new sweep before the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckedCopy = { folder: OpenDirectory; clearAt?: [number, number] };
/// ```
pub(super) struct CheckedCopy {
    /// Held until the caller checks the name.
    directory: File,
    /// Only an inspection that found no private stage can save a second walk.
    clear_at: Option<(i64, i64)>,
}

/// The change time of the held directory itself.
fn changed(directory: &File) -> std::io::Result<(i64, i64)> {
    let found = directory.metadata()?;
    return Ok((found.ctime(), found.ctime_nsec()));
}

/// Where left-out directories go:
/// into one trash directory when there is one,
/// else they are removed in place.
pub(crate) struct Aside {
    /// The snapshot,
    /// held open;
    /// every directory moved or removed is reached from it by plain names.
    pub(crate) root: File,
    /// The path of the snapshot,
    /// for messages.
    pub(crate) stage: PathBuf,
    /// The trash directory,
    /// absent when the leave-out removes in the foreground.
    pub(crate) trash: Option<Trash>,
    /// The identity of each directory moved into the trash,
    /// in the order moved.
    pub(crate) entries: Vec<ObjectId>,
    /// How many directories were set aside.
    pub(crate) count: usize,
    /// The folders this source's worktrees are made in,
    /// relative to the snapshot root;
    /// the sweep visits only these inside each directory moved whole.
    pub(crate) worktree_folders: Vec<PathBuf>,
}

impl Aside {
    /// The held directory that contains `relative`,
    /// and the entry's name in it.
    fn holder(
        &self,
        relative: &Path,
    ) -> Result<(File, OsString), String> {
        let names: Vec<OsString> = path_failure(
            plain_components(relative),
            relative,
            "is not a plain path inside the snapshot",
        )?;
        let Some((name, parents)) = names.split_last() else {
            return Err(format!("{} names the snapshot itself", relative.display()));
        };
        let parent: File = path_failure(
            open_directory_beneath(&self.root, parents),
            self.stage.join(relative).as_path(),
            "is reached through a link or another mount in the snapshot",
        )?;
        return Ok((parent, name.clone()));
    }

    /// Set one directory aside by renaming it into the trash,
    /// or remove it when there is no trash or when it is another command's stage container;
    /// `relative` is its path below the snapshot.
    /// Why:
    ///   A stage container holds another worktree's ignored state,
    /// credentials included,
    /// and it is removed here,
    ///  before the snapshot is installed,
    /// because the trash stands inside the new worktree until the emptying runs and a
    ///  command that runs `git add --all` in that window stages what it holds;
    /// emptying the trash afterwards does not take those blobs out of the index.
    /// Everything else still waits for the emptying,
    /// so the add pays only the container's own removal.
    pub(crate) fn put(
        &mut self,
        relative: &Path,
    ) -> Result<(), String> {
        if !names_the_container(relative) {
            let (holder, name) = self.holder(relative)?;
            let shown = self.stage.join(relative);
            let directory = path_failure(
                open_directory_at(&holder, &name),
                &shown,
                "is not a plain directory",
            )?;
            sweep_containers(
                &directory,
                &shown,
                self.worktree_folders.as_slice(),
                Sweep::Remove,
            )?;
        }
        return self.move_or_remove(relative);
    }

    /// Inspect a copied worktree without changing it or anything below it.
    /// A private stage requires the ordinary ordered sweep.
    pub(super) fn inspect_copy(
        &self,
        relative: &Path,
    ) -> Result<CheckedCopy, String> {
        let (holder, name) = self.holder(relative)?;
        let shown = self.stage.join(relative);
        let directory = path_failure(
            open_directory_at(&holder, &name),
            &shown,
            "is not a plain directory",
        )?;
        let stamp = path_failure(changed(&directory), &shown, "cannot be examined")?;
        // Keep the same handle for both outcomes. A stage changes what the
        // caller must do with this copy, never which copy it may touch.
        let needs_sweep = names_the_container(relative)
            || sweep_containers(
                &directory,
                &shown,
                self.worktree_folders.as_slice(),
                Sweep::Inspect,
            )?;
        return Ok(CheckedCopy {
            directory,
            clear_at: (!needs_sweep).then_some(stamp),
        });
    }

    /// The calling thread handles each copied pointer and its trash entry in input order.
    pub(super) fn put_copy(
        &mut self,
        relative: &Path,
        checked: Option<CheckedCopy>,
    ) -> Result<(), String> {
        let shown = self.stage.join(relative);
        let cleared = match checked {
            Some(copy) => {
                let (holder, name) = self.holder(relative)?;
                let original =
                    path_failure(identity_of(&copy.directory), &shown, "cannot be examined")?;
                // Open the name through the same no-link and no-mount walk.
                let at_name = path_failure(
                    open_directory_at(&holder, &name),
                    &shown,
                    "is not a plain directory",
                )?;
                let current = path_failure(identity_of(&at_name), &shown, "cannot be examined")?;
                if current != original {
                    return Err(format!(
                        "{} changed after its directory scan. Nothing there was set aside. Check the folder before retrying the add.",
                        shown.display()
                    ));
                }
                let now = path_failure(changed(&copy.directory), &shown, "cannot be examined")?;
                Some(now) == copy.clear_at
            }
            None => false,
        };
        unlink_pointer(&shown)?;
        if cleared {
            return self.move_or_remove(relative);
        }
        return self.put(relative);
    }

    /// Only the calling thread assigns a manifest entry number.
    fn move_or_remove(
        &mut self,
        relative: &Path,
    ) -> Result<(), String> {
        let shown = self.stage.join(relative);
        let (parent, name) = self.holder(relative)?;
        match (names_the_container(relative), self.trash.as_ref()) {
            (false, Some(trash)) => {
                let to: String = entry_name(self.entries.len());
                let moved: ObjectId =
                    trash.set_aside(&parent, name.as_os_str(), to.as_str(), shown.as_path())?;
                self.entries.push(moved);
            }
            _ => {
                path_failure(
                    remove_tree_beneath(
                        shown.parent().unwrap_or(self.stage.as_path()),
                        &parent,
                        name.as_os_str(),
                        None,
                    ),
                    shown.as_path(),
                    "cannot be removed",
                )?;
            }
        }
        self.count += 1;
        return Ok(());
    }
}

/// Unlink the `.git` file of a copied directory,
/// when it is a file;
/// a `.git` directory is a repository of its own and stays.
pub(super) fn unlink_pointer(directory: &Path) -> Result<(), String> {
    let pointer: PathBuf = directory.join(".git");
    match std::fs::symlink_metadata(&pointer) {
        Ok(metadata) if metadata.is_file() => {
            return path_failure(
                std::fs::remove_file(&pointer),
                pointer.as_path(),
                "cannot be unlinked",
            );
        }
        Ok(_) => return Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(format!(
                "{} cannot be examined ({error})",
                pointer.display()
            ));
        }
    }
}

/// What:
///  Whether a listed entry is a directory.
/// Why:
///   Only directories are trash entries;
/// a file the person put there is none of this add's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isDirectoryEntry = (entry: DirEntry) => entry.fileType().isDirectory();
/// ```
fn is_directory_entry(entry: &std::fs::DirEntry) -> bool {
    return entry.file_type().is_ok_and(is_dir_kind);
}

/// What:
///  The name of the trash this add made,
/// for the caller that has to tell its own from an earlier add's.
/// Why:
///   The own name is the one entry of the trash parent that this add must not move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trashName = (trash: Trash) => trash.name;
/// ```
fn trash_name(trash: &Trash) -> &str {
    return trash.name();
}

/// What:
///  The directories an earlier add left in the trash parent of the source,
/// as paths below the snapshot,
///  except this add's own trash and any trash only the stage holds.
/// Why:
///   A kill before the emptying leaves them there,
/// and the walk skips the trash parent so that this add's own trash is not moved into itself;
/// naming them from the parent's listing and the source's own path is what tells the two apart.
/// Only a directory named the way the wrapper names a trash,
/// present in the source,
/// and carrying its own manifest that matches its identity is one the wrapper can prove it made:
/// the parent is kept out of every commit,
/// so a person may keep their own directories there,
/// and moving a directory nothing proves into this add's trash would let the service delete it.
/// A kept trash only the stage holds is the kept trash of this add's earlier run or a second trash of it,
/// so it stays where it is.
/// The parent is reached through the held handle of the snapshot and listed once,
/// so a name that is not text is carried by its bytes.
/// A manifest an earlier release wrote still proves its trash.
/// The manifest inside a trash is also what lets a record-less one be emptied
/// outside a copy (`worktree_trash_own_manifest.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readdir(join(stage, TRASH_PARENT)).filter((name) => isTrashName(name) && name !== trash?.name && existsSync(join(sourceRoot, TRASH_PARENT, name)) && readTrashManifest(stage, name)).map((name) => join(TRASH_PARENT, name));
/// ```
pub(crate) fn inherited_trash_entries(
    stage: &Path,
    source_root: &Path,
    aside: &Aside,
) -> Result<Vec<PathBuf>, String> {
    let parent: PathBuf = stage.join(TRASH_PARENT);
    let mut found: Vec<PathBuf> = Vec::new();
    let listed = match std::fs::read_dir(parent.as_path()) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(found),
        Err(error) => return Err(format!("{} cannot be listed ({error})", parent.display())),
    };
    let own: Option<&str> = aside.trash.as_ref().map(trash_name);
    for listed_entry in listed {
        let entry: std::fs::DirEntry =
            path_failure(listed_entry, parent.as_path(), "cannot be listed")?;
        let name: OsString = entry.file_name();
        if own == name.to_str() || !is_directory_entry(&entry) {
            continue;
        }
        let Some(name_text) = name.to_str() else {
            continue;
        };
        // A name that is not the wrapper's shape of a trash is the person's own directory, and the snapshot carries it into the new
        //  worktree as it is.
        if !is_trash_name(name_text) {
            continue;
        }
        // A trash whose own manifest matches its directory is proved the wrapper's; one that cannot show it stays as it is.
        let Some(manifest) = crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_own_manifest::read(stage, name_text) else {
            continue;
        };
        // A kept trash only the stage holds is this add's own kept trash or a second trash of this add, never one the source carried.
        if manifest.kept && !source_root.join(TRASH_PARENT).join(name_text).exists() {
            continue;
        }
        found.push(Path::new(TRASH_PARENT).join(name));
    }
    return Ok(found);
}
