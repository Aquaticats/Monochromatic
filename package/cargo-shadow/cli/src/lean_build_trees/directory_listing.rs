//! What:
//! The listing of one directory of a build tree,
//! and the answer a folder this pass could not list gives.
//! Why:
//! A listing that fails is not a directory that holds nothing:
//! the files the pass never saw are exactly the files whose leads were never weighed,
//! and a folder this user may not read,
//! a read error,
//! and a listing that fails part of the way all leave files behind the failure
//! (Medium 1 of the alpha.22 read).
//! It sits in a file of its own
//! because `src/lean_build_trees.rs` has no code line left (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const entriesOf = (directory: string): DirEntry[] => ...
//! export const directoriesRead = (directory: string): string[] => ...
//! ```

/// What:
/// `use std::fs;` imports the directory reader.
/// Why:
/// Every listing here is one `read_dir` and the entries it yields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdirSync } from 'node:fs'
/// ```
use std::{
    fs,
    io,
    path::{
        Path,
        PathBuf,
    },
};

/// What:
/// `use crate::lean_text::is_directory;` imports the test of an entry that is a directory and not a link.
/// Why:
/// A walk never follows a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isDirectory } from '../lean_text.ts'
/// ```
use crate::lean_text::is_directory;

/// What:
/// `pub struct NotRead` is a folder this pass could not list,
/// and why.
/// Why:
/// A removal is decided by the leads every file of a tree was read for,
/// and a folder nobody could list leaves files nobody weighed:
/// the answer names the folder so the line that keeps the tree names it too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NotRead = { folder: string; why: string }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NotRead {
    /// The folder that was not listed.
    pub folder: PathBuf,
    /// Why it was not listed.
    pub why: String,
}

/// What:
/// `pub enum WalkUnknown` is why a walk over one tree's directories did not finish:
/// the pass's deadline passed,
/// or a folder of the tree could not be listed.
/// Why:
/// The two answers are not one:
/// a cut is a tree the next pass judges first,
/// and a folder nothing could list is a tree whose files were never weighed,
/// and a caller that read either as an empty list would decide a removal on files it never read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WalkUnknown = { kind: 'deadline-passed' } | { kind: 'folder-not-read'; notRead: NotRead };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WalkUnknown {
    /// The pass's deadline passed before the walk finished.
    DeadlinePassed,
    /// A folder of the tree could not be listed,
    /// so a write in it could not be seen.
    FolderNotRead(
        /// The folder that could not be listed and why.
        NotRead,
    ),
}

/// Reading a walk that did not finish.
impl WalkUnknown {
    /// What:
    /// `pub fn into_not_read(self, tree: &Path) -> NotRead` is this answer as the folder a question about a tree reports,
    /// with the tree named when no one folder is to blame.
    /// Why:
    /// The readers of a tree's dependency information answer one folder they could not read,
    /// and a cut has no such folder:
    /// naming the tree keeps the sentence a person reads checkable.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const intoNotRead = (unknown: WalkUnknown, tree: string): NotRead => unknown.kind === 'folder-not-read' ? unknown.notRead : { folder: tree, why: 'the pass deadline passed before its profile directories were all found' };
    /// ```
    pub fn into_not_read(
        self,
        tree: &Path,
    ) -> NotRead {
        return match self {
            WalkUnknown::FolderNotRead(not_read) => not_read,
            WalkUnknown::DeadlinePassed => NotRead {
                folder: tree.to_path_buf(),
                why: String::from(
                    "the pass deadline passed before its profile directories were all found, so the files under it were not read",
                ),
            },
        };
    }
}

/// What:
/// `pub fn directories_of(path: &Path) -> Vec<PathBuf>` lists the subdirectories of a directory,
/// sorted.
/// Why:
/// The listing of both layouts uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directoriesOf = (path: string): string[] => readdirSync(path, { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => join(path, e.name)).sort();
/// ```
pub fn directories_of(path: &Path) -> Vec<PathBuf> {
    return directories_read(path).unwrap_or_default();
}

/// What:
/// `pub fn entries_of(directory: &Path) -> Result<Vec<fs::DirEntry>, NotRead>` lists one directory,
/// and answers a folder it could not list rather than an empty one.
/// Why:
/// A listing that fails is not a directory that holds nothing:
/// the files this pass never saw are exactly the files whose leads were never weighed,
/// and a folder this user may not read,
/// a read error,
/// and a listing that fails part of the way all leave files behind the failure.
/// Only the file system's own `NotFound` is an empty answer,
/// because a folder that is gone holds no files whose lead could keep the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entriesOf = (directory: string): DirEntry[] => { try { return [...readdirSync(directory, { withFileTypes: true })]; } catch (error) { if (error.code === 'ENOENT') return []; throw error; } };
/// ```
pub fn entries_of(directory: &Path) -> Result<Vec<fs::DirEntry>, NotRead> {
    let entries: fs::ReadDir = match fs::read_dir(directory) {
        Ok(found) => found,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(NotRead {
                folder: directory.to_path_buf(),
                why: format!("it could not be listed: {error}"),
            });
        }
    };
    // What: `crate::failpoints::idle_tree_reads::listing_that_fails_at(directory)` is the entry a control armed as the one this listing refuses.
    // Why: a listing that fails part of the way cannot be produced from outside a test build, and a control has to know which files
    // were read before the failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refused = listingThatFailsAt(directory);
    // ```
    #[cfg(test)]
    let refused: Option<std::ffi::OsString> =
        crate::failpoints::idle_tree_reads::listing_that_fails_at(directory);
    #[cfg(not(test))]
    let refused: Option<std::ffi::OsString> = None;
    let mut found: Vec<fs::DirEntry> = Vec::new();
    for listing in entries {
        let entry: fs::DirEntry = match listing {
            Ok(read) => read,
            Err(error) => {
                return Err(NotRead {
                    folder: directory.to_path_buf(),
                    why: format!("listing it failed after {} entr(ies): {error}", found.len()),
                });
            }
        };
        if let Some(name) = &refused
            && entry.file_name() == *name
        {
            return Err(NotRead {
                folder: directory.to_path_buf(),
                why: format!(
                    "listing it failed at {}: the entries after it were never read",
                    name.to_string_lossy()
                ),
            });
        }
        found.push(entry);
    }
    return Ok(found);
}

/// What:
/// `fn directories_read(directory: &Path) -> Result<Vec<PathBuf>, NotRead>` lists the subdirectories of a directory,
/// sorted,
/// and answers a folder it could not list.
/// Why:
/// Both layouts and the profile walk read subdirectories,
/// and a folder one of them could not list must keep the tree rather than read as empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directoriesRead = (directory: string): string[] => entriesOf(directory).filter((e) => e.isDirectory()).map((e) => join(directory, e.name)).sort();
/// ```
pub fn directories_read(directory: &Path) -> Result<Vec<PathBuf>, NotRead> {
    let mut found: Vec<PathBuf> = Vec::new();
    for entry in entries_of(directory)? {
        if is_directory(&entry) {
            found.push(entry.path());
        }
    }
    found.sort();
    return Ok(found);
}
