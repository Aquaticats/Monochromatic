//! What:
//! One reading of mount points,
//! with the lookups its lines answer built once,
//! and,
//! for the mount table's own reading,
//! the folders its bind mounts lead into
//! and the points that are automount triggers nothing is mounted over.
//! Why:
//! The three readings of a pass are read once,
//! and each of them is asked about the folders above every path,
//! so the lines of each are prepared once when the reading is read rather than scanned once per question.
//! That scan is what the second-pass read of `0.1.5-alpha.29` found and nobody had measured
//! (M-4 of `doc/second-pass-read-of-0.1.5-alpha.29-of-2026-12-01.md`):
//! 43 µs a question at the record this account holds and 1.55 ms at a record of 4,000
//! (`doc/the-cost-of-the-mount-match-measured-2026-12-01.md`).
//! The reading and the lookups travel together,
//! so a caller cannot hand in a reading and the prepared copy of a different one,
//! and the two answers only the kernel's own table gives are asked of it here for the same reason.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Reading = { reading: DeclaredMounts; spellings: Spellings; leads: WhereTheBindsLead; automounts: AutomountPointsNothingIsMountedOver }
//! export const readingOf = (reading: DeclaredMounts): Reading
//! export const readingOfReading = (r: Reading): DeclaredMounts
//! export const spellingsOfReading = (r: Reading): Spellings
//! export const leadsOfReading = (r: Reading): WhereTheBindsLead
//! export const automountsOfReading = (r: Reading): AutomountPointsNothingIsMountedOver
//! ```

/// What:
/// `use super::an_automount_point_nothing_is_mounted_over::AutomountPointsNothingIsMountedOver;` imports the mount points of the table
/// whose own line is an automount trigger that nothing is mounted over.
/// Why:
/// The kernel calls such a point the root of a mount while the daemon that answers for it may be gone,
/// so the reading that names it is the one place that can say an absence below it is no deletion
/// (L-1 of the second-pass read of `0.1.5-alpha.32`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AutomountPointsNothingIsMountedOver } from './an_automount_point_nothing_is_mounted_over.ts'
/// ```
use super::an_automount_point_nothing_is_mounted_over::AutomountPointsNothingIsMountedOver;
/// What:
/// `use super::declared_and_mounted::DeclaredMounts;` imports what one file said:
/// the mount points it names or the reason it could not be read.
/// Why:
/// A reading is that answer together with the lookups its lines answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DeclaredMounts } from './declared_and_mounted.ts'
/// ```
use super::declared_and_mounted::DeclaredMounts;
/// What:
/// `use super::one_folder_in_two_spellings::Spellings;` imports the same mount points prepared as lookups.
/// Why:
/// The question the rule asks is whether a folder is one of a reading's mount points,
/// asked once for every folder above every path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Spellings } from './one_folder_in_two_spellings.ts'
/// ```
use super::one_folder_in_two_spellings::Spellings;
/// What:
/// `use super::where_a_bind_mount_leads::WhereTheBindsLead;` imports where a bind mount of one of this reading's mount points
/// leads,
/// or the answer that none of them is a bind mount.
/// Why:
/// A bind mount is a mount point a file system is mounted at now whose folders come from a file system that may be away,
/// so the reading that names it is the one place that can say where it leads
/// (H-2 of the second-pass read of `0.1.5-alpha.30`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WhereTheBindsLead } from './where_a_bind_mount_leads.ts'
/// ```
use super::where_a_bind_mount_leads::WhereTheBindsLead;

/// What:
/// `pub(super) struct Reading` is one reading of mount points,
/// with the lookups its lines answer built once.
/// Why:
/// The rule asks three readings about every folder above every path,
/// so the lookups belong to the reading rather than to each question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reading = { reading: DeclaredMounts; spellings: Spellings; leads: WhereTheBindsLead; automounts: AutomountPointsNothingIsMountedOver }
/// ```
#[derive(Clone, Debug)]
pub(super) struct Reading {
    /// What one file said:
    /// the mount points it names,
    /// or the reason it could not be read.
    reading: DeclaredMounts,
    /// The same mount points,
    /// prepared so a folder is a lookup rather than a scan of the file's lines.
    spellings: Spellings,
    /// Where the bind mounts among the mount points lead,
    /// which is no folder for the register's rows and for the record's lines:
    /// neither of those files is the kernel's table of what a mount shows.
    leads: WhereTheBindsLead,
    /// The mount points whose own line is an automount trigger that nothing is mounted over,
    /// which is no folder for the register's rows and for the record's lines:
    /// neither of those files is the kernel's table of what a mount is.
    automounts: AutomountPointsNothingIsMountedOver,
}

/// What:
/// `impl Reading` prepares one reading of mount points and answers what it said and what its lookups are.
/// Why:
/// The preparation is the whole of this round's change:
/// it is done once when the reading is read,
/// and no question of the pass pays for it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const of = (reading: DeclaredMounts): Reading => ({ reading, spellings: reading.kind === 'names' ? spellingsOf(reading.names) : NONE, automounts: none() });
/// ```
impl Reading {
    /// What:
    /// `pub(super) fn of(reading: DeclaredMounts) -> Reading` is one reading of a file that names mount points and says nothing else of
    /// them.
    /// Why:
    /// The register of mounts and this tool's own record name folders and no line of the kernel's table,
    /// so neither of them says where a bind mount leads or which folder is an automount trigger.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const of = (reading: DeclaredMounts): Reading => ofTheMountTable(reading, none(), none())
    /// ```
    pub(super) fn of(reading: DeclaredMounts) -> Reading {
        return Reading::of_the_mount_table(
            reading,
            WhereTheBindsLead::none(),
            AutomountPointsNothingIsMountedOver::none(),
        );
    }

    /// What:
    /// `pub(super) fn of_the_mount_table(reading: DeclaredMounts, leads: WhereTheBindsLead, automounts: AutomountPointsNothingIsMountedOver) -> Reading`
    /// is one reading with the lookups its lines answer,
    /// where its bind mounts lead,
    /// and which of its points are automount triggers nothing is mounted over.
    /// Why:
    /// The mount table's own reading is the one that can say a mount point shows a folder of another file system,
    /// and the one that can say a point is a trigger whose daemon answers for the folders below it,
    /// and the rule asks it about the folders above every path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ofTheMountTable = (reading: DeclaredMounts, leads: WhereTheBindsLead, automounts: AutomountPointsNothingIsMountedOver): Reading => ({ reading, spellings: reading.kind === 'names' ? spellingsOf(reading.names) : NONE, leads, automounts });
    /// ```
    pub(super) fn of_the_mount_table(
        reading: DeclaredMounts,
        leads: WhereTheBindsLead,
        automounts: AutomountPointsNothingIsMountedOver,
    ) -> Reading {
        // What: `spellings` is the lines of a reading that was read, and the empty set for one that could not be.
        // Why: the walk asks about the same mount points thousands of times, and an `Option` unwrapped at each ask is state the
        // caller's own arms have already settled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const spellings = reading.kind === 'names' ? spellingsOf(reading.names) : NONE
        // ```
        let spellings: Spellings = match &reading {
            DeclaredMounts::Names(points) => Spellings::of(points),
            DeclaredMounts::NotRead(_why) => Spellings::of(&[]),
        };
        return Reading {
            reading,
            spellings,
            leads,
            automounts,
        };
    }

    /// What:
    /// `pub(super) fn reading(&self) -> &DeclaredMounts` is what the file said.
    /// Why:
    /// The rule's arms decide what a file that could not be read costs the answer,
    /// and the pass says one line about such a file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const reading = (r: Reading): DeclaredMounts => r.reading;
    /// ```
    pub(super) fn reading(&self) -> &DeclaredMounts {
        return &self.reading;
    }

    /// What:
    /// `pub(super) fn spellings(&self) -> &Spellings` is the lookups this reading's lines answer.
    /// Why:
    /// The walk asks every reading about every folder above a path,
    /// and this is the question,
    /// prepared.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const spellings = (r: Reading): Spellings => r.spellings;
    /// ```
    pub(super) fn spellings(&self) -> &Spellings {
        return &self.spellings;
    }

    /// What:
    /// `pub(super) fn automount_points(&self) -> &AutomountPointsNothingIsMountedOver` is which of this reading's mount points are
    /// automount triggers nothing is mounted over.
    /// Why:
    /// The rule asks it about a folder the table names and the kernel says a file system is mounted at now,
    /// because a trigger is a mount of its own and the daemon that answers for the folders below it may be gone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const automountPoints = (r: Reading): AutomountPointsNothingIsMountedOver => r.automounts
    /// ```
    pub(super) fn automount_points(&self) -> &AutomountPointsNothingIsMountedOver {
        return &self.automounts;
    }

    /// What:
    /// `pub(super) fn leads(&self) -> &WhereTheBindsLead` is where the bind mounts among this reading's mount points lead.
    /// Why:
    /// The walk over a path's folders asks it about a mount point the table named and the kernel says a file system is mounted at
    /// now,
    /// because the file system its folders come from may be the one that is away.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const leads = (r: Reading): WhereTheBindsLead => r.leads
    /// ```
    pub(super) fn leads(&self) -> &WhereTheBindsLead {
        return &self.leads;
    }
}
