//! What:
//! The walk over the folders above a path,
//! asking each of the three readings whether it names one of them.
//! Why:
//! An unmounted file system leaves its mount point as an ordinary folder,
//! so the fact that decides whether a missing path is gone is a mount point at or above it,
//! and a fact only counts when the folder is one the kernel does not say a file system is mounted at now,
//! which is the reading's answer only when the kernel still agrees with it.
//! The walk answers with the folder the reading itself spells,
//! because the sentence a person reads names the line they have to find and remove,
//! and the resolve of a folder's own spelling is kept per thread,
//! so a folder asked about twice costs one resolve.
//! It sits in a file of its own because `src/lean_mounts/absence.rs` has no code line left for it
//! (`rust/max-lines`,
//! 300).
//! A folder a file system is mounted at now is passed over,
//! and one whose line mounts a folder of another file system is not:
//! a bind mount's folder stands on a file system of its own while the file system its folders come from may be away,
//! so the folders at or above where the bind leads are asked the same three questions
//! (H-2 of the second-pass read of `0.1.5-alpha.30`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Readings = { mounted: Reading; declared: Reading; remembered: Reading }
//! export const notMountedAtOrAbove = (readings: Readings, ancestors: string[]): [string, WhyNotConfirmed] | undefined
//! export const namedWhereAMountLeads = (readings: Readings, point: string): [string, WhyNotConfirmed] | undefined
//! ```

/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types a folder and its spelling are.
/// Why:
/// The walk is about folders and answers with the spelling a reading wrote.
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
/// `use super::a_reading_prepared_for_the_match::Reading;` imports one reading and the lookups its lines answer.
/// Why:
/// The walk asks three readings about every folder,
/// and each of them is a lookup rather than a scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reading } from './a_reading_prepared_for_the_match.ts'
/// ```
use super::a_reading_prepared_for_the_match::Reading;
/// What:
/// `use super::one_folder_in_two_spellings::Spellings;` imports the prepared mount points of one reading.
/// Why:
/// One folder of a path is asked about more than once,
/// and the answer is kept by the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Spellings } from './one_folder_in_two_spellings.ts'
/// ```
use super::one_folder_in_two_spellings::Spellings;
/// Imports the kernel's answer about one folder,
/// and the question that asks it.
/// Why:
/// The readings are taken once when a pass starts and a pass may last five hours,
/// so a folder a reading names may have lost its file system since,
/// and a walk that stepped over it would read what is missing below it as gone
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
    /// The mount table this pass read named the folder as the mount point of a file system,
    /// and the kernel says no file system is mounted there now,
    /// so the file system left while the pass ran.
    AFileSystemLeftSinceThePassStarted,
    /// The folder is the mount point of an automount trigger and no line of the mount table is mounted over it,
    /// so the daemon that answers for every lookup below it may be gone,
    /// and an automount whose daemon is gone answers as an absent folder does.
    AnAutomountPointNothingIsMountedOver,
    /// The folder holds nothing and is no mount point of a mounted file system,
    /// so a file system that is not mounted there answers as it does.
    TheFolderHoldsNothing,
    /// The folder that held the path is a symbolic link whose target is not there,
    /// so what it named is not reachable at all.
    ALinkLeadsNowhere,
    /// The folder itself is not there at all,
    /// so the file system it is meant to hold may be away and everything of it is out of reach.
    TheFolderIsNotThere,
    /// The table of the file systems mounted in this process could not be read,
    /// so no folder can be told from a mount point nothing is mounted at.
    TheMountTableCouldNotBeRead,
    /// The record of the mount points an earlier pass saw could not be read,
    /// so no folder can be told from one a file system was mounted at.
    TheRecordCouldNotBeRead,
}

/// What:
/// `pub(super) struct Readings` is the three readings a pass asks about a folder.
/// Why:
/// One path asks about three readings,
/// so they travel together rather than as three arguments,
/// and a caller cannot hand in a reading and the prepared copy of a different one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Readings = { mounted: Reading; declared: Reading; remembered: Reading }
/// ```
pub(super) struct Readings<'a> {
    /// What `/proc/self/mountinfo` names,
    /// or the reason it could not be read.
    pub(super) mounted: &'a Reading,
    /// What the register of mounts names,
    /// or the reason it could not be read.
    pub(super) declared: &'a Reading,
    /// What this tool's own record names,
    /// or the reason it could not be read.
    pub(super) remembered: &'a Reading,
}

/// What:
/// `pub(super) fn not_mounted_at_or_above<'a>(readings: &Readings, ancestors: impl Iterator<Item = &'a Path>) -> Option<(PathBuf, WhyNotConfirmed)>`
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
/// A folder the mount table named and the kernel says no file system is mounted at now is answered as one whose file
/// system left while the pass ran,
/// because the reading was taken when the pass started
/// (H-1 of the second-pass read of `0.1.5-alpha.30`).
/// A folder a file system is mounted at now whose line mounts a folder of another file system is not passed over:
/// a bind mount's folder stands on a file system of its own,
/// and the folders at or above where the bind leads are asked the same three questions,
/// so a workspace reached through a bind mount of a folder whose file system is away is kept
/// (H-2 of the second-pass read of `0.1.5-alpha.30`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notMountedAtOrAbove = (readings, ancestors): [string, WhyNotConfirmed] | undefined => notMountedAtOrAboveAmong(readings, ancestors, true);
/// ```
pub(super) fn not_mounted_at_or_above<'a>(
    readings: &Readings,
    ancestors: impl Iterator<Item = &'a Path>,
) -> Option<(PathBuf, WhyNotConfirmed)> {
    return not_mounted_at_or_above_among(readings, ancestors, true);
}

/// What:
/// `pub(super) fn named_where_a_mount_leads(readings: &Readings, point: &Path) -> Option<(PathBuf, WhyNotConfirmed)>`
/// is the deepest folder at or above where the bind mount at this mount point leads that the register or the record names and
/// that no file system is mounted at now.
/// Why:
/// A bind mount's point is the root of a mount now,
/// so the question about the folder there answers nothing,
/// while the folders the mount's line shows are the file system that may be away,
/// and a workspace missing below the bind is kept by the fact that names them
/// (H-2 of the second-pass read of `0.1.5-alpha.30`, issue 6843).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namedWhereAMountLeads = (readings: Readings, point: string): [string, WhyNotConfirmed] | undefined => { for (const source of readings.mounted.leads().sourcesOf(point)) { const found = notMountedAtOrAboveAmong(readings, ancestorsOf(source), false); if (found !== undefined) return found; } return undefined; };
/// ```
pub(super) fn named_where_a_mount_leads(
    readings: &Readings,
    point: &Path,
) -> Option<(PathBuf, WhyNotConfirmed)> {
    // What: `sources` is the folders of this namespace that this mount point shows, and nothing for a mount of a whole file
    // system.
    // Why: a mount of a whole file system has no folder above it to ask about, and the loop below then does nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sources = readings.mounted.leads().sourcesOf(point)
    // ```
    let sources: &[PathBuf] = readings.mounted.leads().sources_of(point);
    for source in sources {
        // What: `found` asks the three readings about every folder at or above the folder the bind shows, and follows no second
        // bind in turn.
        // Why: one bind is followed, so the question stays bounded: a bind of a folder inside another bind's folder is placed by
        // the pass that reads the table the outer mount was made under.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = notMountedAtOrAboveAmong(readings, ancestorsOf(source), false)
        // ```
        let found: Option<(PathBuf, WhyNotConfirmed)> = not_mounted_at_or_above_among(
            readings,
            source.ancestors(),
            false,
        );
        if let Some(answer) = found {
            return Some(answer);
        }
    }
    // What: `None` is the answer that the file system where this bind leads is mounted now, or that nothing names it.
    // Why: the caller then answers the removal the mounted arm answers for a file system that is there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined
    // ```
    return None;
}

/// What:
/// `fn not_mounted_at_or_above_among<'a>(readings: &Readings, ancestors: impl Iterator<Item = &'a Path>, follow_where_binds_lead: bool)`
/// is the walk,
/// with the answer whether a bind mount's folders are asked about in turn.
/// Why:
/// The question about a folder a bind shows is this same walk over the folders above it,
/// and a walk that followed the bind it found there would ask about itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notMountedAtOrAboveAmong = (readings, ancestors, follow: boolean): [string, WhyNotConfirmed] | undefined => { for (const above of ancestors) { const named = readings.mounted.spellings().namedPoint(above); if (named !== undefined) { if (isAFileSystemMountedThereNow(named) === 'mounted') { if (follow) { const leads = namedWhereAMountLeads(readings, named); if (leads !== undefined) return leads; } continue; } return [named, 'a-file-system-left-since-the-pass-started']; } const row = readings.declared.spellings().namedPoint(above); if (row !== undefined) return [row, 'a-register-names-it']; const line = readings.remembered.spellings().namedPoint(above); if (line !== undefined) return [line, 'a-pass-saw-it-mounted']; } return undefined; };
/// ```
fn not_mounted_at_or_above_among<'a>(
    readings: &Readings,
    ancestors: impl Iterator<Item = &'a Path>,
    follow_where_binds_lead: bool,
) -> Option<(PathBuf, WhyNotConfirmed)> {
    // What: the three readings' prepared mount points, taken once so the walk does not ask each reading for them per folder.
    // Why: an accessor call per folder of per ancestor is work this round removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mountedNames = readings.mounted.spellings()
    // ```
    let mounted_names: &Spellings = readings.mounted.spellings();
    let declared_names: &Spellings = readings.declared.spellings();
    let remembered_names: &Spellings = readings.remembered.spellings();
    for above in ancestors {
        // What: `named` is the mount table's own line that names this folder, and `None` when no line names it.
        // Why: the reading says a file system is mounted there, and only the kernel can say whether one still is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const named = mountedNames.namedPoint(above)
        // ```
        let named: Option<&Path> = mounted_names.named_point(above);
        if let Some(point) = named {
            // What: `is_a_file_system_mounted_there_now(point)` asks the kernel whether a file system is mounted at the folder now.
            // Why: a folder the table names ends this folder's question, because what is missing below a mounted file system is
            // missing; a table that could not be read names nothing, and the caller's own arms decide what that costs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (isAFileSystemMountedThereNow(point) === 'mounted') { ... }
            // ```
            if is_a_file_system_mounted_there_now(point) == MountedNow::Mounted {
                // What: `named_where_a_mount_leads(readings, point)` is the folder a register or the record names at or above where
                // this mount's line shows a folder of another file system.
                // Why: a file system is mounted at this folder, so the kernel's answer says nothing about the file system the
                // folders come from: a bind mount shows a folder of a file system that may be away, and what is missing below it may
                // be on that file system (H-2 of the second-pass read of `0.1.5-alpha.30`).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (follow) { const leads = namedWhereAMountLeads(readings, point); if (leads !== undefined) return leads; }
                // ```
                if follow_where_binds_lead {
                    let leads: Option<(PathBuf, WhyNotConfirmed)> =
                        named_where_a_mount_leads(readings, point);
                    if let Some(answer) = leads {
                        return Some(answer);
                    }
                }
                // What: `continue` is the answer that this folder is a file system that is there, so the walk goes on above it.
                // Why: an absence under a mounted file system whose folders come from nowhere else is an absence.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // continue
                // ```
                continue;
            }
            // What: the file system the reading named has left since the pass started, so the folder is a mount point nothing is
            // mounted at now and an answer resting on it keeps what lies under it.
            // Why: this is the one fact that tells the state issue 6842 names from a file deleted out of a live file system, and the
            // walk answers it with the folder the reading spells so a person can find it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [point, 'a-file-system-left-since-the-pass-started'];
            // ```
            return Some((
                point.to_path_buf(),
                WhyNotConfirmed::AFileSystemLeftSinceThePassStarted,
            ));
        }
        // What: `row` is the register's own line that names this folder, under either spelling.
        // Why: a folder a register names is a file system that is meant to be there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row = declaredNames.namedPoint(above)
        // ```
        let row: Option<&Path> = declared_names.named_point(above);
        if let Some(found) = row {
            return Some((
                found.to_path_buf(),
                WhyNotConfirmed::ARegisterNamesIt,
            ));
        }
        // What: `line` is the record's own line that names this folder, under either spelling.
        // Why: a folder a pass saw a file system mounted at is a file system that was there and is not now.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const line = rememberedNames.namedPoint(above)
        // ```
        let line: Option<&Path> = remembered_names.named_point(above);
        if let Some(found) = line {
            return Some((
                found.to_path_buf(),
                WhyNotConfirmed::APassSawItMounted,
            ));
        }
    }
    // What: `None` is the walk's answer that no folder among these is a mount point no file system is mounted at.
    // Why: the caller's own arms decide a folder that is there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}
