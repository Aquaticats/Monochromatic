//! What:
//!  One walk of many tracked paths below a held root:
//!  each path read one plain name at a time,
//!  its parent folder reopened only when the walk moves to another folder,
//!  and the facts the capture records and the frozen proof compares.
//! Why:
//!  The capture and the proof must agree about every field they compare,
//!  and a second reader would drift.
//!  Both walks are also descriptor-relative:
//!  a folder swapped for a link while the walk runs is an error and never a
//!  detour (`doc/planning/cli-git-zfs-dirty-main-restore-on-rung-1-design.md`,
//!  "The frozen proof").
//!  Git's index is sorted by path,
//!  so the folder changes rarely and one cached descriptor serves every entry in it.
//!  A folder that is not there is no detour:
//!  nothing stands at any path below it,
//!  and each of those paths is absent.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! walkPaths(root, entries, (entry) => entry.path, (entry, path, found) => { ... });
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::{
    entry_metadata_at,
    read_link_at,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::{
    open_directory_at,
    open_root,
};
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_stat_fields::fields_of;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_rewrite_contract::StatFields;
use std::ffi::{
    OsStr,
    OsString,
};
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// The kind of object one tracked path holds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum FoundKind {
    /// A regular file.
    Regular,
    /// A symbolic link.
    Link,
    /// Nothing stands there.
    Absent,
}

impl FoundKind {
    /// The kind in words,
    /// as the capture's own record names it.
    pub(crate) fn word(self) -> &'static str {
        return match self {
            FoundKind::Regular => "regular",
            FoundKind::Link => "link",
            FoundKind::Absent => "absent",
        };
    }
}

/// What:
///  One path's facts as the walk found them.
/// Why:
///  The capture records exactly these and the proof compares exactly these,
///  so a difference in any field the design names refuses the clone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FoundFacts = { kind; size; mtime; ctime; executable; linkTarget? };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct FoundFacts {
    /// What stands at the path.
    pub(super) kind: FoundKind,
    /// The fields Git's own stat comparison reads,
    /// as the capture's vouching test and the record's own facts both need them.
    /// Nothing stands at an absent path,
    /// so there are none.
    pub(super) fields: Option<StatFields>,
    /// The size in bytes.
    pub(super) size: u64,
    /// The modification time,
    /// seconds and nanoseconds.
    pub(super) mtime: (i64, u32),
    /// The change time,
    /// seconds and nanoseconds.
    pub(super) ctime: (i64, u32),
    /// Whether the owner may execute it.
    pub(super) executable: bool,
    /// A link's target bytes.
    pub(super) link_target: Option<Vec<u8>>,
}

/// What:
///  What one walk asks of its caller:
///  each item's path,
///  a state each slice of entries owns,
///  what to do with each item found,
///  and how a slice's state becomes its answer.
/// Why:
///  The capture and the proof share one walk without each passing closures,
///  and a slice of entries on another thread owns its state and answers it for the caller to join in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface PathWalk { pathOf(item): Uint8Array; newSlice(): S; visit(slice, item, path, found, parent, name): void; finish(slice): O }
/// ```
pub(super) trait PathWalk: Send + Sync {
    /// One tracked entry's type.
    type Item: Send + Sync + 'static;
    /// The state one slice of entries owns while it reads its entries.
    type Slice;
    /// What one slice answers once every entry of it was read.
    type Output: Send + 'static;
    /// The path bytes one item names.
    fn path_of<'a>(
        &self,
        item: &'a Self::Item,
    ) -> &'a [u8];
    /// A fresh state for one slice of entries.
    fn new_slice(&self) -> Self::Slice;
    /// What one item found on disk does.
    /// What:
    ///     `slice: &mut Self::Slice` is the state this slice of entries owns,
    ///     `parent: Option<&std::fs::File>` is the open folder the path stands in,
    ///     lent for this call,
    ///     or `None` when that folder is not there.
    /// Why:
    ///     Each slice keeps its own captured facts and its own cached folder,
    ///     and a folder that is gone cannot be opened,
    ///     so every path below it is absent and there is nothing to read through it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// visit(slice, item, path, found, parent: FolderHandle | undefined, name): void
    /// ```
    fn visit(
        &self,
        slice: &mut Self::Slice,
        item: &Self::Item,
        path: &Path,
        found: &FoundFacts,
        parent: Option<&std::fs::File>,
        name: &OsStr,
    ) -> Result<(), String>;
    /// The answer one completed slice gives its caller.
    fn finish(
        &self,
        slice: Self::Slice,
    ) -> Self::Output;
}

/// What:
///  Open the held root of a walk without following a link.
/// Why:
///  The serial walk,
///  its controls and the parallel slices all refuse a root that cannot be held in the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = openRoot(rootPath); // throws "the root ... cannot be opened without a link (...)"
/// ```
pub(super) fn open_walk_root(root_path: &Path) -> Result<std::fs::File, String> {
    return match open_root(root_path) {
        Ok(root) => Ok(root),
        Err(error) => Err(format!(
            "the root {} cannot be opened without a link ({error})",
            root_path.display()
        )),
    };
}

/// What:
///  Read one tracked path's facts below its slice's held root and cached folder,
///  and lend them to `at`.
/// Why:
///  The serial walk,
///  its controls and the parallel slices share every path parse,
///  folder open and fact read,
///  so they refuse a path in the same words and follow no link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = pathFromBytes(rawPath); const { name, parents } = splitLast(path); const parent = openOrCache(parents); return at(path, readFacts(parent, name), parent, name);
/// ```
pub(super) fn examine_one_path<S, R>(
    root: &std::fs::File,
    cached: &mut Option<(PathBuf, Option<std::fs::File>)>,
    raw_path: &[u8],
    state: S,
    at: fn(S, &Path, &FoundFacts, Option<&std::fs::File>, &OsStr) -> R,
) -> Result<R, String> {
    let path: PathBuf = PathBuf::from(OsStr::from_bytes(raw_path));
    let names: Vec<OsString> = plain_names(path.as_path())?;
    let Some((name, parents)) = names.split_last() else {
        return Err(format!(
            "the tracked path {} names the root itself",
            path.display()
        ));
    };
    let parent_path: PathBuf = parents.iter().collect();
    let moved: bool = match cached.as_ref() {
        Some((cached_path, _file)) => cached_path != &parent_path,
        None => true,
    };
    if moved {
        *cached = Some((parent_path, open_below(root, parents, path.as_path())?));
    }
    let Some((_cached_path, parent)) = cached.as_ref() else {
        return Err(format!("the folder of {} is not open", path.display()));
    };
    // The cached parent stays open through both calls. Each visitor borrows the same directory.
    // What: `parent.as_ref()` lends the open folder if there is one, and `match` reads which it is.
    // Why:  below a folder that is not there nothing can be read, and nothing stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = parent ? readFacts(parent, name, path) : nothingStands();
    // ```
    let found: FoundFacts = match parent.as_ref() {
        Some(folder) => read_facts(folder, name.as_os_str(), path.as_path())?,
        None => nothing_stands(),
    };
    return Ok(at(
        state,
        path.as_path(),
        &found,
        parent.as_ref(),
        name.as_os_str(),
    ));
}

/// The plain names of one tracked path,
/// refused when a name is `.`,
/// `..`,
/// empty or absolute.
fn plain_names(path: &Path) -> Result<Vec<OsString>, String> {
    let mut names: Vec<OsString> = Vec::new();
    for component in path.components() {
        match component {
            std::path::Component::Normal(name) => names.push(name.to_os_string()),
            _ => {
                return Err(format!(
                    "the tracked path {} is not a plain relative path",
                    path.display()
                ));
            }
        }
    }
    return Ok(names);
}

/// Open every folder of `parents` below `root`,
/// one plain name at a time.
/// The answer is `None` when one of them is not there.
/// A folder that is a link or a file is refused.
fn open_below(
    root: &std::fs::File,
    parents: &[OsString],
    path: &Path,
) -> Result<Option<std::fs::File>, String> {
    let mut held: std::fs::File = match root.try_clone() {
        Ok(held) => held,
        Err(error) => return Err(format!("the root cannot be held ({error})")),
    };
    for name in parents {
        held = match open_directory_at(&held, name.as_os_str()) {
            Ok(next) => next,
            // What: `if error.kind() == ...NotFound` takes only the error that says nothing has the name.
            // Why:  a folder deleted whole leaves its tracked paths absent, which the fill's restore writes again.
            //       `Ok(None)` answers "no folder" and no error.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (error.code === 'ENOENT') return undefined;
            // ```
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => {
                return Err(format!(
                    "the folder of {} cannot be opened without a link ({error}); Ways forward: restore the folder the index records, or check the source out again",
                    path.display()
                ));
            }
        };
    }
    // `Some(held)` answers with the folder, which is there.
    return Ok(Some(held));
}

/// The facts of a path where nothing stands.
fn nothing_stands() -> FoundFacts {
    return FoundFacts {
        kind: FoundKind::Absent,
        fields: None,
        size: 0,
        mtime: (0, 0),
        ctime: (0, 0),
        executable: false,
        link_target: None,
    };
}

/// Read one path's facts below its parent's held handle.
fn read_facts(
    parent: &std::fs::File,
    name: &OsStr,
    path: &Path,
) -> Result<FoundFacts, String> {
    let metadata: std::fs::Metadata = match entry_metadata_at(parent, name) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(nothing_stands());
        }
        Err(error) => return Err(format!("{} cannot be examined ({error})", path.display())),
    };
    if metadata.is_dir() {
        return Err(format!(
            "{} is a folder, which the clone route cannot prove",
            path.display()
        ));
    }
    let kind: FoundKind = if metadata.is_symlink() {
        FoundKind::Link
    } else {
        FoundKind::Regular
    };
    let link_target: Option<Vec<u8>> = match kind {
        FoundKind::Link => {
            let target: PathBuf = match read_link_at(parent, name) {
                Ok(target) => target,
                Err(error) => {
                    return Err(format!(
                        "the link {} cannot be read ({error})",
                        path.display()
                    ));
                }
            };
            Some(target.as_os_str().as_bytes().to_vec())
        }
        _ => None,
    };
    return Ok(FoundFacts {
        kind,
        fields: Some(fields_of(&metadata)),
        size: metadata.len(),
        mtime: (metadata.mtime(), metadata.mtime_nsec() as u32),
        ctime: (metadata.ctime(), metadata.ctime_nsec() as u32),
        executable: metadata.mode() & 0o100 != 0,
        link_target,
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_capture_tree_tests.rs"]
mod tests;
