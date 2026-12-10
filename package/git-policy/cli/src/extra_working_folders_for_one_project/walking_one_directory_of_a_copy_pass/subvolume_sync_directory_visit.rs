//! What:
//!  The walk of one directory of a tree pass:
//! the test-only callback a control installs,
//! opening the destination directory,
//! listing the source directory and handling every entry the deletion pass must remove,
//! and forgetting a folder the pass made for a source folder that held nothing but another
//! command's stage container.
//! Why:
//!  One idempotent pass makes a destination match a source,
//! and this is the step that reads one directory of it;
//! the dispatch of one source child by its type is `subvolume_sync_source_child.rs`,
//! the copying of one entry is `subvolume_sync_copy_one_entry.rs`,
//! and the pass that drives these steps is `subvolume_sync.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await pass.visit(relative, stack); // delete extras, then handle each source child
//! ```

use crate::converting_the_main_checkout::subvolume_anchor::Anchor;
use crate::converting_the_main_checkout::subvolume_error::MigrateError;
use crate::converting_the_main_checkout::subvolume_sync_pass_state_and_checks::*;
use crate::safe_file_saving::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_bytes_of;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_prune::{
    holds_only_private_stages,
    names_a_private_stage,
};
use std::collections::HashSet;
use std::ffi::OsString;
use std::fs::Metadata;
use std::path::{
    Path,
    PathBuf,
};

//region A test-only seam: one callback for every entry a pass examines
#[cfg(test)]
thread_local! {
    // The callback a control installs to change one entry *during* a pass, after the pass reached it; nothing in a release
    // build reads or sets it.
    static ENTRY_WATCH: std::cell::RefCell<Option<Box<dyn FnMut(&Path)>>> = const { std::cell::RefCell::new(None) };
}

/// What:
///  Install `watch` to run for every entry a pass examines on this thread,
///  or clear the callback with `None`.
/// Why:
///   A control of what a pass cannot see must change a file at a point no other seam reaches:
/// the pass
///  has compared that entry and will not look at it again.
/// The callback runs on this thread only,
/// so two controls in
///  one process cannot see each other's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// watchEntries((path) => { ... });
/// ```
#[cfg(test)]
pub(crate) fn watch_entries(watch: Option<Box<dyn FnMut(&Path)>>) {
    ENTRY_WATCH.with(|slot| {
        *slot.borrow_mut() = watch;
    });
}

/// Run the installed callback for the entry at `path`,
/// if a control installed one.
#[cfg(test)]
fn note_entry(path: &Path) {
    ENTRY_WATCH.with(|slot| {
        // The borrow ends before the callback runs nothing of this module's, so it cannot re-enter the slot.
        let mut installed = slot.borrow_mut();
        if let Some(watch) = installed.as_mut() {
            watch(path);
        }
    });
}
//endregion

impl Pass<'_> {
    /// Open the destination directory of a relative path.
    ///  `Ok(None)` means it was replaced by something else during an update-only pass,
    /// which keeps it and lists it.
    pub(crate) fn open_destination(
        &mut self,
        relative: &Path,
    ) -> Result<Option<Anchor>, MigrateError> {
        return match Anchor::open_below(self.destination, relative) {
            Ok(anchor) => Ok(Some(anchor)),
            Err(error)
                if is_replaced(&error)
                    && self.options.update_only
                    && !relative.as_os_str().is_empty() =>
            {
                self.stats.conflicts.push(relative.to_path_buf());
                Ok(None)
            }
            Err(error) => Err(MigrateError::io(
                "open the directory",
                self.shown(relative).as_path(),
                &error,
            )),
        };
    }

    /// Handle one directory:
    /// delete extras,
    /// then handle each source child.
    pub(crate) fn visit(
        &mut self,
        relative: &Path,
        stack: &mut Vec<Work>,
    ) -> Result<(), MigrateError> {
        let source_directory: PathBuf = self.source.join(relative);
        let listing: std::fs::ReadDir = match vanished_is_counted(
            std::fs::read_dir(&source_directory),
            &mut self.stats.vanished,
        ) {
            Ok(Some(found)) => found,
            Ok(None) => return Ok(()),
            Err(error) => {
                return Err(MigrateError::UnreadableDirectory {
                    path: source_directory,
                    reason: error.to_string(),
                });
            }
        };
        let Some(anchor) = self.open_destination(relative)? else {
            return Ok(());
        };
        make_writable(&anchor, self.shown(relative).as_path())?;
        let mut names: HashSet<OsString> = HashSet::new();
        let mut children: Vec<(OsString, Metadata)> = Vec::new();
        for item in listing {
            let entry: std::fs::DirEntry = match item {
                Ok(found) => found,
                Err(error) => {
                    return Err(MigrateError::UnreadableDirectory {
                        path: source_directory.clone(),
                        reason: error.to_string(),
                    });
                }
            };
            names.insert(entry.file_name());
            let child: PathBuf = relative.join(entry.file_name());
            // Another command's stage container holds the whole ignored state of a worktree its own copy is filling, so
            //  nothing of it is copied. Its name stays in `names`, so the delete pass leaves the container that is there
            //  alone: it is that command's to remove, not this one's. A container is a directory, so a file or a link whose
            //  name merely begins the prefix is the source's own entry and is copied like any other.
            let is_a_container: bool = match entry.file_type() {
                Ok(kind) => kind.is_dir() && names_a_private_stage(path_bytes_of(child.as_path())),
                Err(_unknown) => false,
            };
            if is_a_container {
                self.stage_holders.insert(relative.to_path_buf());
                continue;
            }
            if self.options.excluded.contains(&child) {
                continue;
            }
            match vanished_is_counted(entry.metadata(), &mut self.stats.vanished) {
                Ok(Some(metadata)) => children.push((entry.file_name(), metadata)),
                Ok(None) => {}
                Err(error) => {
                    return Err(MigrateError::UnreadableDirectory {
                        path: source_directory,
                        reason: error.to_string(),
                    });
                }
            }
        }
        let mut temporary: OsString = OsString::from(PARTIAL_NAME);
        while names.contains(&temporary) {
            temporary.push("~");
        }
        let directory: Directory = Directory {
            anchor,
            temporary,
        };
        // A kill leaves at most this one entry behind; it is incomplete by construction, so it never stays.
        remove_if_present(
            directory.partial().as_path(),
            self.shown(relative).join(&directory.temporary).as_path(),
        )?;
        if self.options.delete && !self.options.update_only {
            self.handle_extras(&directory, relative, &names, true)?;
        } else if self.options.update_only {
            // A pass that only adds counts the destination's extras instead of removing them: those are the entries the
            //  tree that is kept holds and the source does not, which a rollback says aloud rather than putting back
            //  without a word.
            self.handle_extras(&directory, relative, &names, false)?;
        }
        for (name, metadata) in children {
            self.stats.entries += 1;
            #[cfg(test)]
            note_entry(self.source.join(relative).join(&name).as_path());
            self.handle_child(&directory, relative.join(&name), metadata, stack)?;
        }
        return Ok(());
    }

    /// What:
    ///  Take or count the destination entries that the source (including its excluded names) does not have.
    /// Why:
    ///   A pass that deletes takes them away,
    /// and a pass that only adds leaves them and counts them,
    /// so the two kinds of pass share one listing and one rule about what belongs to another command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (const name of listDirectory(destination)) {
    ///   if (sourceNames.has(name)) continue;
    ///   remove ? unlink(destination, name) : counted.push(name);
    /// }
    /// ```
    fn handle_extras(
        &mut self,
        directory: &Directory,
        relative: &Path,
        names: &HashSet<OsString>,
        remove: bool,
    ) -> Result<(), MigrateError> {
        let Ok(listing) = std::fs::read_dir(directory.anchor.path()) else {
            return Ok(());
        };
        for item in listing.flatten() {
            if names.contains(&item.file_name()) {
                continue;
            }
            if self
                .options
                .excluded
                .contains(&relative.join(item.file_name()))
            {
                continue;
            }
            // The same rule as the source side: a stage container belongs to the command filling it, so a deletion pass leaves
            //  it where it is. The name a source container has is in `names` already; this is the container the source does not
            //  hold, which is a copy another command is filling into this destination right now.
            if names_a_private_stage(
                relative
                    .join(item.file_name())
                    .as_os_str()
                    .as_encoded_bytes(),
            ) {
                continue;
            }
            if !remove {
                self.stats
                    .destination_only
                    .push(relative.join(item.file_name()));
                continue;
            }
            remove_entry(
                directory.child(item.file_name().as_os_str()).as_path(),
                self.shown(relative).join(item.file_name()).as_path(),
            )?;
            self.stats.deleted += 1;
        }
        return Ok(());
    }

    /// What:
    ///  Forget the destination folder this pass made for a source folder that held nothing but another command's stage
    ///  container.
    /// Why:
    ///   No copy carries a container,
    /// so a folder that held nothing else is no state of the source either;
    /// a conversion that
    ///  kept it would hand the new worktree an empty folder that nothing names.
    /// Only a folder this pass made is ever
    ///  forgotten,
    /// so nothing that was in the destination before the pass leaves,
    /// and a folder another process wrote
    ///  into meanwhile stays with its content,
    /// because that is somebody's work.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// forgetsAFolderOfStageContainersOnly('.claude/worktrees'); // true when the source held only a container there
    /// ```
    pub(crate) fn forgets_a_folder_of_stage_containers_only(
        &mut self,
        relative: &Path,
    ) -> Result<bool, MigrateError> {
        // A tree with no stage container in it is nearly every tree, and the question costs nothing there: the source
        //  folders are only looked at when a container was seen in one of them.
        let mut seen_a_stage_holder: bool = false;
        for holder in &self.stage_holders {
            if holder.starts_with(relative) {
                seen_a_stage_holder = true;
                break;
            }
        }
        if !seen_a_stage_holder {
            return Ok(false);
        }
        let source_directory: PathBuf = self.source.join(relative);
        if !holds_only_private_stages(source_directory.as_path()) {
            return Ok(false);
        }
        let destination: PathBuf = self.destination.join(relative);
        return match std::fs::remove_dir(&destination) {
            Ok(()) => Ok(true),
            // The folder holds something another process wrote in the moment since it was made, or was replaced or taken:
            //  none of it is this pass's to remove, so it stays.
            Err(error)
                if error.kind() == std::io::ErrorKind::DirectoryNotEmpty
                    || error.kind() == std::io::ErrorKind::NotFound
                    || error.kind() == std::io::ErrorKind::NotADirectory =>
            {
                Ok(false)
            }
            Err(error) => Err(MigrateError::io(
                "remove the folder the source held nothing of",
                self.shown(relative).as_path(),
                &error,
            )),
        };
    }
}
