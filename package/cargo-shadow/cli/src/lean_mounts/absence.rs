//! What:
//! The three answers to whether the entry at a path is there,
//! why an absence the pass may not rest on is one,
//! and the questions about the folders above a path that is not there.
//! Why:
//! An unmounted file system leaves its mount point as an ordinary directory,
//! and every path below it answers `NotFound`,
//! so a path that is written down where a build ran read as confirmed gone while its file system was away.
//! The rule a pass can keep is a rule about what it can tell apart,
//! and there are four facts that tell an unmounted file system from a folder a file was deleted from:
//! a folder at or above the path is a mount point of a file system mounted now,
//! so what is missing below it is missing;
//! a register of mounts names such a folder,
//! so a file system is meant to be there;
//! a pass of this tool saw a file system mounted there,
//! so one was there and is not now;
//! and the folder that held the path holds nothing,
//! so a file system that is not mounted there answers exactly as the folder does.
//! After the first of those,
//! an absence is gone only when no other fact names the folder that held it and no folder above it
//! (Medium 2 of the second-pass read of `0.1.5-alpha.27`,
//! where a stray folder written into the bare mount point stood between the mount point and the path,
//! and was the only folder the rule asked about).
//! It sits in a file of its own because `src/lean_mounts.rs` has no code line left for it (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Absence = { kind: 'present' } | { kind: 'gone' } | { kind: 'maybe-not-mounted'; folder: string; why: WhyNotConfirmed };
//! export type WhyNotConfirmed = 'a-register-names-it' | 'a-pass-saw-it-mounted' | 'the-folder-holds-nothing' | 'the-mount-table-could-not-be-read' | 'the-record-could-not-be-read';
//! export const nearestExistingDirectory = (path: string): string | undefined
//! export const holdsNothing = (folder: string): boolean
//! export const notMountedAtOrAbove = (mounted, declared, remembered, ancestors): [string, WhyNotConfirmed] | undefined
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
/// and what a register declares
/// and what an earlier pass saw.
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
    /// const whyNotConfirmed = (a: Absence): string | undefined => { if (a.kind !== 'maybe-not-mounted') return undefined; const state = states[a.why](a.folder); const remedy = remedies[a.why](a.folder); return `no entry answers at it, and ${state}, so a file system that is not mounted there answers as this does: ${remedy}`; };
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
        let (state, remedy): (String, String) = match why {
            WhyNotConfirmed::ARegisterNamesIt => (
                format!("a register of mounts names {named} and no file system is mounted there now"),
                String::from(
                    "mount it and run again, or delete its line in the register if nothing will be mounted there again",
                ),
            ),
            WhyNotConfirmed::APassSawItMounted => (
                format!(
                    "a pass of this tool saw a file system mounted at {named} and none is mounted there now"
                ),
                String::from(
                    "mount it and run again, or delete its line in the state file lean-mount-points if nothing will be mounted there again",
                ),
            ),
            WhyNotConfirmed::TheFolderHoldsNothing => (
                format!(
                    "the folder {named} that held it is empty and is no mount point of a mounted file system"
                ),
                String::from(
                    "mount it and run again, or remove that empty folder if nothing will be mounted there again, and the next pass then reads the file it held as absent",
                ),
            ),
            WhyNotConfirmed::TheMountTableCouldNotBeRead => (
                String::from("no folder can be told from a mount point nothing is mounted at, because the table of the file systems mounted in this process could not be read"),
                String::from(
                    "the next pass reads the table again, and nothing is removed or retired on an absence this pass could not qualify",
                ),
            ),
            WhyNotConfirmed::TheRecordCouldNotBeRead => (
                String::from("no folder can be told from one a file system was mounted at, because the record of the mount points an earlier pass saw could not be read"),
                String::from(
                    "the next pass reads the record again, and nothing is removed or retired on an absence this pass could not qualify",
                ),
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
/// const absenceOfThePath = (mounted, declared, remembered, path): Absence => { if (!missing(path)) return Present; const folder = nearestExistingDirectory(path); if (folder === undefined) return Gone; if (mounted.kind === 'not-read') return MaybeNotMounted(folder, TheMountTableCouldNotBeRead); const between = notMountedAtOrAbove(mounted, declared, remembered, ancestors(path).slice(0, indexOf(folder))); if (between) return MaybeNotMounted(...between); if (mounted.names.includes(folder)) return Gone; if (declared.names.includes(folder)) return MaybeNotMounted(folder, ARegisterNamesIt); if (remembered.kind === 'not-read') return MaybeNotMounted(folder, TheRecordCouldNotBeRead); if (remembered.names.includes(folder)) return MaybeNotMounted(folder, APassSawItMounted); const above = notMountedAtOrAbove(mounted, declared, remembered, ancestors(path).slice(indexOf(folder) + 1)); if (above) return MaybeNotMounted(...above); return holdsNothing(folder) ? MaybeNotMounted(folder, TheFolderHoldsNothing) : Gone; };
/// ```
pub(super) fn absence_of_the_path(
    mounted: &DeclaredMounts,
    declared: &DeclaredMounts,
    remembered: &DeclaredMounts,
    path: &Path,
) -> Absence {
    // What: an entry that is there is `Present` unless a folder at or above it is a mount point a register or a pass names and no file
    // system is mounted at now.
    // Why: a bare mount point is an ordinary folder that is there, so an entry below it is what was written into it while its file system
    // was away, and that entry is no evidence about what the file system holds.
    // A build base whose dataset is away holds a recreated `toolchain` folder and still answered `Present` for the folder the ledgers live
    // in, so the nightly a ledger on that dataset pinned was retired with no line about the base
    // (Medium 1 of the second-pass read of `0.1.5-alpha.27`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!missing(path)) { const found = notMountedAtOrAbove(mounted, declared, remembered, ancestors(path)); return found ? { kind: 'maybe-not-mounted', folder: found[0], why: found[1] } : { kind: 'present' }; }
    // ```
    if !missing(path) {
        return match not_mounted_at_or_above(mounted, declared, remembered, path.ancestors()) {
            Some((folder, why)) => Absence::MaybeNotMounted {
                folder,
                why,
            },
            None => Absence::Present,
        };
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
    // What: `not_mounted_at_or_above(mounted, declared, remembered, path.ancestors().take_while(|above| above != folder))` asks about every folder
    // between the path and the deepest folder that is there: those folders are not there at all, so a mount point among them is the mount
    // point of a file system whose dataset was unmounted and whose mount point a later pass or a person removed.
    // Why: the record is the only file that still names such a folder, and a path below a mount point that is not there at all reads as gone
    // exactly as one below a bare mount point does (a base whose folder does not exist was retired by both reads of `0.1.5-alpha.26`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const between = notMountedAtOrAbove(mounted, declared, remembered, path.ancestors().slice(0, indexOf(folder))); if (between) return { kind: 'maybe-not-mounted', folder: between[0], why: between[1] };
    // ```
    if let Some((point, why)) = not_mounted_at_or_above(
        mounted,
        declared,
        remembered,
        path.ancestors().take_while(|above| {
            return *above != folder.as_path();
        }),
    ) {
        return Absence::MaybeNotMounted {
            folder: point,
            why,
        };
    }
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
    // What: `not_mounted_at_or_above(mounted, declared, remembered, path.ancestors().skip_while(|above| above != folder).skip(1))` asks about every
    // folder above the one that held the path.
    // Why: the deepest folder that is there is the folder the rule asked about before this, and it is the wrong one as soon as anything has
    // written a folder into a bare mount point: what cargo recreates under `~/.cache` is a folder the rule names, and the dataset is the
    // folder above it (Medium 2 of the second-pass read of `0.1.5-alpha.27`).
    // A folder a file system is mounted at now is passed over, because what is missing below it is missing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const above = notMountedAtOrAbove(mounted, declared, remembered, path.ancestors().slice(indexOf(folder) + 1)); if (above) return { kind: 'maybe-not-mounted', folder: above[0], why: above[1] };
    // ```
    if let Some((point, why)) = not_mounted_at_or_above(
        mounted,
        declared,
        remembered,
        path.ancestors()
            .skip_while(|above| {
                return *above != folder.as_path();
            })
            .skip(1),
    ) {
        return Absence::MaybeNotMounted {
            folder: point,
            why,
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
/// `fn not_mounted_at_or_above<'a>(mounted: &DeclaredMounts, declared: &DeclaredMounts, remembered: &DeclaredMounts, ancestors: impl Iterator<Item = &'a Path>) -> Option<(PathBuf, WhyNotConfirmed)>`
/// is the deepest folder among these ancestors
/// that a register or a pass names as a mount point
/// and that no file system is mounted at now,
/// with the fact that names it.
/// Why:
/// The mount point is the fact,
/// and the folder that held a missing path is only where the pass happens to look:
/// anything written into a bare mount point stands between the two,
/// and so does every folder of a path below one whose own folder was removed with the dataset.
/// A folder a file system is mounted at now is passed over rather than answered,
/// because the walk is only asked whether some folder above is missing its file system,
/// and the caller's own arms decide a folder that is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notMountedAtOrAbove = (mounted, declared, remembered, ancestors): [string, WhyNotConfirmed] | undefined => { for (const above of ancestors) { if (mounted.kind === 'names' && mounted.names.includes(above)) continue; if (declared.kind === 'names' && declared.names.includes(above)) return [above, 'a-register-names-it']; if (remembered.kind === 'names' && remembered.names.includes(above)) return [above, 'a-pass-saw-it-mounted']; } return undefined; };
/// ```
fn not_mounted_at_or_above<'a>(
    mounted: &DeclaredMounts,
    declared: &DeclaredMounts,
    remembered: &DeclaredMounts,
    ancestors: impl Iterator<Item = &'a Path>,
) -> Option<(PathBuf, WhyNotConfirmed)> {
    for above in ancestors {
        if let DeclaredMounts::Names(names) = mounted
            && names.iter().any(|point| {
                return point.as_path() == above;
            })
        {
            continue;
        }
        if let DeclaredMounts::Names(names) = declared
            && names.iter().any(|point| {
                return point.as_path() == above;
            })
        {
            return Some((
                above.to_path_buf(),
                WhyNotConfirmed::ARegisterNamesIt,
            ));
        }
        if let DeclaredMounts::Names(names) = remembered
            && names.iter().any(|point| {
                return point.as_path() == above;
            })
        {
            return Some((
                above.to_path_buf(),
                WhyNotConfirmed::APassSawItMounted,
            ));
        }
    }
    return None;
}

/// What:
/// `pub(super) fn file_system_not_mounted_at(mounted: &DeclaredMounts, declared: &DeclaredMounts, remembered: &DeclaredMounts, folder: &Path) -> Option<Absence>`
/// is whether the folder itself,
/// or a folder above it,
/// is a mount point a register or a pass names
/// and no file system is mounted at now,
/// and whether a reading this pass needed for that question could not be made.
/// Why:
/// The question above is about a path that is missing,
/// so it answers `Present` about a folder that is there,
/// and a build base whose dataset is away is exactly such a folder:
/// the nightly a ledger on that dataset pinned was retired with no line about the base
/// (Medium 1 of the second-pass read of `0.1.5-alpha.27`).
/// The two readings that qualify nothing are this question's own,
/// because a folder that is there is answered before they are reached above.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fileSystemNotMountedAt = (mounted, declared, remembered, folder): Absence | undefined => { if (mounted.kind === 'not-read') return { kind: 'maybe-not-mounted', folder, why: 'the-mount-table-could-not-be-read' }; const found = notMountedAtOrAbove(mounted, declared, remembered, ancestors(folder)); if (found) return { kind: 'maybe-not-mounted', folder: found[0], why: found[1] }; if (remembered.kind === 'not-read') return { kind: 'maybe-not-mounted', folder, why: 'the-record-could-not-be-read' }; return undefined; };
/// ```
pub(super) fn file_system_not_mounted_at(
    mounted: &DeclaredMounts,
    declared: &DeclaredMounts,
    remembered: &DeclaredMounts,
    folder: &Path,
) -> Option<Absence> {
    if matches!(mounted, DeclaredMounts::NotRead(_)) {
        return Some(Absence::MaybeNotMounted {
            folder: folder.to_path_buf(),
            why: WhyNotConfirmed::TheMountTableCouldNotBeRead,
        });
    }
    if let Some((point, why)) = not_mounted_at_or_above(mounted, declared, remembered, folder.ancestors()) {
        return Some(Absence::MaybeNotMounted {
            folder: point,
            why,
        });
    }
    if matches!(remembered, DeclaredMounts::NotRead(_)) {
        return Some(Absence::MaybeNotMounted {
            folder: folder.to_path_buf(),
            why: WhyNotConfirmed::TheRecordCouldNotBeRead,
        });
    }
    return None;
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
