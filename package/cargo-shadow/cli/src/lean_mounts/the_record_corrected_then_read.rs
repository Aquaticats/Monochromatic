//! What:
//! The one order a run takes with its mount record:
//! correct it,
//! read it,
//! and judge everything by what was read.
//! Why:
//! A run that judged by the record as it found it kept a nightly,
//! a workspace or a folder for a mount point it forgot in that same run (issue 7267).
//! Reading the mounts takes the correction as an argument,
//! and the reading is the only one a run is given,
//! so no part of a run can judge by the older list.
//!
//! The mount table is read once here,
//! so the correction and every judgement of the run see the same lines.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function correctTheRecordAndReadTheMounts(state: string | undefined, dryRun: boolean): [MountTable, string[]]
//! ```

/// Import the set of mount points.
/// What:
///     `BTreeSet` is the standard library's set that keeps its members sorted;
///     `HashSet` is its unsorted sibling.
/// Why:
///     The record's own points are kept in one,
///     so what a dry run sets aside is the same kind of thing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set<string>()`.
/// ```
use std::collections::BTreeSet;
/// Import the borrowed path type.
/// What:
///     `Path` is a borrowed path.
/// Why:
///     The state directory and each folder asked about are only looked at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a `string`.
/// ```
use std::path::Path;
/// Import the owned path type.
/// What:
///     `PathBuf` is a path the holder owns.
/// Why:
///     The set of set-aside points outlives the record it was taken from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a `string`.
/// ```
use std::path::PathBuf;

/// Import the reading of the register.
/// What:
///     A function that reads `/etc/fstab`.
/// Why:
///     The forgetting rule and the reading of the mounts both ask what is declared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readDeclared } from '../lean_mounts.ts'
/// ```
use super::read_declared;
/// Import the question what this computer can mount.
/// What:
///     A module of this package,
///     named here so its function and answer type are reached through it.
/// Why:
///     The forgetting rule keeps a mount point that something declares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as whatTheComputerDeclares from './what_the_computer_declares.ts'
/// ```
use super::what_the_computer_declares;
/// Import the three readings.
/// What:
///     The type every judgement of a path is asked of.
/// Why:
///     This file builds the one a run is given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MountTable } from '../lean_mounts.ts'
/// ```
use super::MountTable;
/// Import one reading of mount points or the reason there is none.
/// What:
///     An enum of two cases.
/// Why:
///     The mount table,
///     the register and the record are each handed over as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DeclaredMounts } from '../lean_mounts.ts'
/// ```
use super::DeclaredMounts;
/// Import the question whether the kernel sees a mount now,
/// with its three answers.
/// What:
///     A function and the enum it answers.
/// Why:
///     The forgetting rule asks it about each recorded point.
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
///     `struct Correction` is what correcting the record answers:
///     `notes`,
///     a growable list (`Vec`) of lines for a person,
///     and `set_aside`,
///     the points the run must judge without although the file still holds them.
///     `pub(super)` lets the files of `lean_mounts` see it.
/// Why:
///     A dry run leaves every line in the file and still has to judge as a real run would.
///     The reader of the mounts takes this value,
///     so it cannot be called before the record is corrected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Correction = { notes: string[]; setAside: Set<string> }
/// ```
pub(super) struct Correction {
    /// The lines the run prints about its record.
    pub(super) notes: Vec<String>,
    /// The points a dry run would take out of the file;
    /// empty for a real run,
    /// which did take them out.
    pub(super) set_aside: BTreeSet<PathBuf>,
}

/// What:
///     `fn only_notes` is a `Correction` that sets nothing aside;
///     `BTreeSet::new()` is the empty set.
/// Why:
///     Every way of not correcting the record says why and leaves it to be judged as it stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const onlyNotes = (notes: string[]): Correction => ({ notes, setAside: new Set() })
/// ```
pub(super) fn only_notes(notes: Vec<String>) -> Correction {
    return Correction {
        notes,
        set_aside: BTreeSet::new(),
    };
}

/// What:
///     `pub(crate) fn correct_the_record_and_read_the_mounts` corrects the record in `state`,
///     reads the mounts with the corrected record,
///     makes that reading the process's one,
///     and answers it with the lines to print.
///     `Option<&Path>` is a borrowed path or nothing;
///     `&'static MountTable` is a loan of a value that lasts as long as the process.
/// Why:
///     A run calls it before it judges its first path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function correctTheRecordAndReadTheMounts(state: string | undefined, dryRun: boolean): [MountTable, string[]]
/// ```
pub(crate) fn correct_the_record_and_read_the_mounts(
    state: Option<&Path>,
    dry_run: bool,
) -> (&'static MountTable, Vec<String>) {
    // What: `text` is the mount table's text, or the reading that says why there is none.
    // Why: it is read once for the correction and for every judgement after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readMountTableText()
    // ```
    let text: Result<String, DeclaredMounts> = super::mount_table_text();
    // `&text` lends it.
    let correction: Correction = correct_the_record(state, &text, dry_run);
    // What: `assert!` ends the program when the condition is false; `set` fills the cell only while it is empty.
    // Why: a second reading would let two steps of one run judge by different lists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (table !== undefined) throw new Error('...'); table = theMountsAfter(text, state, correction)
    // ```
    assert!(
        super::TABLE
            .set(the_mounts_after(&text, state, &correction))
            .is_ok(),
        "the mounts of this process were read before the run corrected its mount record"
    );
    // What: the tail tuple is the answer: the reading just set, and the lines moved out of the correction.
    // Why: the caller is handed the reading it judges by.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [table, correction.notes]
    // ```
    return (super::table(), correction.notes);
}

/// What:
///     `fn correct_the_record` adds the mounts seen now to the record and takes out the lines that are gone for good.
///     A real run may retire an exact,
///     completed clone;
///     a dry run reports confirmed candidates,
///     can record a live observation and keeps every protected line in the file.
/// Why:
///     The record is the only witness a file system that no register names leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function correctTheRecord(state: string | undefined, text: MountTableText, dryRun: boolean): Correction
/// ```
fn correct_the_record(
    state: Option<&Path>,
    table: &Result<String, DeclaredMounts>,
    dry_run: bool,
) -> Correction {
    // What: `let Some(directory) = state else` takes the path out, or runs the block when there is none.
    // Why: a person reading the progress line alone cannot tell that an absence under a mount point no register names is read as
    // gone (Low 1 of the second-pass read of `0.1.5-alpha.27`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (state === undefined) return onlyNotes(['mount record: ... are not kept ...'])
    // ```
    let Some(directory) = state else {
        return only_notes(vec![String::from(
            "mount record: neither XDG_STATE_HOME nor HOME names a state directory, so the mount points this pass saw are not kept, and a file system unmounted from now on is a folder this tool will not know",
        )]);
    };
    // What: `mounted` is the mount points the table names, read without working out where the bind mounts among them lead.
    // Why: the correction keeps the folders and asks nothing about where a bind leads
    // (L-5 of the second-pass read of `0.1.5-alpha.31`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mounted: DeclaredMounts = mountedMountPoints(text)
    // ```
    let mounted: DeclaredMounts = match table {
        Ok(text) => super::mounted_mount_points(text),
        Err(why) => why.clone(),
    };
    return match &mounted {
        // What: compare recorded observations with the current mounts before remembering additions.
        // Why: an ordinary missing path stays protected; only a proved Git retirement or the forgetting rule removes a line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'names': return rememberForRun(directory, points)
        // ```
        DeclaredMounts::Names(points) => super::remembered_mount_points::remember_for_run(
            directory,
            points,
            table.as_deref().unwrap_or_default(),
            dry_run,
            // What: `&Computer { .. }` builds the pair of questions and lends it.
            // Why: these are the real questions, which a test replaces with stand-ins.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // { declared: whatIsDeclared, mountedNow: isMountedAtThisMoment }
            // ```
            &super::forgetting_a_mount_point::Computer {
                declared: &what_is_declared,
                mounted_now: &is_mounted_at_this_moment,
            },
        ),
        DeclaredMounts::NotRead(why) => only_notes(vec![format!(
            "mount table: {why}, so the mount points this pass saw were not kept, and a file system unmounted from now on is a folder this tool will not know"
        )]),
    };
}

/// What:
///     `fn the_mounts_after` builds the three readings from the mount table's text,
///     the register and the corrected record.
/// Why:
///     Its `correction` argument is what keeps a reading of the record behind its correction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theMountsAfter(text: MountTableText, state: string | undefined, correction: Correction): MountTable
/// ```
fn the_mounts_after(
    table: &Result<String, DeclaredMounts>,
    state: Option<&Path>,
    correction: &Correction,
) -> MountTable {
    // What: `declared` is the register, and `remembered` the record as the correction left it.
    // Why: both branches below hand them on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const declared = readDeclared(); const remembered = readRemembered(state, correction.setAside)
    // ```
    let declared: DeclaredMounts = read_declared();
    let remembered: DeclaredMounts = read_remembered(state, &correction.set_aside);
    // What: `match` takes the text out of the `Ok` case, or the reason out of the `Err` case.
    // Why: a table that could not be read is carried as that reason, so no absence is read as gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.ok ? fromTheText(text.value, declared, remembered) : fromParts(text.why, declared, remembered)
    // ```
    return match table {
        Ok(text) => MountTable::from_the_text_of_the_mount_table(text, declared, remembered),
        // `clone` makes an owned copy of the borrowed reason.
        Err(why) => MountTable::from_parts(why.clone(), declared, remembered),
    };
}

/// What:
///     `fn the_mounts_as_the_record_stands` reads the three files and corrects nothing.
///     `#[cfg(test)]` compiles it into unit tests only.
/// Why:
///     A unit test of one rule asks about paths without being a run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theMountsAsTheRecordStands = (): MountTable => ...
/// ```
#[cfg(test)]
pub(super) fn the_mounts_as_the_record_stands() -> MountTable {
    // `as_deref` turns an owned path or nothing into a borrowed one.
    return the_mounts_after(
        &super::mount_table_text(),
        crate::lean_progress::state_directory().as_deref(),
        &only_notes(Vec::new()),
    );
}

/// What:
/// `fn read_remembered` is the mount points an earlier pass of this tool saw a file system mounted at,
/// or the reason the record could not be read.
/// Why:
/// The record is one line a mount point,
/// and a record that is not there is a first pass that saw nothing rather than a file this pass failed to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readRemembered = (state: string | undefined, setAside: Set<string>): DeclaredMounts => { const record = readApart(state); return record.unread === undefined ? { kind: 'names', names: [...record.points].filter((point) => !setAside.has(point)) } : { kind: 'not-read', why: record.unread }; };
/// ```
fn read_remembered(
    state: Option<&Path>,
    set_aside: &BTreeSet<PathBuf>,
) -> DeclaredMounts {
    // What: `record` is every mount point the record names.
    // Why: the rule asks only whether a folder is named, and nothing here weighs a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = readApart(state)
    // ```
    let record: super::remembered_mount_points::Record =
        super::remembered_mount_points::read_apart(state);
    return match record.unread {
        Some(why) => DeclaredMounts::NotRead(why),
        // What: `filter` keeps the points not set aside, `|point|` is a closure (an arrow function), and `collect` makes the list.
        // Why: a dry run judges as if the lines it would forget were gone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // [...record.points].filter((point) => !setAside.has(point))
        // ```
        None => DeclaredMounts::Names(
            record
                .points
                .into_iter()
                .filter(|point| return !set_aside.contains(point))
                .collect(),
        ),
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
