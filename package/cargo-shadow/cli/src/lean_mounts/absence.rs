//! What:
//! The three answers to whether the entry at a path is there,
//! and the two questions about the folder above one that is not.
//! Why:
//! An unmounted file system leaves its mount point as an ordinary directory,
//! and every path below it answers `NotFound`,
//! so a path that is written down where a build ran read as confirmed gone while its file system was away.
//! The one state a pass can tell apart is the folder that holds nothing:
//! a folder that holds anything is on a file system that is mounted,
//! so a path that is missing below it is missing;
//! a folder that is a mount point of a file system mounted now is there,
//! so a path that is missing below it is missing too;
//! any other empty folder may be a mount point nothing is mounted at.
//! It sits in a file of its own because `src/lean_mounts.rs` has no code line left for it (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Absence = { kind: 'present' } | { kind: 'gone' } | { kind: 'maybe-not-mounted'; folder: string; declared: boolean };
//! export const nearestExistingDirectory = (path: string): string | undefined
//! export const holdsNothing = (folder: string): boolean
//! ```

/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types a missing path and its folder are.
/// Why:
/// Both questions are about a directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `pub enum Absence` is the three answers to whether the entry at a path is there.
/// Why:
/// A caller that removes what a path stands for must never read a refusal as absence,
/// and one that reads a file system that is not mounted as absence removes what a person still builds from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Absence = { kind: 'present' } | { kind: 'gone' } | { kind: 'maybe-not-mounted'; folder: string; declared: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Absence {
    /// An entry is there.
    Present,
    /// No entry answers at the path,
    /// and nothing above it can be a mount point of a file system that is not mounted.
    Gone,
    /// No entry answers at the path,
    /// and the folder that held it is an empty directory that is no mount point of a file system that is mounted,
    /// so a file system that is not mounted there answers the same.
    MaybeNotMounted {
        /// The empty folder that held the path.
        folder: PathBuf,
        /// Whether a register of mounts names a file system at that folder.
        declared: bool,
    },
}

/// What:
/// `impl Absence` is the sentence a line says for an absence that is not confirmed,
/// and the question whether anything may be removed on it.
/// Why:
/// The tree line and the pin file line say the same thing about the same state,
/// and a state that keeps a tree keeps a dated nightly too:
/// what the pass could not prove unwanted is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const maybeWithoutConfirmation = (a: Absence): boolean => a.kind === 'maybe-not-mounted';
/// const whyNotConfirmed = (a: Absence): string | undefined => a.kind === 'maybe-not-mounted' ? `...` : undefined;
/// ```
impl Absence {
    /// What:
    /// `pub fn may_be_an_unmounted_file_system(&self) -> bool` says whether this absence is one the pass may not remove anything on.
    /// Why:
    /// Every caller that removes asks one question,
    /// so a new state cannot be added to one of them and forgotten in another.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const mayBeAnUnmountedFileSystem = (a: Absence): boolean => a.kind === 'maybe-not-mounted';
    /// ```
    pub fn may_be_an_unmounted_file_system(&self) -> bool {
        return matches!(
            self,
            Absence::MaybeNotMounted {
                ..
            }
        );
    }

    /// What:
    /// `pub fn why_not_confirmed(&self) -> Option<String>` is the sentence a line says for an absence the pass could not confirm,
    /// and `None` for the two states it can.
    /// Why:
    /// The sentence names the path's own state,
    /// the folder that held it,
    /// what that folder is,
    /// and what a person does about it,
    /// because a reader who is told only "kept" cannot tell an unmounted file system from a live workspace.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const whyNotConfirmed = (a: Absence): string | undefined => { if (a.kind !== 'maybe-not-mounted') return undefined; const because = a.declared ? `a register of mounts names ${a.folder} and no file system is mounted there now` : `the folder ${a.folder} that held it is empty and is no mount point of a mounted file system`; return `no entry answers at it, and ${because}, so a file system that is not mounted there answers as this does: mount it and run again, or delete what this line keeps if nothing will be mounted there again`; };
    /// ```
    pub fn why_not_confirmed(&self) -> Option<String> {
        let Absence::MaybeNotMounted {
            folder,
            declared,
        } = self
        else {
            return None;
        };
        let state: String = if *declared {
            format!(
                "a register of mounts names {} and no file system is mounted there now",
                folder.display()
            )
        } else {
            format!(
                "the folder {} that held it is empty and is no mount point of a mounted file system",
                folder.display()
            )
        };
        return Some(format!(
            "no entry answers at it, and {state}, so a file system that is not mounted there answers as this does: mount it and run again, or delete what this line keeps if nothing will be mounted there again"
        ));
    }
}


/// What:
/// `pub(super) fn nearest_existing_directory(path: &Path) -> Option<PathBuf>` is the deepest folder at or above a path that is there.
/// Why:
/// It is the folder a file system that is not mounted would be mounted at,
/// and `None` means the whole path to the root is there,
/// which no absence below a missing folder can be said of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nearestExistingDirectory = (path: string): string | undefined => { for (const above of ancestors(path)) { const s = lstatSync(above, { throwIfNoEntry: false }); if (s === undefined) continue; return s.isDirectory() ? above : undefined; } return undefined; };
/// ```
pub(super) fn nearest_existing_directory(path: &Path) -> Option<PathBuf> {
    for above in path.ancestors() {
        let Ok(found) = std::fs::symlink_metadata(above) else {
            continue;
        };
        return if found.is_dir() {
            Some(above.to_path_buf())
        } else {
            None
        };
    }
    return None;
}

/// What:
/// `pub(super) fn holds_nothing(folder: &Path) -> bool` says whether a folder's listing is empty.
/// Why:
/// A file system that is not mounted leaves an empty directory behind,
/// and a folder that holds anything at all is on a file system that is mounted,
/// so what is missing below it is missing rather than away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsNothing = (folder: string): boolean => { try { return readdirSync(folder).length === 0; } catch { return false; } };
/// ```
pub(super) fn holds_nothing(folder: &Path) -> bool {
    let Ok(mut entries) = std::fs::read_dir(folder) else {
        return false;
    };
    return entries.next().is_none();
}
