//! What:
//! The three answers to whether the entry at a path is there,
//! why an absence the pass may not rest on is one,
//! and the two questions about the folder above a path that is not there.
//! Why:
//! An unmounted file system leaves its mount point as an ordinary directory,
//! and every path below it answers `NotFound`,
//! so a path that is written down where a build ran read as confirmed gone while its file system was away.
//! The rule a pass can keep is a rule about what it can tell apart,
//! and there are four facts that tell an unmounted file system from a folder a file was deleted from:
//! the folder is a mount point of a file system mounted now,
//! so what is missing below it is missing;
//! a register of mounts names it,
//! so a file system is meant to be there;
//! a pass of this tool saw a file system mounted there,
//! so one was there and is not now;
//! and the folder holds nothing,
//! so a file system that is not mounted there answers exactly as the folder does.
//! After the first of those,
//! an absence is gone only when no other fact names the folder.
//! It sits in a file of its own because `src/lean_mounts.rs` has no code line left for it (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Absence = { kind: 'present' } | { kind: 'gone' } | { kind: 'maybe-not-mounted'; folder: string; why: WhyNotConfirmed };
//! export type WhyNotConfirmed = 'a-register-names-it' | 'a-pass-saw-it-mounted' | 'the-folder-holds-nothing' | 'the-mount-table-could-not-be-read' | 'the-record-could-not-be-read';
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
/// Imports the two readings the rule asks about a folder:
/// what is mounted now,
/// what a register declares and what an
/// earlier pass saw.
use super::declared_and_mounted::DeclaredMounts;
/// Imports the operating system's own answer about whether an entry is there,
/// which is where every question here starts.
use crate::lean_identity::missing;

/// What:
/// `pub enum WhyNotConfirmed` is the fact that leaves an absence open:
/// a file system may be missing at the folder,
/// and the pass cannot tell.
/// Why:
/// A line that said only "kept" could not tell a dataset that is not mounted from a file deleted out of a mounted
/// folder,
/// and the two ask different things of a person:
/// one is mounted and the pass run again,
/// the other is removed from the record when nothing will be mounted there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhyNotConfirmed = 'a-register-names-it' | 'a-pass-saw-it-mounted' | 'the-folder-holds-nothing' | 'the-mount-table-could-not-be-read' | 'the-record-could-not-be-read';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WhyNotConfirmed {
    /// A register of mounts names a file system at the folder,
    /// and none is mounted there now.
    ARegisterNamesIt,
    /// A pass of this tool saw a file system mounted at the folder,
    /// and none is mounted there now.
    APassSawItMounted,
    /// The folder holds nothing and is no mount point of a mounted file system,
    /// so a file system that is not mounted there answers as it does.
    TheFolderHoldsNothing,
    /// The table of the file systems mounted in this process could not be read,
    /// so no folder can be told from a mount point nothing is mounted at.
    TheMountTableCouldNotBeRead,
    /// The record of the mount points an earlier pass saw could not be read,
    /// so no folder can be told from one a file system was mounted at.
    TheRecordCouldNotBeRead,
}

/// What:
/// `pub enum Absence` is the three answers to whether the entry at a path is there.
/// Why:
/// A caller that removes what a path stands for must never read a refusal as absence,
/// and one that reads a file system that is not mounted as absence removes what a person still builds from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Absence = { kind: 'present' } | { kind: 'gone' } | { kind: 'maybe-not-mounted'; folder: string; why: WhyNotConfirmed };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Absence {
    /// An entry is there.
    Present,
    /// No entry answers at the path,
    /// and nothing above it can be a mount point of a file system that is not mounted.
    Gone,
    /// No entry answers at the path,
    /// and the folder that held it may be the mount point of a file system that is not mounted.
    MaybeNotMounted {
        /// The folder that held the path.
        folder: PathBuf,
        /// The fact that leaves the absence open.
        why: WhyNotConfirmed,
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
/// const maybe = (a: Absence): boolean => a.kind === 'maybe-not-mounted';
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
    /// which fact leaves it open,
    /// and what a person does about it,
    /// because a reader who is told only "kept" cannot tell an unmounted file system from a live workspace.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const whyNotConfirmed = (a: Absence): string | undefined => { if (a.kind !== 'maybe-not-mounted') return undefined; const state = states[a.why](a.folder); const remedy = a.why === 'a-pass-saw-it-mounted' ? 'mount it and run again, or delete its line in lean-mount-points ...' : 'mount it and run again, or delete what this line keeps if nothing will be mounted there again'; return `no entry answers at it, and ${state}, so a file system that is not mounted there answers as this does: ${remedy}`; };
    /// ```
    pub fn why_not_confirmed(&self) -> Option<String> {
        let Absence::MaybeNotMounted {
            folder,
            why,
        } = self
        else {
            return None;
        };
        let named: String = folder.display().to_string();
        let (state, remedy): (String, &str) = match why {
            WhyNotConfirmed::ARegisterNamesIt => (
                format!("a register of mounts names {named} and no file system is mounted there now"),
                "mount it and run again, or delete what this line keeps if nothing will be mounted there again",
            ),
            WhyNotConfirmed::APassSawItMounted => (
                format!(
                    "a pass of this tool saw a file system mounted at {named} and none is mounted there now"
                ),
                "mount it and run again, or delete its line in the state file lean-mount-points if nothing will be mounted there again",
            ),
            WhyNotConfirmed::TheFolderHoldsNothing => (
                format!(
                    "the folder {named} that held it is empty and is no mount point of a mounted file system"
                ),
                "mount it and run again, or delete what this line keeps if nothing will be mounted there again",
            ),
            WhyNotConfirmed::TheMountTableCouldNotBeRead => (
                String::from("no folder can be told from a mount point nothing is mounted at, because the table of the file systems mounted in this process could not be read"),
                "the next pass reads the table again, and nothing is removed or retired on an absence this pass could not qualify",
            ),
            WhyNotConfirmed::TheRecordCouldNotBeRead => (
                String::from("no folder can be told from one a file system was mounted at, because the record of the mount points an earlier pass saw could not be read"),
                "the next pass reads the record again, and nothing is removed or retired on an absence this pass could not qualify",
            ),
        };
        return Some(format!(
            "no entry answers at it, and {state}, so a file system that is not mounted there answers as this does: {remedy}"
        ));
    }
}

/// What:
/// `pub(super) fn absence_of_the_path(mounted: &DeclaredMounts, declared: &DeclaredMounts, remembered: &DeclaredMounts, path: &Path) -> Absence`
/// is the rule:
/// what one path's absence is,
/// from the three readings a table holds.
/// Why:
/// The rule is one rule with three answers,
/// and every caller that removes reads it,
/// so it is written once and read by the table every pass asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const absenceOfThePath = (mounted, declared, remembered, path): Absence => { if (!missing(path)) return Present; const folder = nearestExistingDirectory(path); if (folder === undefined) return Gone; if (mounted.kind === 'not-read') return MaybeNotMounted(folder, TheMountTableCouldNotBeRead); if (mounted.names.includes(folder)) return Gone; if (declared.kind === 'names' && declared.names.includes(folder)) return MaybeNotMounted(folder, ARegisterNamesIt); if (remembered.kind === 'not-read') return MaybeNotMounted(folder, TheRecordCouldNotBeRead); if (remembered.kind === 'names' && remembered.names.includes(folder)) return MaybeNotMounted(folder, APassSawItMounted); return holdsNothing(folder) ? MaybeNotMounted(folder, TheFolderHoldsNothing) : Gone; };
/// ```
pub(super) fn absence_of_the_path(
    mounted: &DeclaredMounts,
    declared: &DeclaredMounts,
    remembered: &DeclaredMounts,
    path: &Path,
) -> Absence {
    if !missing(path) {
        return Absence::Present;
    }
    // What: `nearest_existing_directory(path)` is the deepest folder above the path that is there, which is the folder a file
    // system that is not mounted would have to be mounted at.
    // Why: everything below such a mount point answers `NotFound`, and the mount point itself is an ordinary directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = nearestExistingDirectory(path); if (folder === undefined) return { kind: 'gone' };
    // ```
    let Some(folder): Option<PathBuf> = nearest_existing_directory(path) else {
        return Absence::Gone;
    };
    // What: a mount table this pass could not read qualifies nothing, so no absence is one a removal may rest on.
    // Why: the folder may be the mount point of a file system that is mounted now, and a pass that guessed would remove
    // what a live file system holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (mounted.kind === 'not-read') return { kind: 'maybe-not-mounted', folder, why: 'the-mount-table-could-not-be-read' };
    // ```
    if matches!(mounted, DeclaredMounts::NotRead(_)) {
        return Absence::MaybeNotMounted {
            folder,
            why: WhyNotConfirmed::TheMountTableCouldNotBeRead,
        };
    }
    // What: a folder that is a mount point of a file system mounted now is a file system that is there, so an absence below it
    // is an absence, however many entries the folder itself holds.
    // Why: a mounted file system answers the same as one that is not mounted at an empty mount point, and only the table tells
    // the two apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (mounted.kind === 'names' && mounted.names.includes(folder)) return { kind: 'gone' };
    // ```
    if let DeclaredMounts::Names(names) = mounted
        && names.contains(&folder)
    {
        return Absence::Gone;
    }
    // What: a register of mounts that names the folder says a file system is meant to be there.
    // Why: a row of `/etc/fstab` is a declaration, and the folder holds a file system that is not mounted when the table does
    // not name it, whether it is empty or holds what something wrote while it was away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (declared.kind === 'names' && declared.names.includes(folder)) return { kind: 'maybe-not-mounted', folder, why: 'a-register-names-it' };
    // ```
    if let DeclaredMounts::Names(names) = declared
        && names.contains(&folder)
    {
        return Absence::MaybeNotMounted {
            folder,
            why: WhyNotConfirmed::ARegisterNamesIt,
        };
    }
    // What: a record of the mount points an earlier pass saw that this pass could not read qualifies nothing either.
    // Why: the record is the only witness a file system that no register names leaves, and a pass that read its own silence as
    // an absence would remove what the record was kept for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (remembered.kind === 'not-read') return { kind: 'maybe-not-mounted', folder, why: 'the-record-could-not-be-read' };
    // ```
    if matches!(remembered, DeclaredMounts::NotRead(_)) {
        return Absence::MaybeNotMounted {
            folder,
            why: WhyNotConfirmed::TheRecordCouldNotBeRead,
        };
    }
    // What: a folder a pass saw a file system mounted at, and that no file system is mounted at now, is the mount point of a file
    // system that is away.
    // Why: this is the one fact that tells an unmounted dataset holding what was written into it while it was away from a folder
    // a workspace was deleted from, and the dataset may be one no register names
    // (Medium 2 of the second-pass read of `0.1.5-alpha.26`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (remembered.kind === 'names' && remembered.names.includes(folder)) return { kind: 'maybe-not-mounted', folder, why: 'a-pass-saw-it-mounted' };
    // ```
    if let DeclaredMounts::Names(names) = remembered
        && names.contains(&folder)
    {
        return Absence::MaybeNotMounted {
            folder,
            why: WhyNotConfirmed::APassSawItMounted,
        };
    }
    // What: an empty folder that no fact names may be the mount point of a file system that is not mounted.
    // Why: a file system that is not mounted there answers exactly as an empty folder does, so the pass cannot tell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return holdsNothing(folder) ? { kind: 'maybe-not-mounted', folder, why: 'the-folder-holds-nothing' } : { kind: 'gone' };
    // ```
    if holds_nothing(&folder) {
        return Absence::MaybeNotMounted {
            folder,
            why: WhyNotConfirmed::TheFolderHoldsNothing,
        };
    }
    return Absence::Gone;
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
/// so an empty folder is the one state that says nothing either way;
/// a folder that holds anything is either on a mounted file system,
/// when neither the register nor the record names it,
/// or it holds what was written into the empty mount point while the file system was away.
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
