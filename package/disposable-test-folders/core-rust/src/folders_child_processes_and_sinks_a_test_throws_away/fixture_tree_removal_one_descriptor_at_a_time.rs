//! What:
//!  Removing a fixture tree while holding at most one directory descriptor at a time.
//! Why:
//!  `std::fs::remove_dir_all` holds one open descriptor per directory level on Unix,
//!  so a fixture tree deeper than the process's soft descriptor limit failed with `Too many open files`
//!  in a user service whose limit was lower than a session's.
//!  Walking the tree with a stack of paths reads each directory,
//!  closes it before descending,
//!  and removes it after its children,
//!  so the depth of the tree does not decide how many descriptors the removal needs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fixture-tree-removal-one-descriptor-at-a-time.ts: removeTheTree(root)
//! ```

/// `Path` is a borrowed filesystem path and `PathBuf` an owned one,
/// whose siblings are `&str` and `String`,
/// which are text.
/// `PathBuf` is needed because the pending stack stores paths that outlive each loop iteration.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Remove the tree at `root` one descriptor at a time,
///  walking directories with a stack of paths rather than recursive open directories.
/// Why:
///  Reading each directory,
///  closing it before descending,
///  and removing it after its children needs at most one directory descriptor at a time,
///  however deep the tree is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeTheTree(root: string): void {
///   const pending = [{ path: root, listed: false }];
///   while (pending.length > 0) {
///     const item = pending.pop();
///     if (item.listed) { rmdirSync(item.path); continue; }
///     pending.push({ path: item.path, listed: true });
///     for (const name of readdirSync(item.path)) {
///       const child = join(item.path, name);
///       if (lstatSync(child).isDirectory()) pending.push({ path: child, listed: false });
///       else unlinkSync(child);
///     }
///   }
/// }
/// ```
pub(super) fn remove_the_tree(root: &Path) -> std::io::Result<()> {
    // What: the metadata of the tree root itself, without following a link.
    // Why:  a tree that is already gone is not a failure, and only a real directory has children to walk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rootMetadata = lstatSync(root);
    // ```
    let root_metadata: std::fs::Metadata = match std::fs::symlink_metadata(root) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    if !root_metadata.is_dir() {
        // What: `remove_dir` refuses a path that is not a real directory, as `remove_dir_all` did.
        // Why:  the removal is given fixture folders, and a file at that name is an error the caller should see.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw Object.assign(new Error('not a directory'), { code: 'ENOTDIR' });
        // ```
        return std::fs::remove_dir(root);
    }
    // What: a stack of paths still to visit, each with whether its entries were already listed.
    // Why:  a directory is removed after its children, and a path list holds no open descriptors per level.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pending: { path: string; listed: boolean }[] = [{ path: root, listed: false }];
    // ```
    let mut pending: Vec<(PathBuf, bool)> = Vec::new();
    pending.push((root.to_path_buf(), false));
    while let Some((directory, listed)) = pending.pop() {
        if listed {
            // What: remove the now-empty directory, treating one that vanished as done.
            // Why:  a directory that gained an entry makes this return `DirectoryNotEmpty`, which the patient removal retries.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // rmdirSync(directory);
            // ```
            match std::fs::remove_dir(directory.as_path()) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
            continue;
        }
        // What: list one directory's entries and drop the listing before any child is visited.
        // Why:  the listing holds one descriptor only for the time this loop reads its entries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entries = readdirSync(directory);
        // ```
        match std::fs::read_dir(directory.as_path()) {
            Ok(entries) => {
                pending.push((directory.clone(), true));
                for entry_result in entries {
                    // What: one directory entry from the listing, skipping one that vanished while it was read.
                    // Why:  a writer beside the removal may add or remove names, which the patient removal handles.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const entry = entryResult;
                    // ```
                    let entry: std::fs::DirEntry = match entry_result {
                        Ok(found_entry) => found_entry,
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                        Err(error) => return Err(error),
                    };
                    let child: PathBuf = entry.path();
                    // What: the child's own metadata without following a link.
                    // Why:  a symbolic link is unlinked rather than followed into another tree.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const childMetadata = lstatSync(child);
                    // ```
                    let child_metadata: std::fs::Metadata =
                        match std::fs::symlink_metadata(child.as_path()) {
                            Ok(metadata) => metadata,
                            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                            Err(error) => return Err(error),
                        };
                    if child_metadata.is_dir() {
                        pending.push((child, false));
                    } else {
                        // What: unlink a file, link or other non-directory entry.
                        // Why:  only a real directory is pushed to be emptied first.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // unlinkSync(child);
                        // ```
                        match std::fs::remove_file(child.as_path()) {
                            Ok(()) => {}
                            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                            Err(error) => return Err(error),
                        }
                    }
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    return Ok(());
}
