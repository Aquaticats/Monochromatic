//! What:
//! Whether the absence of a path may be a file system that is not mounted,
//! and never a path that is gone.
//! Why:
//! An unmounted file system leaves its mount point as an ordinary directory,
//! and every path below it answers `NotFound`,
//! so a workspace a ledger names,
//! a source a dependency file lists,
//! a registered checkout on that file system,
//! and the build base itself all read as confirmed gone
//! and their trees went at the seven-day bar while the nightly their lock pins was retired
//! (Medium 2 of the second-pass read of `0.1.5-alpha.25`,
//! and Medium 1 and Medium 2 of the second-pass read of `0.1.5-alpha.26`).
//! The rule a pass can keep is a rule about what it can tell apart:
//! a folder at or above the path is a mount point of a file system mounted now,
//! so what is missing below it is missing;
//! a register of mounts names such a folder,
//! so a file system is meant to be there;
//! a pass of this tool saw a file system mounted there,
//! so one was and is not now;
//! or the folder that held the path holds nothing,
//! so a file system that is not mounted there answers exactly as the folder does.
//! The mount point is asked about wherever it stands above the path and whether the path is there or not,
//! because a bare mount point is an ordinary folder that holds whatever was written into it while its file system was away
//! (Medium 1 and Medium 2 of the second-pass read of `0.1.5-alpha.27`).
//! The folders are asked about under the spelling the path was given and under the spelling its symbolic links lead to,
//! because a link to a folder below a mount point names that folder and stands on neither the mount point nor any folder above it
//! (H-2 of the second-pass read of `0.1.5-alpha.29`).
//! A folder that a file system is mounted at now is passed over,
//! and one whose mount shows a folder of another file system is not:
//! a bind mount stands on a file system of its own while the folders it shows come from one that may be away,
//! so the folders at or above where the bind leads are asked about as well
//! (H-2 of the second-pass read of `0.1.5-alpha.30`).
//! The rule is written in `src/lean_mounts/absence.rs`,
//! the two files a host declares and mounts its file systems through in `src/lean_mounts/declared_and_mounted.rs`,
//! what a line of the mount table says about the folder inside its file system and where a bind mount leads in
//! `src/lean_mounts/where_a_bind_mount_leads.rs`,
//! and this tool's own record of the mount points it has seen in `src/lean_mounts/remembered_mount_points.rs`,
//! because `src/lean_identity.rs` has no code line left to hold them (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Absence = { kind: 'present' } | { kind: 'gone' } | { kind: 'maybe-not-mounted'; folder: string; why: WhyNotConfirmed };
//! export const table = (): MountTable
//! export const absenceOf = (path: string): Absence
//! export const absentFileSystemAt = (folder: string): Absence | undefined
//! export const confirmedGone = (path: string): boolean
//! export const readingNotes = (): string[]
//! export const rememberWhatIsMounted = (state: string | undefined): string[]
//! ```

/// What:
/// `use std::path::Path;` imports the borrowed path type a missing path is.
/// Why:
/// Both the question and the answer name a directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::Path;
/// What:
/// `use std::path::PathBuf;` imports the owned path type the mount points a removal rests on are kept in.
/// Why:
/// A removal carries the folders its reason rests on from the rule to the rename,
/// so the list is owned rather than borrowed from a reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string
/// ```
use std::path::PathBuf;
/// What:
/// `use std::sync::OnceLock;` imports the cell the mount table of one process is read into once.
/// Why:
/// Every tree of a pass asks about the table,
/// so it is read once rather than once per question.
/// What changes under a process is not the table but the file systems it names:
/// a pass may last five hours (`RUN_DEADLINE_SECONDS` in `src/lean_policy.rs`),
/// and a file system unmounted in that time leaves its line in this table saying "mounted"
/// (H-1 of the second-pass read of `0.1.5-alpha.30`).
/// So the reading answers what a folder was when the pass started,
/// and every answer that rests on a folder being a mount point of a file system mounted now
/// asks the kernel again through `src/lean_mounts/is_a_file_system_mounted_there_now.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let table: MountTable | undefined
/// ```
use std::sync::OnceLock;

/// One reading of mount points,
/// with the lookups its lines answer built once when the reading is read.
/// Why:
/// The rule asks three readings about every folder above every path,
/// and a reading it scanned line by line for every one of those questions is the cost measured on 2026-12-01.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reading } from './a_reading_prepared_for_the_match.ts'
/// ```
mod a_reading_prepared_for_the_match;
/// The rule,
/// the three answers it gives,
/// and the two questions it asks of the folder above a missing path.
mod absence;
/// The mount points of the mount table whose own line is an automount trigger and over which no second line of the table is mounted.
/// Why:
/// The kernel answers that such a point is the root of a mount while the daemon that answers for every lookup below it may be gone,
/// so an absence below one is no evidence that a workspace was deleted
/// (L-1 of the second-pass read of `0.1.5-alpha.32`,
/// issue 6892).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { AutomountPointsNothingIsMountedOver } from './lean_mounts/an_automount_point_nothing_is_mounted_over.ts'
/// ```
mod an_automount_point_nothing_is_mounted_over;
/// The file systems that are declared and those that are mounted.
mod declared_and_mounted;
/// When a remembered mount point is forgotten.
mod forgetting_a_mount_point;
/// Whether a file system is mounted at a folder now,
/// as the kernel answers it at the moment the question is asked.
/// Why:
/// The three readings are taken once when a pass starts and a pass may last five hours,
/// so a folder a reading names as a mount point may have lost its file system since,
/// and a reading may not answer a removal about it (H-1 of the second-pass read of `0.1.5-alpha.30`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { MountedNow, isAFileSystemMountedThereNow } from './lean_mounts/is_a_file_system_mounted_there_now.ts'
/// ```
mod is_a_file_system_mounted_there_now;
/// The question whether a mount point's line and the path a pass asks about name one folder when they are spelled differently,
/// the folders a path stands at or above under both spellings,
/// and the prepared lookups a reading answers it with.
/// Why:
/// A person reaches a mount point through a link,
/// and the table keeps the spelling the kernel gave it,
/// so the two spellings have to be matched as folders rather than as bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Spellings, ancestorsUnderEverySpelling } from './lean_mounts/one_folder_in_two_spellings.ts'
/// ```
mod one_folder_in_two_spellings;
/// This tool's own record of the mount points a pass has seen a file system mounted at.
mod remembered_mount_points;
/// The words for a record that is not read.
mod why_the_record_is_not_read;
/// What the computer itself says it can mount.
mod what_the_computer_declares;
/// The walk over the folders above a path,
/// which asks the three readings whether they name one of them.
/// Why:
/// `absence.rs` has no code line left for it,
/// and the walk is read by the rule alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { notMountedAtOrAbove } from './the_walk_over_the_folders_above_a_path.ts'
/// ```
mod the_walk_over_the_folders_above_a_path;
/// Re-exports the question the deletion walk asks about a directory it would enter:
/// whether a file system is mounted at that directory now,
/// and so whether the walk must leave it and everything under it.
/// Why:
/// The walk's own boundary is the device number of each entry,
/// and a mount of the same file system below a claimed tree (a bind mount) carries the tree's own device number,
/// so the device alone would let the walk delete a person's folder through the mount point
/// (M-1 of the second-pass read of `0.1.5-alpha.32`,
/// issue 6891).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { aMountBeginsAt } from './lean_mounts/is_a_file_system_mounted_there_now.ts'
/// ```
pub(crate) use self::is_a_file_system_mounted_there_now::a_mount_begins_at;
/// What each line of the mount table says about the folder inside its file system that it shows,
/// and where a bind mount's line leads.
/// Why:
/// A bind mount is a mount point a file system is mounted at now whose folders come from a file system that may be away,
/// so the kernel's answer about the mount point is `yes` while the folder the workspace lies in is out of reach,
/// and the line's root field is the only place that folder is named (H-2 of the second-pass read of `0.1.5-alpha.30`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { MountLine, WhereTheBindsLead, mountTableLines, whereTheBindsLead } from './lean_mounts/where_a_bind_mount_leads.ts'
/// ```
mod where_a_bind_mount_leads;
/// Re-exports the answer a control hands in for the question whether a file system is mounted at a folder now,
/// and the install that makes it this process's.
/// Why:
/// A control outside this module builds a state a host cannot build without mounting something,
/// and every control of this crate hands in its state through a name this module publishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { TheAnswerAProcessIsGiven, installTheAnswerAboutMountsNow } from './lean_mounts/is_a_file_system_mounted_there_now.ts'
/// ```
#[cfg(test)]
pub use self::is_a_file_system_mounted_there_now::{
    TheAnswerAProcessIsGiven,
    install_the_answer_about_mounts_now,
    the_file_system_leaves_now,
};
/// The deepest entry at or above a path that is there,
/// and the deepest folder at or above a path that is there.
/// Why:
/// Every question the rule asks starts from the folder that held a missing path,
/// and these two questions answer which folder that is,
/// so they sit beside the rule,
/// in a file of their own,
/// because the rule's file has no code line left for them (`rust/max-lines`,
/// 300).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { nearestExistingEntry, nearestExistingDirectory } from './lean_mounts/the_nearest_entry_that_is_there.ts'
/// ```
mod the_nearest_entry_that_is_there;
/// Imports one reading of mount points,
/// with the lookups its lines answer built once.
/// Why:
/// The table holds its three readings prepared,
/// so no question of a pass scans a file again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reading } from './a_reading_prepared_for_the_match.ts'
/// ```
use self::a_reading_prepared_for_the_match::Reading;
/// Imports the three answers a path's absence has,
/// and the rule itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Absence, WhyNotConfirmed, absenceOfThePath } from './lean_mounts/absence.ts'
/// ```
pub use self::absence::Absence;
/// Imports the one rule the three answers are made by.
/// Why:
/// The table holds the readings and the rule decides,
/// so a test can hand in readings a host cannot build and read the same rule every pass reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { absenceOfThePath } from './lean_mounts/absence.ts'
/// ```
use self::absence::absence_of_the_path;
/// Imports the question whether a folder that is there is a mount point nothing is mounted at now.
/// Why:
/// A bare mount point is an ordinary folder,
/// so the question about a missing path cannot answer for the build base it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fileSystemNotMountedAt } from './lean_mounts/absence.ts'
/// ```
use self::absence::file_system_not_mounted_at;
/// Imports the points of the mount table that are automount triggers nothing is mounted over.
/// Why:
/// The mount table's reading is the one that carries them,
/// and the same reading of its text is what tells them from a trigger a file system was mounted over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AutomountPointsNothingIsMountedOver } from './lean_mounts/an_automount_point_nothing_is_mounted_over.ts'
/// ```
use self::an_automount_point_nothing_is_mounted_over::AutomountPointsNothingIsMountedOver;
/// Imports the two answers those files give,
/// and re-exports what a caller outside this module hands in.
/// Why:
/// A table built from three readings is the one thing a test constructs,
/// so the kind of a reading is part of this module's own surface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type DeclaredMounts = { kind: 'names'; names: string[] } | { kind: 'not-read'; why: string };
/// ```
pub use self::declared_and_mounted::DeclaredMounts;
/// Imports the reading of each of the two files.
/// Why:
/// `MountTable::real` is the one caller,
/// and the tests read the same two files through the same functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { declaredMounts, mountedMountPoints } from './declared_and_mounted.ts'
/// ```
use self::declared_and_mounted::{
    declared_mounts,
    mounted_mount_points,
};
/// Imports the kernel's answer about one folder,
/// and the question that asks it.
/// Why:
/// The removal asks the kernel once more about the folders its reason rests on,
/// as the last act before it renames the tree into the trash (issue 6856).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MountedNow, isAFileSystemMountedThereNow } from './lean_mounts/is_a_file_system_mounted_there_now.ts'
/// ```
use self::is_a_file_system_mounted_there_now::{
    MountedNow,
    is_a_file_system_mounted_there_now,
};
/// Imports the prepared mount points of one reading,
/// which is what the question about the folders a removal rests on looks a folder up in.
/// Why:
/// The folders above a path are asked about without scanning the reading's lines for each of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Spellings } from './lean_mounts/one_folder_in_two_spellings.ts'
/// ```
use self::one_folder_in_two_spellings::Spellings;
/// Imports the list of folders at or above a path under both its spellings,
/// which is every folder the rule asks a reading about before it answers that a path is gone.
/// Why:
/// The folders a removal's reason rests on are the mount points among exactly those folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ancestorsUnderEverySpelling } from './lean_mounts/one_folder_in_two_spellings.ts'
/// ```
use self::one_folder_in_two_spellings::ancestors_under_every_spelling;
/// What:
/// `pub use self::remembered_mount_points::MOUNT_RECORD_FILE_NAME;` is the record's own name inside the state directory,
/// offered to the one place that has to know every name a pass stages a record under.
/// Why:
/// `lean_progress::remove_the_staging_files_of_processes_that_are_gone` reads a staging name by the record it is for,
/// and this record's name is one of the four.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { MOUNT_RECORD_FILE_NAME } from './lean_mounts/remembered_mount_points.ts'
/// ```
pub use self::remembered_mount_points::MOUNT_RECORD_FILE_NAME;
/// Imports the fact that leaves an absence open,
/// which is the walk's answer about a folder.
/// Why:
/// It is re-exported with the three answers because a caller reads the two together,
/// and it lives in the walk's file because that is the file that decides it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { WhyNotConfirmed } from './lean_mounts/the_walk_over_the_folders_above_a_path.ts'
/// ```
pub use self::the_walk_over_the_folders_above_a_path::WhyNotConfirmed;
/// Imports where a bind mount of one of the mount table's mount points leads.
/// Why:
/// The mount table's reading is the one that carries it,
/// and the two questions that build a reading here are the two that read that table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WhereTheBindsLead } from './lean_mounts/where_a_bind_mount_leads.ts'
/// ```
use self::where_a_bind_mount_leads::{
    MountLine,
    WhereTheBindsLead,
    mount_table_lines,
    where_the_binds_lead,
};
/// What:
/// `use rustix::fs::{Mode, OFlags};` imports the flags a folder is opened with,
/// and the empty mode a descriptor that opens nothing needs.
/// Why:
/// The hold is one `open` of one folder with `O_PATH`,
/// which is the only descriptor a folder this account may not read answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mode, OFlags } from 'rustix/fs'
/// ```
use rustix::fs::{
    Mode,
    OFlags,
};
/// What:
/// `use rustix::io::Errno;` imports the operating system's error codes,
/// which the run below offers to `result::Result`'s `let Ok(_) else` and nothing else reads.
/// Why:
/// One of them (`ENOENT`) is the kernel's own answer that the folder is not there,
/// which is a folder no file system is mounted at,
/// and every other one is a question this file could not answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Errno } from 'rustix/io'
/// ```
use rustix::io::Errno;
/// What:
/// `use std::os::fd::OwnedFd;` imports the descriptor type that closes its file when it drops.
/// Why:
/// The hold ends where its list is dropped,
/// which is the rename the removal makes,
/// and an owned descriptor is what makes that the end without a close call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnedFd = number
/// ```
use std::os::fd::OwnedFd;

/// What:
/// `pub struct MountTable` is the file systems this process sees mounted,
/// what a register says is declared there,
/// and the mount points an earlier pass of this tool saw,
/// read once.
/// Why:
/// The three readings are the only evidence a pass has about whether something is missing above a path,
/// and they are read together because one question needs all three:
/// the table says a folder is a mount point now,
/// the register says a folder was meant to be one,
/// and the record says one was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MountTable = { mounted: DeclaredMounts; declared: DeclaredMounts; remembered: DeclaredMounts };
/// ```
#[derive(Clone, Debug)]
pub struct MountTable {
    /// The mount points of every file system mounted in this process's namespace,
    /// as the mount table spells them,
    /// or the reason the table could not be read,
    /// and the lookups those mount points answer.
    mounted: Reading,
    /// The mount points a register declares,
    /// or the reason it could not be read,
    /// and the lookups those mount points answer.
    declared: Reading,
    /// The mount points a pass of this tool saw a file system mounted at,
    /// or the reason the record could not be read,
    /// and the lookups those mount points answer.
    remembered: Reading,
}

/// What:
/// `impl MountTable` reads the three files and answers the one question a pass asks of them.
/// Why:
/// The reading and the rule are here,
/// so a test can hand in the answers a host without a writable `/etc/fstab` or a mount namespace cannot build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const real = (): MountTable => ({ mounted: readMounted('/proc/self/mountinfo'), declared: readDeclared('/etc/fstab'), remembered: readRecord(stateDirectory()) });
/// ```
impl MountTable {
    /// What:
    /// `pub fn real() -> MountTable` reads this process's mount table,
    /// the register at `/etc/fstab`,
    /// and this tool's record of the mount points it has seen.
    /// Why:
    /// The mount table is the one file that says what is mounted,
    /// and it never says what is missing;
    /// `/etc/fstab` is the register a boot of this kind of machine reads,
    /// and a mount point it names and the table does not is a file system that is not mounted;
    /// the record is the only witness a file system that no register names leaves.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const real = (): MountTable => ...;
    /// ```
    pub fn real() -> MountTable {
        // What: `mounted`, `leads` and `automounts` are one reading of this process's mount table: the folders it names, where its bind
        // mounts lead, and which of its points are triggers nothing is mounted over.
        // Why: the file is read once and its three answers are taken together, so the folders the rule asks the record about and the
        // points it calls triggers are the ones the same reading named.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [mounted, leads, automounts] = readMounted()
        // ```
        let (mounted, leads, automounts): (
            DeclaredMounts,
            WhereTheBindsLead,
            AutomountPointsNothingIsMountedOver,
        ) = read_mounted();
        return MountTable {
            mounted: Reading::of_the_mount_table(mounted, leads, automounts),
            declared: Reading::of(read_declared()),
            remembered: Reading::of(read_remembered()),
        };
    }

    /// What:
    /// `pub fn from_the_text_of_the_mount_table(text: &str, declared: DeclaredMounts, remembered: DeclaredMounts) -> MountTable`
    /// is the table whose mount table is this text.
    /// Why:
    /// The mount table's own text is the only way to write a bind mount without mounting one,
    /// because the folder inside its file system that a mount shows is a field of its line,
    /// and a control that handed in mount points alone could not build the state issue 6843 names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const fromTheTextOfTheMountTable = (text: string, declared: DeclaredMounts, remembered: DeclaredMounts): MountTable => { const lines = mountTableLines(text); return { mounted: ofTheMountTable(mountedMountPoints(text), whereTheBindsLead(lines), automountPointsNothingIsMountedOver(lines)), declared: of(declared), remembered: of(remembered) }; };
    /// ```
    pub fn from_the_text_of_the_mount_table(
        text: &str,
        declared: DeclaredMounts,
        remembered: DeclaredMounts,
    ) -> MountTable {
        // What: `lines` is the table's every line, read once for the two questions that are asked of a line rather than of a mount point.
        // Why: the folders a bind mount leads into and the points that are triggers nothing is mounted over are two answers of the same
        // lines, and a control hands in the text that writes both.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lines = mountTableLines(text)
        // ```
        let lines: Vec<MountLine> = mount_table_lines(text);
        return MountTable {
            mounted: Reading::of_the_mount_table(
                mounted_mount_points(text),
                where_the_binds_lead(&lines),
                AutomountPointsNothingIsMountedOver::of(&lines),
            ),
            declared: Reading::of(declared),
            remembered: Reading::of(remembered),
        };
    }

    /// What:
    /// `pub fn from_parts(mounted: DeclaredMounts, declared: DeclaredMounts, remembered: DeclaredMounts) -> MountTable` is the
    /// table three readings give.
    /// Why:
    /// It is the one constructor a test uses,
    /// so a host without a writable register and a mount namespace of its own can build every state of this rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const fromParts = (mounted: DeclaredMounts, declared: DeclaredMounts, remembered: DeclaredMounts): MountTable => ({ mounted, declared, remembered });
    /// ```
    pub fn from_parts(
        mounted: DeclaredMounts,
        declared: DeclaredMounts,
        remembered: DeclaredMounts,
    ) -> MountTable {
        return MountTable {
            mounted: Reading::of(mounted),
            declared: Reading::of(declared),
            remembered: Reading::of(remembered),
        };
    }

    /// What:
    /// `pub fn absence_of(&self, path: &Path) -> Absence` is this table's answer about one path.
    /// Why:
    /// The rule is one rule with three answers,
    /// and every caller that removes reads this one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const absenceOf = (t: MountTable, path: string): Absence => absenceOfThePath(t.mounted, t.declared, t.remembered, path);
    /// ```
    pub fn absence_of(
        &self,
        path: &Path,
    ) -> Absence {
        return absence_of_the_path(&self.mounted, &self.declared, &self.remembered, path);
    }

    /// What:
    /// `pub fn absent_file_system_at(&self, folder: &Path) -> Option<Absence>` is whether the folder itself,
    /// or a folder above it,
    /// is a mount point a register or a pass names
    /// and no file system is mounted at now.
    /// Why:
    /// The rule answers about a path that is missing,
    /// and a bare mount point is a folder that is there:
    /// the build base whose dataset is away is an ordinary folder that holds whatever a build wrote into it while it was away,
    /// and a pass that asked only whether an entry is there retired the nightly a ledger on that dataset pinned
    /// (Medium 1 of the second-pass read of `0.1.5-alpha.27`).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const absentFileSystemAt = (t: MountTable, folder: string): Absence | undefined => fileSystemNotMountedAt(t.mounted, t.declared, t.remembered, folder);
    /// ```
    pub fn absent_file_system_at(
        &self,
        folder: &Path,
    ) -> Option<Absence> {
        return file_system_not_mounted_at(&self.mounted, &self.declared, &self.remembered, folder);
    }

    /// What:
    /// `pub fn mount_points_an_absence_rests_on(&self, path: &Path) -> Vec<PathBuf>` is every folder at or above this path,
    /// under both the spelling the path has and the one its links lead to,
    /// that this table's mount reading names as a mount point.
    /// Why:
    /// The rule answers that a missing path is gone only when every such folder has a file system mounted at it now,
    /// so those folders are what the answer stands on,
    /// and a removal that rests on the answer hands them to its last look before the rename (issue 6856).
    /// The reading answers this without asking the kernel:
    /// what the rule asked the kernel about is asked once more at the removal's own moment,
    /// which is the moment that matters.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const mountPointsAnAbsenceRestsOn = (t: MountTable, path: string): string[] => { const points: string[] = []; for (const above of ancestorsUnderEverySpelling(path)) { const named = t.mounted.spellings().namedPoint(above); if (named !== undefined && !points.includes(named)) points.push(named); } return points; };
    /// ```
    pub fn mount_points_an_absence_rests_on(
        &self,
        path: &Path,
    ) -> Vec<PathBuf> {
        // What: `names` is the mount points of this pass's mount reading, prepared once, so the walk below is a lookup a folder.
        // Why: a path has several folders above it under two spellings, and scanning the table's lines for each of them is the work
        // the alpha.30 round removed from this reader.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const names = t.mounted.spellings()
        // ```
        let names: &Spellings = self.mounted.spellings();
        // What: `points` is the folders the reading names, each at most once, in the order the walk met them.
        // Why: a mount point asked about once is one `statx` at the removal's last look rather than one a spelling of the path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const points: string[] = []
        // ```
        let mut points: Vec<PathBuf> = Vec::new();
        for above in ancestors_under_every_spelling(path) {
            // What: `named` is the mount table's own line that names this folder, and `None` when no line names it.
            // Why: only a folder the table names can be a mount point the rule passed over, and the line's own spelling is what a
            // person is told to mount.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const named = names.namedPoint(above)
            // ```
            let named: Option<&Path> = names.named_point(&above);
            let Some(point) = named else {
                continue;
            };
            if points.iter().any(|named_already| {
                return named_already.as_path() == point;
            }) {
                continue;
            }
            points.push(point.to_path_buf());
        }
        return points;
    }

    /// What:
    /// `pub fn reading_notes(&self) -> Vec<String>` is one line per reading this pass could not make,
    /// saying what that costs the pass,
    /// and what a person can do about it.
    /// Why:
    /// A file that could not be read is a silence,
    /// and a silence reads as though the pass had looked:
    /// an unreadable register hid every file system a boot mounts,
    /// and one line says which file it was and what the pass did without it.
    /// What a person can do differs with the file:
    /// the mount table and the register are the machine's and this tool never writes them,
    /// so one clause says to read them again where they can be read,
    /// while the record is this tool's own and is refused for what is at its name,
    /// so the reason the record's reader answered carries the remedy of the kind it met and the line adds none
    /// (issue 6866).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const readingNotes = (t: MountTable): string[] => { const notes = []; for (const [what, reading, cost] of [['mount table', t.mounted, 'so no absence ...'], ['mount register', t.declared, 'so no line names ...']]) if (reading.kind === 'not-read') notes.push(`${what}: ${reading.why}, ${cost}: run the pass again where that file can be read`); if (t.remembered.kind === 'not-read') notes.push(`mount record: ${t.remembered.why}, so no folder ...`); return notes; };
    /// ```
    pub fn reading_notes(&self) -> Vec<String> {
        let mut notes: Vec<String> = Vec::new();
        // What: the mount table and the register are the two readings a pass can answer only by reading the same file again in
        // a place where it can be read.
        // Why: both are the machine's files and this tool never writes either,
        // so a table that is not there, a register this user may not read and a read that failed for a moment are all answered
        // by a later pass in the same way: by reading them.
        for (what, reading, cost) in [
            (
                "mount table",
                self.mounted.reading(),
                "so no absence is read as gone, and nothing is removed or retired on one",
            ),
            (
                "mount register",
                self.declared.reading(),
                "so no line names a file system a register declares and no file system is mounted at",
            ),
        ] {
            if let DeclaredMounts::NotRead(why) = reading {
                notes.push(format!(
                    "{what}: {why}, {cost}: run the pass again where that file can be read"
                ));
            }
        }
        // What: the record's line is the reason its reader answered and the cost of the pass going on without it, and no clause
        // after them.
        // Why: the reason names the kind of state the reader met and what a person does about that kind,
        // and the kinds are not one: a link, a folder, a pipe, a device, a mode and a text that is not text are refused for what
        // they are and for ever, while a read that failed for a moment is read again by the next pass, so one clause about
        // reading the file again would be false of the first five.
        if let DeclaredMounts::NotRead(why) = self.remembered.reading() {
            notes.push(format!(
                "mount record: {why}, so no folder is read as one a file system was mounted at, and every absence the record could have qualified is kept open: nothing is removed or retired on one"
            ));
        }
        return notes;
    }
}

/// The file that lists every file system mounted in this process's namespace.
const MOUNT_TABLE: &str = "/proc/self/mountinfo";
/// The register a machine of this kind mounts what it boots from,
/// and a mount point it names that the table does not is a file system that is not mounted.
const REGISTER: &str = "/etc/fstab";

/// What:
/// `fn mount_table_text() -> Result<String, DeclaredMounts>` is this process's mount table as the text the kernel wrote,
/// or the reading that says it could not be read.
/// Why:
/// Two callers read the file and only one of them needs where the binds lead,
/// so the file is opened once here and each caller takes the answers it asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mountTableText = (): string | { kind: 'not-read'; why: string } => { try { return readFileSync(MOUNT_TABLE, 'utf8') } catch (error) { return { kind: 'not-read', why: `${MOUNT_TABLE}: ${error}` } } }
/// ```
fn mount_table_text() -> Result<String, DeclaredMounts> {
    return match std::fs::read_to_string(MOUNT_TABLE) {
        // What: the file's text, which both callers read their own answers out of.
        // Why: one open of the table serves the mount points and the folders the binds lead to.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Ok(text) => text
        // ```
        Ok(text) => Ok(text),
        // What: `DeclaredMounts::NotRead` carries the reason and the file's own name.
        // Why: a table that could not be read names no folder and leads nowhere, and the reason is the line a person reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Err(error) => { kind: 'not-read', why: `${MOUNT_TABLE}: ${error}` }
        // ```
        Err(error) => Err(DeclaredMounts::NotRead(format!("{MOUNT_TABLE}: {error}"))),
    };
}

/// What:
/// `fn read_mounted() -> (DeclaredMounts, WhereTheBindsLead, AutomountPointsNothingIsMountedOver)` is this process's mount table:
/// the mount points it names,
/// or the reason it could not be read,
/// where the bind mounts among them lead,
/// and which of those points are triggers nothing is mounted over.
/// Why:
/// The table every question is asked of needs all three answers,
/// and it needs them taken from one reading of one text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readMounted = (): [DeclaredMounts, WhereTheBindsLead, AutomountPointsNothingIsMountedOver] => { const text = mountTableText(); if (typeof text !== 'string') return [text, none(), none()]; const lines = mountTableLines(text); return [mountedMountPoints(text), whereTheBindsLead(lines), automountPointsNothingIsMountedOver(lines)]; };
/// ```
fn read_mounted() -> (
    DeclaredMounts,
    WhereTheBindsLead,
    AutomountPointsNothingIsMountedOver,
) {
    return match mount_table_text() {
        // What: the file's text is read once and asked three questions: which folders it names, where each mount of a subtree leads, and
        // which points are triggers nothing is mounted over.
        // Why: the three are different questions about the same lines, and each reader keeps the lines it can read and skips the rest
        // the same way.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Ok: (text) => { const lines = mountTableLines(text); return [mountedMountPoints(text), whereTheBindsLead(lines), automountPointsNothingIsMountedOver(lines)] }
        // ```
        Ok(text) => {
            // What: `lines` is the table's lines, read once for the two questions asked of a line.
            // Why: a mount point is one field of a line, so the reader that answers the folders leads and automount points is the
            // reader of the lines rather than of the fields.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const lines = mountTableLines(text)
            // ```
            let lines: Vec<MountLine> = mount_table_lines(&text);
            return (
                mounted_mount_points(&text),
                where_the_binds_lead(&lines),
                AutomountPointsNothingIsMountedOver::of(&lines),
            );
        }
        // What: a table that could not be read names no folder, leads nowhere and calls no point a trigger, and the reason is the line a
        // person reads.
        // Why: the rule answers every absence under a table it could not read with that reason, and no folder of it may be
        // matched with the record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Err: (unread) => [unread, none(), none()]
        // ```
        Err(unread) => (
            unread,
            WhereTheBindsLead::none(),
            AutomountPointsNothingIsMountedOver::none(),
        ),
    };
}

/// What:
/// `fn read_declared() -> DeclaredMounts` is what the register at `/etc/fstab` names,
/// or the reason it could not be read.
/// Why:
/// A register that could not be read is a silence,
/// and a pass that read it as a register naming nothing would report a mount as confirmed absent on no evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readDeclared = (): DeclaredMounts => { try { return declaredMounts(readFileSync(REGISTER, 'utf8')); } catch (error) { return { kind: 'not-read', why: `${REGISTER}: ${error}` }; } };
/// ```
fn read_declared() -> DeclaredMounts {
    return match std::fs::read_to_string(REGISTER) {
        Ok(text) => declared_mounts(&text),
        Err(error) => DeclaredMounts::NotRead(format!("{REGISTER}: {error}")),
    };
}

/// What:
/// `fn read_remembered() -> DeclaredMounts` is the mount points an earlier pass of this tool saw a file system mounted at,
/// or the reason the record could not be read.
/// Why:
/// The record is one line a mount point,
/// and a record that is not there is a first pass that saw nothing rather than a file this pass failed to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readRemembered = (): DeclaredMounts => { const record = readApart(stateDirectory()); return record.unread === undefined ? { kind: 'names', names: [...record.points] } : { kind: 'not-read', why: record.unread }; };
/// ```
fn read_remembered() -> DeclaredMounts {
    // What: `record` is every mount point the record names.
    // Why: the rule asks only whether a folder is named, and nothing here weighs a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = readApart(stateDirectory())
    // ```
    let record: remembered_mount_points::Record =
        remembered_mount_points::read_apart(crate::lean_progress::state_directory().as_deref());
    return match record.unread {
        Some(why) => DeclaredMounts::NotRead(why),
        None => DeclaredMounts::Names(record.points.into_iter().collect()),
    };
}

/// What:
/// `static TABLE: OnceLock<MountTable>` is the one table this process reads.
/// Why:
/// A pass asks about thousands of paths,
/// so the three files are read once.
/// The file systems the table names can change while the pass runs,
/// and the rule asks the kernel again about a folder before it answers that what is missing below it is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let table: MountTable | undefined
/// ```
static TABLE: OnceLock<MountTable> = OnceLock::new();

/// What:
/// `pub fn table() -> &'static MountTable` is the mount table every absence in this process is read with.
/// Why:
/// Reading the three files once is the difference between a pass that stays cheap and one that does not,
/// and one place holds the reading so no caller reads its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = (): MountTable => (table ??= real());
/// ```
pub fn table() -> &'static MountTable {
    return TABLE.get_or_init(MountTable::real);
}

/// What:
/// `pub fn absence_of(path: &Path) -> Absence` is this process's answer about one path.
/// Why:
/// It is the reading a pass asks of the file system around a path,
/// and it is named for what it answers rather than for what it reads,
/// so a caller reads as "may this be removed".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const absenceOf = (path: string): Absence => table().absenceOf(path);
/// ```
pub fn absence_of(path: &Path) -> Absence {
    return table().absence_of(path);
}

/// What:
/// `pub fn absent_file_system_at(folder: &Path) -> Option<Absence>` is whether the folder itself,
/// or a folder above it,
/// is a mount point a register or a pass names
/// and no file system is mounted at now.
/// Why:
/// The build base,
/// a checkout,
/// a workspace and a cache folder are all folders that are there,
/// and whether their file system is mounted is a question this rule answers about a path only when that path is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const absentFileSystemAt = (folder: string): Absence | undefined => table().absentFileSystemAt(folder);
/// ```
pub fn absent_file_system_at(folder: &Path) -> Option<Absence> {
    return table().absent_file_system_at(folder);
}

/// What:
/// `pub fn confirmed_gone(path: &Path) -> bool` says whether a path's absence is one a removal may rest on.
/// Why:
/// Most callers ask only this,
/// and the two answers that are not absence both keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const confirmedGone = (path: string): boolean => absenceOf(path).kind === 'gone';
/// ```
pub fn confirmed_gone(path: &Path) -> bool {
    return matches!(absence_of(path), Absence::Gone);
}

/// What:
/// `pub fn mount_points_an_absence_rests_on(path: &Path) -> Vec<PathBuf>` is every folder at or above this path,
/// under the spelling the path was given and under the one its links lead to,
/// that the mount table of this pass names as a mount point.
/// Why:
/// An absence no register and no record leaves open is `Gone` only because every one of those folders has a file system
/// mounted at it,
/// so this list is exactly what that answer stands on,
/// and a removal that rests on the answer asks the kernel about each of them once more just before it renames
/// (issue 6856).
/// The list is read from the table and asks the kernel nothing:
/// the question is the removal's own,
/// asked at the one moment it is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mountPointsAnAbsenceRestsOn = (path: string): string[] => table().mountPointsAnAbsenceRestsOn(path);
/// ```
pub fn mount_points_an_absence_rests_on(path: &Path) -> Vec<PathBuf> {
    return table().mount_points_an_absence_rests_on(path);
}

/// What:
/// `pub fn the_mount_point_whose_file_system_left(folders: &[PathBuf]) -> Option<PathBuf>` is the first of these folders the
/// kernel says no file system is mounted at now,
/// and `None` when a file system is mounted at every one of them or the kernel could not be asked about one.
/// Why:
/// It is the last look a removal takes before it renames the tree into the trash,
/// and it is the only look that lies after every step of the removal's protocol,
/// so a file system that left since the rule's question keeps the tree here (issue 6856).
/// A kernel that cannot be asked leaves the reading standing,
/// as it does in the rule,
/// so an old kernel is the state before this look rather than a keep of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theMountPointWhoseFileSystemLeft = (folders: string[]): string | undefined => { for (const folder of folders) if (isAFileSystemMountedThereNow(folder) === 'not-mounted') return folder; return undefined; };
/// ```
pub fn the_mount_point_whose_file_system_left(folders: &[PathBuf]) -> Option<PathBuf> {
    for folder in folders {
        if is_a_file_system_mounted_there_now(folder) != MountedNow::NotMounted {
            continue;
        }
        return Some(folder.to_path_buf());
    }
    return None;
}

/// What:
/// `pub fn hold_the_mounts_at(folders: &[PathBuf]) -> Vec<OwnedFd>` opens one descriptor on each of these folders and answers the
/// descriptors it got,
/// so that an ordinary unmount of those file systems is refused while they are held.
/// Why:
/// It is the second half of what closes the window between the rule's question and the rename (issue 6856):
/// the removal asks the kernel again as its last act,
/// and a file system cannot be detached the ordinary way for as long as a descriptor on it is open,
/// which was measured on a rented machine
/// (`doc/the-file-system-that-leaves-between-the-last-look-and-the-rename-2026-12-01.md`,
/// step 2):
/// `umount(2)` answers `EBUSY` for a descriptor on the mount point and for one on a folder inside it,
/// and a lazy unmount (`MNT_DETACH`) detaches at once whatever is held.
/// The descriptor is opened `O_PATH`,
/// so a folder this account may not read is held too and no permission decides whether a file system is held.
/// A folder this call cannot open answers no descriptor rather than a refusal:
/// the look the removal takes just before its rename still decides,
/// and a keep on a folder that could not be opened would keep trees for a permission state that says nothing about a mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdTheMountsAt = (folders: string[]): number[] => folders.map((folder) => { try { return open(folder, O_PATH | O_DIRECTORY) } catch { return undefined } }).filter((fd) => fd !== undefined);
/// ```
pub fn hold_the_mounts_at(folders: &[PathBuf]) -> Vec<OwnedFd> {
    // What: `held` is one descriptor for each folder that could be opened.
    // Why: the descriptors keep their file systems from being detached the ordinary way until they are dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held: number[] = []
    // ```
    let mut held: Vec<OwnedFd> = Vec::with_capacity(folders.len());
    for folder in folders {
        // What: `opened` is the descriptor, and a folder that cannot be opened answers none.
        // Why: `O_PATH` needs no permission on the folder itself, and every other refusal is a state the removal's last look decides.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const opened = tryOpen(folder, O_PATH | O_DIRECTORY | O_CLOEXEC)
        // ```
        let opened: Result<OwnedFd, Errno> = rustix::fs::open(
            folder,
            OFlags::PATH | OFlags::DIRECTORY | OFlags::CLOEXEC,
            Mode::empty(),
        );
        let Ok(descriptor) = opened else {
            continue;
        };
        held.push(descriptor);
    }
    return held;
}

/// What:
/// `pub fn reading_notes() -> Vec<String>` is one line per file the mount table of this process could not read.
/// Why:
/// The pass prints them before any mechanism asks about a path,
/// so a pass that keeps everything because it could not read the mount table says which file it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readingNotes = (): string[] => table().readingNotes();
/// ```
pub fn reading_notes() -> Vec<String> {
    return table().reading_notes();
}

/// What:
/// `pub fn remember_what_is_mounted(state: Option<&Path>) -> Vec<String>` adds the mount points mounted now to this tool's
/// record of the mount points it has seen,
/// and answers the lines a person needs when that could not be done.
/// Why:
/// A pass that reads the mount table is the one chance to keep a mount point for the pass that runs while that file system
/// is away,
/// and a file system that no register names is known no other way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rememberWhatIsMounted = (state: string | undefined): string[] => { if (state === undefined) return ['mount record: neither XDG_STATE_HOME nor HOME names a state directory, so the mount points this pass saw are not kept ...']; const mounted = readMounted(); if (mounted.kind !== 'names') return [`mount table: ${mounted.why}, so the mount points this pass saw were not kept`]; return remember(state, mounted.names); };
/// ```
pub fn remember_what_is_mounted(state: Option<&Path>) -> Vec<String> {
    return remember_for_pass(state, true);
}

/// A real maintenance pass may retire an exact,
/// completed clone.
/// A dry run reports confirmed candidates and can record a live observation.
/// It keeps every protected path.
pub(crate) fn remember_for_pass(
    state: Option<&Path>,
    dry_run: bool,
) -> Vec<String> {
    // What: a pass with no state directory says in one line that the record cannot exist, and what that costs the mount rule.
    // Why: the line the pass prints about its progress names a starting position, and says nothing about a file system that is not mounted:
    // a person reading it cannot tell that an absence under a mount point no register names is read as gone
    // (Low 1 of the second-pass read of `0.1.5-alpha.27`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (state === undefined) return ['mount record: neither XDG_STATE_HOME nor HOME names a state directory, so the mount points this pass saw are not kept, and a file system unmounted from now on is a folder this tool will not know'];
    // ```
    let Some(directory) = state else {
        return vec![String::from(
            "mount record: neither XDG_STATE_HOME nor HOME names a state directory, so the mount points this pass saw are not kept, and a file system unmounted from now on is a folder this tool will not know",
        )];
    };
    // What: `mounted` is the mount points the table names, read without working out where the bind mounts among them lead.
    // Why: this pass keeps the folders and asks nothing about where a bind leads, so the comparison of every line with every
    // other is an answer it would throw away (L-5 of the second-pass read of `0.1.5-alpha.31`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mounted: DeclaredMounts = readMountedPoints()
    // ```
    let table = mount_table_text();
    let mounted = match &table {
        Ok(text) => mounted_mount_points(text),
        Err(why) => why.clone(),
    };
    return match &mounted {
        // What: compare recorded observations with the current mounts before remembering additions.
        // Why: an ordinary missing path stays protected. Only a proved Git retirement can remove a line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // DeclaredMounts::Names(points) => remember(directory, points),
        // ```
        DeclaredMounts::Names(points) => remembered_mount_points::remember_for_run(
            directory,
            points,
            table.as_deref().unwrap_or_default(),
            dry_run,
            // What: `&Computer { .. }` builds the pair of questions and lends it; `|| ...` is a closure, TypeScript's arrow function.
            // Why: these are the real questions, which a test replaces with stand-ins.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // { declared: () => askThisComputer(readDeclared()), mountedNow }
            // ```
            &forgetting_a_mount_point::Computer {
                declared: &what_is_declared,
                mounted_now: &is_mounted_at_this_moment,
            },
        ),
        DeclaredMounts::NotRead(why) => vec![format!(
            "mount table: {why}, so the mount points this pass saw were not kept, and a file system unmounted from now on is a folder this tool will not know"
        )],
    };
}

/// What:
///     `fn what_is_declared` asks the computer what it declares;
///     `match` turns the register's reading into a list or the reason there is none.
/// Why:
///     The rule that forgets a mount point asks it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whatIsDeclared = () => askThisComputer(readDeclared());
/// ```
fn what_is_declared() -> what_the_computer_declares::Answer {
    return what_the_computer_declares::ask_this_computer(match read_declared() {
        DeclaredMounts::Names(rows) => Ok(rows),
        DeclaredMounts::NotRead(why) => Err(why),
    });
}

/// What:
///     `fn is_mounted_at_this_moment` says whether a file system is mounted at this folder now.
/// Why:
///     A folder that is not there holds no mount,
///     whatever the kernel's lookup answers for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isMountedAtThisMoment = (folder: string) => exists(folder) && isMountPoint(folder);
/// ```
fn is_mounted_at_this_moment(folder: &Path) -> bool {
    // `symlink_metadata` looks without following a link.
    return std::fs::symlink_metadata(folder).is_ok()
        && is_a_file_system_mounted_there_now(folder) == MountedNow::Mounted;
}

/// What:
/// `pub fn install(found: MountTable)` makes `found` the table this process reads,
/// for a test that builds a state a host cannot.
/// Why:
/// A test cannot write `/etc/fstab` and cannot mount anything,
/// and this crate already hands a control its own answer through `crate::failpoints`:
/// the tests run one per process under nextest,
/// so one table per process is one table per test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const install = (found: MountTable): void => { if (!table().set(found)) throw new Error('the mount table of this process is already read'); };
/// ```
#[cfg(test)]
pub fn install(found: MountTable) {
    assert!(
        TABLE.set(found).is_ok(),
        "the mount table of this process is already read, and a test cannot replace it"
    );
}

/// The tests of the rule and of the three files it reads.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_mounts_tests.rs"]
mod lean_mounts_tests;
