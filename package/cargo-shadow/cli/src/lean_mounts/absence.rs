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
//! a folder at or above the path is a mount point of a file system the kernel says is mounted there now,
//! so what is missing below it is missing;
//! a folder the mount table named when the pass started and the kernel says no file system is mounted at now,
//! so its file system left while the pass ran and the table's line for it is stale;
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
//! The first of those is asked of where a mount leads as well as of the folder itself:
//! a bind mount's point is the root of a mount now,
//! and the folders its line shows come from a file system that may be away,
//! so the folders at or above where the bind leads are asked about rather than passed over
//! (H-2 of the second-pass read of `0.1.5-alpha.30`,
//! `src/lean_mounts/where_a_bind_mount_leads.rs`).
//! It sits in a file of its own because `src/lean_mounts.rs` has no code line left for it (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Absence = { kind: 'present' } | { kind: 'gone' } | { kind: 'maybe-not-mounted'; folder: string; why: WhyNotConfirmed };
//! export type WhyNotConfirmed = 'a-register-names-it' | 'a-pass-saw-it-mounted' | 'a-file-system-left-since-the-pass-started' | 'the-folder-holds-nothing' | 'the-mount-table-could-not-be-read' | 'the-record-could-not-be-read';
//! export const nearestExistingDirectory = (path: string): string | undefined
//! export const holdsNothing = (folder: string): boolean
//! export const notMountedAtOrAbove = (mounted, declared, remembered, ancestors): [string, WhyNotConfirmed] | undefined
//! ```

/// Imports one reading of mount points,
/// with the lookups its lines answer built once.
/// Why:
/// The rule compares folders against the mount points of three readings,
/// and each of them is a lookup rather than a scan of the reading's lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reading } from './a_reading_prepared_for_the_match.ts'
/// ```
use super::a_reading_prepared_for_the_match::Reading;
/// Imports what one file said,
/// which no answer of the rule needs now:
/// the readings the rule asks are prepared,
/// and this name is only what the arms below match on.
use super::declared_and_mounted::DeclaredMounts;
/// Imports the kernel's answer about one folder,
/// and the question that asks it.
/// Why:
/// The mount table is read once when a pass starts and a pass may last five hours,
/// so a folder it names as a mount point may have lost its file system since,
/// and an absence below it may not be answered as gone from that reading only
/// (H-1 of the second-pass read of `0.1.5-alpha.30`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MountedNow, isAFileSystemMountedThereNow } from './is_a_file_system_mounted_there_now.ts'
/// ```
use super::is_a_file_system_mounted_there_now::{
    MountedNow,
    is_a_file_system_mounted_there_now,
};
/// Imports the question every folder at or above a path stands at,
/// under the spelling the path was given,
/// and under the spelling its symbolic links lead to.
/// Why:
/// A mount point above the folder a link leads to stands in no folder the path spells,
/// so a walk of the spelled folders alone never meets it and reads the absence below it as a deletion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ancestorsUnderEverySpelling } from './one_folder_in_two_spellings.ts'
/// ```
use super::one_folder_in_two_spellings::ancestors_under_every_spelling;
/// Imports the two questions that find the folder that held a missing path:
/// the deepest entry at or above it that is there,
/// and the deepest folder there.
/// Why:
/// The rule starts from that folder,
/// and the questions sit in a file of their own because this one has no code line left for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nearestExistingDirectory, nearestExistingEntry } from './the_nearest_entry_that_is_there.ts'
/// ```
use super::the_nearest_entry_that_is_there::{
    nearest_existing_directory,
    nearest_existing_entry,
};
/// Imports the walk over the folders above a path,
/// the three readings it asks,
/// and the fact that leaves an absence open.
/// Why:
/// The rule's own arms decide what a folder being a mount point of a mounted file system means,
/// and the walk says which folder a register or the record names;
/// it sits in its own file because this one has no code line left for it (`rust/max-lines`,
/// 300).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Readings, WhyNotConfirmed, notMountedAtOrAbove } from './the_walk_over_the_folders_above_a_path.ts'
/// ```
use super::the_walk_over_the_folders_above_a_path::{
    Readings,
    WhyNotConfirmed,
    named_where_a_mount_leads,
    not_mounted_at_or_above,
};
/// Imports the operating system's own answer about whether an entry is there,
/// which is where every question here starts.
use crate::lean_identity::missing;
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
        return matches!(self, Absence::MaybeNotMounted { .. });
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
                format!(
                    "a register of mounts names {named} and no file system is mounted there now"
                ),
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
            WhyNotConfirmed::AFileSystemLeftSinceThePassStarted => (
                format!(
                    "the mount table this pass read named {named} as the mount point of a file system and none is mounted there now, so it left while the pass ran"
                ),
                String::from(
                    "mount it and run again: the next pass reads the mount table when it starts, and the tree whose workspace it holds is judged then",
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
            WhyNotConfirmed::ALinkLeadsNowhere => (
                format!(
                    "the folder {named} that held it is a symbolic link that leads nowhere, so the file system it names is not mounted or the folder behind it is gone"
                ),
                String::from(
                    "mount the file system and run again, or remove that link if nothing will be behind it again, and the next pass then reads the file it held as absent",
                ),
            ),
            WhyNotConfirmed::AnAutomountPointNothingIsMountedOver => (
                format!(
                    "the folder {named} is the mount point of an automount trigger and no file system is mounted over it, and an automount whose daemon is gone answers as an absent folder does"
                ),
                String::from(
                    "start the daemon that answers for that point and run again, or remove that folder if nothing will be mounted there again, and the next pass then reads the file it held as absent",
                ),
            ),
            WhyNotConfirmed::TheFolderIsNotThere => (
                format!(
                    "the folder {named} is not there at all, so the file system it is meant to hold may be away and every ledger and pin file of it is out of reach"
                ),
                String::from(
                    "mount the file system and run again, or create that folder if it is what went, and the next pass then reads the ledgers it holds",
                ),
            ),
            WhyNotConfirmed::TheMountTableCouldNotBeRead => (
                String::from(
                    "no folder can be told from a mount point nothing is mounted at, because the table of the file systems mounted in this process could not be read",
                ),
                String::from(
                    "the next pass reads the table again, and nothing is removed or retired on an absence this pass could not qualify",
                ),
            ),
            WhyNotConfirmed::TheRecordCouldNotBeRead => (
                String::from(
                    "no folder can be told from one a file system was mounted at, because the record of the mount points an earlier pass saw could not be read",
                ),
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
/// `pub(super) fn absence_of_the_path(mounted: &Reading, declared: &Reading, remembered: &Reading, path: &Path) -> Absence`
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
/// const absenceOfThePath = (mounted: Reading, declared: Reading, remembered: Reading, path): Absence => { if (!missing(path)) return Present; const folder = nearestExistingDirectory(path); if (folder === undefined) return Gone; if (mounted.kind === 'not-read') return MaybeNotMounted(folder, TheMountTableCouldNotBeRead); const between = notMountedAtOrAbove(mounted, declared, remembered, ancestors(path).slice(0, indexOf(folder))); if (between) return MaybeNotMounted(...between); const named = mounted.names.includes(folder); if (named) { if (isAFileSystemMountedThereNow(folder) === 'mounted') return Gone; return MaybeNotMounted(folder, AFileSystemLeftSinceThePassStarted); } if (declared.names.includes(folder)) return MaybeNotMounted(folder, ARegisterNamesIt); if (remembered.kind === 'not-read') return MaybeNotMounted(folder, TheRecordCouldNotBeRead); if (remembered.names.includes(folder)) return MaybeNotMounted(folder, APassSawItMounted); const above = notMountedAtOrAbove(mounted, declared, remembered, ancestors(path).slice(indexOf(folder) + 1)); if (above) return MaybeNotMounted(...above); return holdsNothing(folder) ? MaybeNotMounted(folder, TheFolderHoldsNothing) : Gone; };
/// ```
pub(super) fn absence_of_the_path(
    mounted: &Reading,
    declared: &Reading,
    remembered: &Reading,
    path: &Path,
) -> Absence {
    // What: the three readings together.
    // Why: every arm below asks the same readings about the same folders of one path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readings = { mounted, declared, remembered };
    // ```
    let readings: Readings = Readings {
        mounted,
        declared,
        remembered,
    };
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
    // if (!missing(path)) { const found = notMountedAtOrAbove(mounted, declared, remembered, ancestorsUnderEverySpelling(path)); return found ? { kind: 'maybe-not-mounted', folder: found[0], why: found[1] } : { kind: 'present' }; }
    // ```
    if !missing(path) {
        return match not_mounted_at_or_above(
            &readings,
            ancestors_under_every_spelling(path)
                .iter()
                .map(PathBuf::as_path),
        ) {
            Some((folder, why)) => Absence::MaybeNotMounted {
                folder,
                why,
            },
            None => Absence::Present,
        };
    }
    // What: `nearest_existing_directory(path)` is the deepest folder above the path that is there, which is the folder a file
    // system that is not mounted would have to be mounted at, and `nearest_existing_entry(path)` is the same question answered
    // about an entry of any kind.
    // Why: everything below such a mount point answers `NotFound`, and the mount point itself is an ordinary directory;
    // and an entry that is a link whose target is not there is no `NotFound` of the kernel's, so it may stand where a mount point
    // was and its absence is never the pass's to rest on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = nearestExistingDirectory(path); if (folder === undefined) return nearestExistingEntry(path) === undefined ? { kind: 'gone' } : { kind: 'maybe-not-mounted', folder: nearestExistingEntry(path), why: 'the-folder-holds-nothing' };
    // ```
    let folder: PathBuf = match nearest_existing_directory(path) {
        Some(found) => found,
        None => match nearest_existing_entry(path) {
            Some(found) => {
                return Absence::MaybeNotMounted {
                    folder: found,
                    why: WhyNotConfirmed::ALinkLeadsNowhere,
                };
            }
            None => return Absence::Gone,
        },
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
        &readings,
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
    if matches!(mounted.reading(), DeclaredMounts::NotRead(_)) {
        return Absence::MaybeNotMounted {
            folder,
            why: WhyNotConfirmed::TheMountTableCouldNotBeRead,
        };
    }
    // What: `point` is the mount table's own line that names the folder, under either spelling, and `None` when no line names it.
    // Why: the reading says a file system is mounted there, and only the kernel can say whether one still is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const point = namedPoint(mounted, folder)
    // ```
    let point: Option<&Path> = readings.mounted.spellings().named_point(&folder);
    if let Some(named) = point {
        // What: `named_where_a_mount_leads(&readings, named)` is the folder the register or the record names at or above where this
        // bind mount's line shows a folder of another file system.
        // Why: a file system is mounted at the folder that held the path, so the kernel's answer is no evidence about the file
        // system the folders come from: a bind mount made while that file system was away shows a folder of the one that is
        // mounted, and a workspace missing below it is only away (H-2 of the second-pass read of `0.1.5-alpha.30`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isAFileSystemMountedThereNow(named) === 'mounted') { const leads = namedWhereAMountLeads(readings, named); if (leads !== undefined) return { kind: 'maybe-not-mounted', folder: leads[0], why: leads[1] }; return { kind: 'gone' }; }
        // ```
        if is_a_file_system_mounted_there_now(named) == MountedNow::Mounted {
            // What: `leads` is the fact that leaves the absence open, when the folders this bind shows are under a folder whose file
            // system is away.
            // Why: the tree whose ledger names a workspace below the bind is then kept, and the line names the folder a person
            // mounts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const leads = namedWhereAMountLeads(readings, named)
            // ```
            let leads: Option<(PathBuf, WhyNotConfirmed)> =
                named_where_a_mount_leads(&readings, named);
            if let Some((named_folder, why)) = leads {
                return Absence::MaybeNotMounted {
                    folder: named_folder,
                    why,
                };
            }
            // What: a record this pass could not read qualifies nothing here either, so the absence is kept and says that the record
            // was not read.
            // Why: the folders where this bind leads are one of the questions that record answers, so its silence is not the answer
            // that no folder above them is a mount point of a file system that is away;
            // the answer below is the removal, and it would have taken a tree whose workspace is only away
            // (H-1 of the second-pass read of `0.1.5-alpha.31`, issue 6878).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (remembered.kind === 'not-read') return { kind: 'maybe-not-mounted', folder, why: 'the-record-could-not-be-read' };
            // ```
            if matches!(remembered.reading(), DeclaredMounts::NotRead(_)) {
                return Absence::MaybeNotMounted {
                    folder,
                    why: WhyNotConfirmed::TheRecordCouldNotBeRead,
                };
            }
            // What: `readings.mounted.automount_points().names(named)` says the folder is the mount point of an automount trigger that no
            // line of the table is mounted over, and the absence below it is then kept.
            // Why: a trigger is a mount of its own, so the kernel answers that the point is the root of a mount whether or not anything is
            // mounted over it, while the daemon that answers for every lookup below it may be gone;
            // the kernel then answers `ENOENT` below the point, and the arm answered `Gone` and removed a tree whose workspace was only
            // out of reach (L-1 of the second-pass read of `0.1.5-alpha.32`, issue 6892).
            // A file system mounted over the trigger names the point a second time, so the folders below it are that file system's and an
            // absence there is the deletion this arm exists for.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (readings.mounted.automountPoints().names(named)) return { kind: 'maybe-not-mounted', folder: named, why: 'an-automount-point-nothing-is-mounted-over' };
            // ```
            if readings.mounted.automount_points().names(named) {
                return Absence::MaybeNotMounted {
                    folder: named.to_path_buf(),
                    why: WhyNotConfirmed::AnAutomountPointNothingIsMountedOver,
                };
            }
            // What: `Absence::Gone` is the answer for a file system that is mounted at the folder and whose folders come from no file
            // system that is away.
            // Why: a workspace deleted from inside a mounted file system is gone, which is the removal this arm exists for.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'gone' }
            // ```
            return Absence::Gone;
        }
        // What: the file system the reading named has left since the pass started, so the folder that held the path is a mount
        // point nothing is mounted at now.
        // Why: a workspace that is missing below it may be on a file system that is away, and the line says which folder and what a
        // person does about it (H-1 of the second-pass read of `0.1.5-alpha.30`, issue 6842).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'maybe-not-mounted', folder: named, why: 'a-file-system-left-since-the-pass-started' };
        // ```
        return Absence::MaybeNotMounted {
            folder: named.to_path_buf(),
            why: WhyNotConfirmed::AFileSystemLeftSinceThePassStarted,
        };
    }
    // What: a register of mounts that names the folder says a file system is meant to be there.
    // Why: a row of `/etc/fstab` is a declaration, and the folder holds a file system that is not mounted when the table does
    // not name it, whether it is empty or holds what something wrote while it was away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (namedPoint(declared, folder) !== undefined) return { kind: 'maybe-not-mounted', folder: namedPoint(declared, folder), why: 'a-register-names-it' };
    // ```
    // What: `row` is the register's own line that names the folder, under either spelling.
    // Why: a person's sentence names the folder of the row to find and remove, which is the register's own spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = declared.spellings().namedPoint(folder)
    // ```
    let row: Option<&Path> = readings.declared.spellings().named_point(&folder);
    if let Some(declared_line) = row {
        return Absence::MaybeNotMounted {
            folder: declared_line.to_path_buf(),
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
    if matches!(remembered.reading(), DeclaredMounts::NotRead(_)) {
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
    // if (namedPoint(remembered, folder) !== undefined) return { kind: 'maybe-not-mounted', folder: namedPoint(remembered, folder), why: 'a-pass-saw-it-mounted' };
    // ```
    // What: `line` is the record's own line that names the folder, under either spelling.
    // Why: a person's sentence names the folder of the line to find and remove, which is the record's own spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = readings.remembered.spellings().namedPoint(folder)
    // ```
    let line: Option<&Path> = readings.remembered.spellings().named_point(&folder);
    if let Some(recorded_line) = line {
        return Absence::MaybeNotMounted {
            folder: recorded_line.to_path_buf(),
            why: WhyNotConfirmed::APassSawItMounted,
        };
    }
    // What: `not_mounted_at_or_above(mounted, declared, remembered, ancestors_under_every_spelling(folder).skip(1))` asks about every
    // folder above the one that held the path,
    // once as the path spells them and once as the links along the path resolve them.
    // Why: the deepest folder that is there is the folder the rule asked about before this, and it is the wrong one as soon as anything has
    // written a folder into a bare mount point: what cargo recreates under `~/.cache` is a folder the rule names, and the dataset is the
    // folder above it (Medium 2 of the second-pass read of `0.1.5-alpha.27`).
    // The folders above the resolved spelling are what a link to a folder below a mount point hides:
    // the mount point stands above the folder the link leads to and above nothing the path spells
    // (H-2 of the second-pass read of `0.1.5-alpha.29`).
    // A folder a file system is mounted at now is passed over, because what is missing below it is missing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const above = notMountedAtOrAbove(mounted, declared, remembered, ancestorsUnderEverySpelling(folder).slice(1)); if (above) return { kind: 'maybe-not-mounted', folder: above[0], why: above[1] };
    // ```
    if let Some((named_above, why)) = not_mounted_at_or_above(
        &readings,
        // What: `skip(1)` drops the first folder of the list, which is the folder that held the path itself.
        // Why: that folder is what the five arms above this one answered, and asking the readings about it again cannot answer differently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // .slice(1)
        // ```
        ancestors_under_every_spelling(&folder)
            .iter()
            .map(PathBuf::as_path)
            .skip(1),
    ) {
        return Absence::MaybeNotMounted {
            folder: named_above,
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
/// `pub(super) fn file_system_not_mounted_at(mounted: &Reading, declared: &Reading, remembered: &Reading, folder: &Path) -> Option<Absence>`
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
/// The folders above the folder are asked about under both spellings,
/// because the base a person configured through a link to a folder below a mount point
/// is a folder whose mount point the path never spells
/// (H-2 of the second-pass read of `0.1.5-alpha.29`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fileSystemNotMountedAt = (mounted: Reading, declared: Reading, remembered: Reading, folder): Absence | undefined => { if (mounted.kind === 'not-read') return { kind: 'maybe-not-mounted', folder, why: 'the-mount-table-could-not-be-read' }; const found = notMountedAtOrAbove(mounted, declared, remembered, ancestorsUnderEverySpelling(folder)); if (found) return { kind: 'maybe-not-mounted', folder: found[0], why: found[1] }; if (remembered.kind === 'not-read') return { kind: 'maybe-not-mounted', folder, why: 'the-record-could-not-be-read' }; return undefined; };
/// ```
pub(super) fn file_system_not_mounted_at(
    mounted: &Reading,
    declared: &Reading,
    remembered: &Reading,
    folder: &Path,
) -> Option<Absence> {
    if matches!(mounted.reading(), DeclaredMounts::NotRead(_)) {
        return Some(Absence::MaybeNotMounted {
            folder: folder.to_path_buf(),
            why: WhyNotConfirmed::TheMountTableCouldNotBeRead,
        });
    }
    // What: the three readings together.
    // Why: this question's own arms ask the same readings about the folder and the folders above it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readings = { mounted, declared, remembered };
    // ```
    let readings: Readings = Readings {
        mounted,
        declared,
        remembered,
    };
    if let Some((point, why)) = not_mounted_at_or_above(
        &readings,
        ancestors_under_every_spelling(folder)
            .iter()
            .map(PathBuf::as_path),
    ) {
        return Some(Absence::MaybeNotMounted {
            folder: point,
            why,
        });
    }
    // What: `crate::lean_identity::missing(folder)` says the folder itself is not there at all, which no reading above has named.
    // Why: a build base whose own folder went with its dataset is that state,
    // and its ledgers are unreachable rather than empty, so the nightly one of them pins was retired with no line about the base
    // (the state the second-pass read of `0.1.5-alpha.28` named as the third reader's Medium 3,
    // and the one the README names as a mount point whose folder went with its dataset and that no line of the record names).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (missing(folder)) return { kind: 'maybe-not-mounted', folder, why: 'the-folder-is-not-there' };
    // ```
    if crate::lean_identity::missing(folder) {
        return Some(Absence::MaybeNotMounted {
            folder: folder.to_path_buf(),
            why: WhyNotConfirmed::TheFolderIsNotThere,
        });
    }
    if matches!(remembered.reading(), DeclaredMounts::NotRead(_)) {
        return Some(Absence::MaybeNotMounted {
            folder: folder.to_path_buf(),
            why: WhyNotConfirmed::TheRecordCouldNotBeRead,
        });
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
