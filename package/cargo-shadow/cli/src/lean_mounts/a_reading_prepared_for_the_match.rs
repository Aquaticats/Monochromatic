//! What:
//! One reading of mount points,
//! and the lookups its own lines answer.
//! Why:
//! The three readings of a pass are read once,
//! and each of them is asked about the folders above every path,
//! so the lines of each are prepared once when the reading is read rather than scanned once per question.
//! That scan is what the second-pass read of `0.1.5-alpha.29` found and nobody had measured
//! (M-4 of `doc/second-pass-read-of-0.1.5-alpha.29-of-2026-12-01.md`):
//! 43 µs a question at the record this account holds and 1.55 ms at a record of 4,000
//! (`doc/the-cost-of-the-mount-match-measured-2026-12-01.md`).
//! The reading and the lookups travel together,
//! so a caller cannot hand in a reading and the prepared copy of a different one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Reading = { reading: DeclaredMounts; spellings: Spellings }
//! export const readingOf = (reading: DeclaredMounts): Reading
//! export const readingOfReading = (r: Reading): DeclaredMounts
//! export const spellingsOfReading = (r: Reading): Spellings
//! ```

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
/// `pub(super) struct Reading` is one reading of mount points,
/// with the lookups its lines answer built once.
/// Why:
/// The rule asks three readings about every folder above every path,
/// so the lookups belong to the reading rather than to each question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reading = { reading: DeclaredMounts; spellings: Spellings }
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
/// const of = (reading: DeclaredMounts): Reading => ({ reading, spellings: reading.kind === 'names' ? spellingsOf(reading.names) : NONE });
/// ```
impl Reading {
    /// What:
    /// `pub(super) fn of(reading: DeclaredMounts) -> Reading` is one reading with the lookups its lines answer.
    /// Why:
    /// A reading that names mount points is prepared,
    /// and a file that could not be read names no folder,
    /// so its lookups are the empty set rather than a question that has to be unwrapped at every ask.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const of = (reading: DeclaredMounts): Reading => ({ reading, spellings: reading.kind === 'names' ? spellingsOf(reading.names) : NONE });
    /// ```
    pub(super) fn of(reading: DeclaredMounts) -> Reading {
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
}
