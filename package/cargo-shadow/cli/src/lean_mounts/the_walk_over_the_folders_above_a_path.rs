//! What:
//! The walk over the folders above a path,
//! asking each of the three readings whether it names one of them.
//! Why:
//! An unmounted file system leaves its mount point as an ordinary folder,
//! so the fact that decides whether a missing path is gone is a mount point at or above it,
//! and a fact only counts when the folder is one the mount table does not name as mounted now.
//! The walk answers with the folder the reading itself spells,
//! because the sentence a person reads names the line they have to find and remove,
//! and it asks a reading about one folder once,
//! because a path whose own folder has gone walks past the same folder twice.
//! It sits in a file of its own because `src/lean_mounts/absence.rs` has no code line left for it
//! (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Readings = { mounted: Reading; declared: Reading; remembered: Reading }
//! export const answersOf = (): Answers
//! export const named = (lookups: Spellings, kept: Map<string, string | undefined>, folder: string): string | undefined
//! export const notMountedAtOrAbove = (readings: Readings, answers: Answers, ancestors: string[]): [string, WhyNotConfirmed] | undefined
//! ```

/// What:
/// `use std::collections::HashMap;` imports the unordered map one path's answers are kept in while its folders are asked about
/// (sibling:
/// `BTreeMap`,
/// sorted,
/// which measured no better here on 2026-12-01,
/// and nothing here is iterated,
/// so there is no order for a hash to lose).
/// Why:
/// A folder above one path is asked about twice or three times by the walk,
/// and a sorted map answers the second ask without resolving the folder again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asked = new Map<string, string | undefined>()
/// ```
use std::collections::HashMap;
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
/// `struct Answers` is what the mount table and the record have already answered about the folders of one path.
/// Why:
/// The walk over a path's folders asks about the same folder more than once when a path has no entry,
/// and every ask of a folder whose bytes match no line of a reading is a resolve of that folder.
/// The answers live for one path and are dropped with it,
/// so nothing a pass learns about one tree is believed about another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answers = { mounted: Map<string, string | undefined>; remembered: Map<string, string | undefined> }
/// ```
pub(super) struct Answers {
    /// The mount table's line for each folder of this path,
    /// and nothing for a folder it does not name.
    pub(super) mounted: HashMap<PathBuf, Option<PathBuf>>,
    /// The record's line for each folder of this path,
    /// and nothing for a folder it does not name.
    pub(super) remembered: HashMap<PathBuf, Option<PathBuf>>,
}

/// What:
/// `impl Answers` prepares one path's answers,
/// which are empty until the walk asks.
/// Why:
/// The answers must not outlive the path they were asked about,
/// so they are made where the path is judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const newAnswers = (): Answers => ({ mounted: new Map(), remembered: new Map() });
/// ```
impl Answers {
    /// What:
    /// `pub(super) fn new() -> Answers` is one path's empty answers.
    /// Why:
    /// A pass judges thousands of paths and each of them starts with nothing known about its folders.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const newAnswers = (): Answers => ({ mounted: new Map(), remembered: new Map() });
    /// ```
    pub(super) fn new() -> Answers {
        return Answers {
            mounted: HashMap::new(),
            remembered: HashMap::new(),
        };
    }
}

/// What:
/// `pub(super) fn is_named(lookups: &Spellings, kept: &mut HashMap<PathBuf, Option<PathBuf>>, folder: &Path) -> Option<PathBuf>`
/// is the line of one reading that names the folder,
/// asked once for each folder of a path.
/// Why:
/// An ancestor of a path whose own folder has gone is walked past twice,
/// and this is the place that remembers the answer instead of resolving the spelling again.
/// The answer is the line's own spelling,
/// because a person's sentence names the folder they have to find and remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNamed = (lookups, kept, folder): string | undefined => { const was = kept.get(folder); if (was !== undefined) return was; const found = lookups.namedPoint(folder); kept.set(folder, found); return found; };
/// ```
pub(super) fn is_named(
    lookups: &Spellings,
    kept: &mut HashMap<PathBuf, Option<PathBuf>>,
    folder: &Path,
) -> Option<PathBuf> {
    if let Some(was) = kept.get(folder) {
        return was.clone();
    }
    // What: `found` is the reading's own line for this folder, under the spelling it wrote or the one the folder resolves to.
    // Why: the sentence a person reads names the folder of the line they have to find and remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = lookups.namedPoint(folder)
    // ```
    let found: Option<&Path> = lookups.named_point(folder);
    // What: `answer` is the line as an owned path, because the caller keeps it past this borrow.
    // Why: the walk's answer travels out of the walk, and a borrowed line would tie it to the reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = found === undefined ? undefined : found
    // ```
    let answer: Option<PathBuf> = found.map(|point| {
        return point.to_path_buf();
    });
    kept.insert(
        folder.to_path_buf(),
        answer.clone(),
    );
    return answer;
}

/// What:
/// `pub(super) fn not_mounted_at_or_above<'a>(readings: &Readings, answers: &mut Answers, ancestors: impl Iterator<Item = &'a Path>) -> Option<(PathBuf, WhyNotConfirmed)>`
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
/// const notMountedAtOrAbove = (readings, answers, ancestors): [string, WhyNotConfirmed] | undefined => { for (const above of ancestors) { if (isNamed(readings.mounted.spellings(), answers.mounted, above) !== undefined) continue; const row = readings.declared.spellings().namedPoint(above); if (row !== undefined) return [row, 'a-register-names-it']; const line = isNamed(readings.remembered.spellings(), answers.remembered, above); if (line !== undefined) return [line, 'a-pass-saw-it-mounted']; } return undefined; };
/// ```
pub(super) fn not_mounted_at_or_above<'a>(
    readings: &Readings,
    answers: &mut Answers,
    ancestors: impl Iterator<Item = &'a Path>,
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
        // What: a folder the mount table names ends this folder's question, because what is missing below a mounted file system is
        // missing; a table that could not be read names nothing, and the caller's own arms decide what that costs.
        // Why: the walk only says which folder a fact names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (isNamed(mountedNames, answers.mounted, above) !== undefined) continue;
        // ```
        if is_named(
            mounted_names,
            &mut answers.mounted,
            above,
        )
        .is_some()
        {
            continue;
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
        // const line = isNamed(rememberedNames, answers.remembered, above)
        // ```
        let line: Option<PathBuf> = is_named(
            remembered_names,
            &mut answers.remembered,
            above,
        );
        if let Some(found) = line {
            return Some((
                found,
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
