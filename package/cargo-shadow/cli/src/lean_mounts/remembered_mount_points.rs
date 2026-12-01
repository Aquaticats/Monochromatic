//! What:
//! The mount points a pass of this tool has seen a file system mounted at,
//! kept in this tool's state directory between passes.
//! Why:
//! A program without privilege can read what is mounted now (`/proc/self/mountinfo`),
//! and what a register declares (`/etc/fstab`),
//! and neither answers where a file system was mounted before.
//! A ZFS dataset mounts by a property and no register names it,
//! so an unmounted dataset is an ordinary empty folder,
//! and a folder that something wrote into while it was unmounted holds entries and reads as a folder a workspace was
//! deleted from
//! (Medium 1 and Medium 2 of the second-pass read of `0.1.5-alpha.26`).
//! The one witness left is this tool's own memory of the mount table it read,
//! which names every mounted file system whatever mounted it:
//! a ZFS property,
//! a register row,
//! an automount that fired,
//! a bind mount,
//! or a network file system.
//! It is a record rather than a second reading of a file,
//! so it never forgets a mount point:
//! a line stays after the file system goes,
//! which is what keeps the next pass from reading its absence as a deletion,
//! and a person removes a line when nothing will be mounted there again.
//! A bound on the record was built and withdrawn before any release carried it
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! "The mount record's seven-day drop in `cargo-shadow`:
//! what the session takes,
//! with the owner's veto open"),
//! and a record a build of that shape wrote is read here:
//! a line `mount <ten digits> <path>` is taken as the folder after its second,
//! and the pass writes the whole file again with one line a folder,
//! so a file of that shape is the plain shape after one pass.
//! The record is not a privilege and not a mount:
//! writing it reads the mount table and writes one file of this tool's own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const MOUNT_RECORD_FILE_NAME = 'lean-mount-points'
//! export const mountPointsNamed = (text: string): [Set<string>, boolean]
//! export const readApart = (state: string | undefined): Record
//! export const remember = (state: string | undefined, mounted: string[]): string[]
//! ```

/// What:
/// `use std::collections::BTreeSet;` imports the sorted set the mount points are kept in.
/// Why:
/// One mount point is one line,
/// and a sorted file is one a person can read and diff.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BTreeSet<T> = Set<T>
/// ```
use std::collections::BTreeSet;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types a mount point is.
/// Why:
/// The record names directories,
/// and the mount table names them as paths.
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
/// `pub const MOUNT_RECORD_FILE_NAME: &str = "lean-mount-points";` is the name of the record inside this tool's state
/// directory.
/// Why:
/// The age rule's own record is `lean-access-times` beside it,
/// and a name that says what the file holds is what a person reads it by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOUNT_RECORD_FILE_NAME = 'lean-mount-points'
/// ```
pub const MOUNT_RECORD_FILE_NAME: &str = "lean-mount-points";

/// The first field of a line that names a mount point.
/// A path holds no space it was not written with,
/// so everything after this prefix is the path as the file system spells it.
const MOUNT_LINE_PREFIX: &str = "mount ";

/// The number of digits a second has when a line carries one in front of its folder.
/// A second of the Unix epoch has ten digits from 2001 to 2286,
/// which is the range of a line a build writes that bounds the record,
/// and no absolute path opens with digits,
/// so the two shapes are told apart without a second field or an escape.
const STAMP_DIGITS: usize = 10;

/// The first line of the record,
/// so a file of another shape is not read as this one.
const HEADER: &str = "# the mount points a pass of cargo-shadow has seen a file system mounted at, one to a line";

/// What:
/// `pub(super) struct Record` is what the record's file says:
/// the mount points it names,
/// whether it held a line a build of the withdrawn shape wrote,
/// and the reason it could not be read when it is there and denies the way.
/// Why:
/// A line of that shape carries the second a pass last saw a file system mounted there,
/// which this record does not keep,
/// so a pass that reads one writes the whole file again in the plain shape
/// and the file a person opens is one shape after one pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Record = { points: Set<string>; stamped: boolean; unread: string | undefined }
/// ```
#[derive(Debug)]
pub(super) struct Record {
    /// Every mount point the record names.
    pub(super) points: BTreeSet<PathBuf>,
    /// Whether a line carried a second in front of its folder,
    /// which no release with this record's shape writes.
    pub(super) stamped: bool,
    /// The reason the record could not be read,
    /// when it is there and denies the way.
    pub(super) unread: Option<String>,
}

/// What:
/// `pub(super) fn mount_points_named(text: &str) -> (BTreeSet<PathBuf>, bool)` is every mount point the record's
/// text names,
/// and whether a line carried a second in front of its folder.
/// Why:
/// The reading is one pass over the lines,
/// a line that is not one of this file's lines names nothing,
/// and the path itself is taken as written so a name that ends in a space is the folder it was written for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mountPointsNamed = (text: string): [Set<string>, boolean] => { ... };
/// ```
pub(super) fn mount_points_named(text: &str) -> (BTreeSet<PathBuf>, bool) {
    // What: `points` is one entry for each line that names a folder.
    // Why: one mount point is one line of the record, and the set is the answer the rule reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const points = new Set<string>()
    // ```
    let mut points: BTreeSet<PathBuf> = BTreeSet::new();
    // What: `stamped` says a line carried a second, so this pass has to write the record again in the plain shape.
    // Why: the file a person opens should not hold two shapes of line for the life of the record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let stamped = false
    // ```
    let mut stamped: bool = false;
    for line in text.lines() {
        // What: `rest` is the line after the prefix, and nothing at all for a line that names no mount point.
        // Why: a comment, a blank line and a line of another shape are not this file's lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rest = line.startsWith(MOUNT_LINE_PREFIX) ? line.slice(MOUNT_LINE_PREFIX.length) : undefined
        // ```
        let Some(rest) = line.strip_prefix(MOUNT_LINE_PREFIX) else {
            continue;
        };
        if rest.is_empty() {
            continue;
        }
        // What: `folder` is the folder this line names, and `after_a_second` says whether a second stood in front of it.
        // Why: a line of the withdrawn shape has to name the folder its writer meant, and that folder is what follows its
        // second.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const after = folderAfterASecond(rest); const named = after === undefined ? rest : after
        // ```
        let after_a_second: Option<&str> = folder_after_a_second(rest);
        // What: `named` is the folder itself.
        // Why: a line of either shape names exactly one folder, and that is what this record is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const named = after_a_second ?? rest
        // ```
        let named: &str = match after_a_second {
            Some(folder) => {
                stamped = true;
                folder
            }
            None => rest,
        };
        if named.is_empty() {
            continue;
        }
        points.insert(PathBuf::from(named));
    }
    // What: `(points, stamped)` is the tail expression, so it is the answer.
    // Why: the caller needs the folders and whether the file has to be written again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [points, stamped]
    // ```
    return (points, stamped);
}

/// What:
/// `fn folder_after_a_second(rest: &str) -> Option<&str>` is the folder a line of the withdrawn shape names,
/// and nothing when the line carries no second.
/// Why:
/// That shape wrote one line as `mount <ten digits> <path>`,
/// and a line of this record's shape is `mount <path>`,
/// so a line is told from the other by its first field:
/// ten digits and a space open a stamped line,
/// and an absolute path begins with `/`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderAfterASecond = (rest: string): string | undefined => { const digits = rest.slice(0, STAMP_DIGITS); if (rest.length > STAMP_DIGITS && rest[STAMP_DIGITS] === ' ' && /^[0-9]+$/.test(digits)) return rest.slice(STAMP_DIGITS + 1); return undefined; };
/// ```
fn folder_after_a_second(rest: &str) -> Option<&str> {
    // What: `bytes` is the line after the prefix, as the bytes the ten digits are read from.
    // Why: a digit is one byte, and the tenth character has to be a space for the line to carry a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = Buffer.from(rest, 'utf8')
    // ```
    let bytes: &[u8] = rest.as_bytes();
    if bytes.len() <= STAMP_DIGITS || bytes[STAMP_DIGITS] != b' ' {
        return None;
    }
    if !bytes[..STAMP_DIGITS].iter().all(|byte| {
        return byte.is_ascii_digit();
    }) {
        return None;
    }
    // What: `folder` is everything after the second and its space, in a line whose first field was just checked.
    // Why: that is the folder the writer of the stamped line meant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = rest.slice(STAMP_DIGITS + 1)
    // ```
    let folder: &str = &rest[STAMP_DIGITS + 1..];
    if folder.is_empty() {
        return None;
    }
    // What: `Some(folder)` constructs the present variant of `Option`, wrapping the folder the second precedes.
    // Why: a stamped line names a folder, and this is it; `None` above means the line named none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return folder
    // ```
    return Some(folder);
}

/// What:
/// `pub(super) fn read_apart(state: Option<&Path>) -> Record` is what the record holds,
/// and the reason it could not be read when it is there and denies the way.
/// Why:
/// A record that is not there is a first pass and names nothing,
/// while a record that cannot be read is a pass that cannot say where a file system was mounted,
/// which is the direction that keeps what it cannot prove unwanted
/// (`Absence::MaybeNotMounted`,
/// `why: TheRecordCouldNotBeRead`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readApart = (state: string | undefined): Record => { if (state === undefined) return { points: new Set(), stamped: false, unread: undefined }; const file = join(state, MOUNT_RECORD_FILE_NAME); try { const [points, stamped] = mountPointsNamed(readFileSync(file, 'utf8')); return { points, stamped, unread: undefined }; } catch (error) { const unread = error.code === 'ENOENT' ? undefined : `${file}: ${error}`; return { points: new Set(), stamped: false, unread }; } };
/// ```
pub(super) fn read_apart(state: Option<&Path>) -> Record {
    let Some(directory) = state else {
        return Record {
            points: BTreeSet::new(),
            stamped: false,
            unread: None,
        };
    };
    // What: `file` is the record's own path inside the state directory.
    // Why: the answer says which file a person has to look at when it could not be read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = join(directory, MOUNT_RECORD_FILE_NAME)
    // ```
    let file: PathBuf = directory.join(MOUNT_RECORD_FILE_NAME);
    return match std::fs::read_to_string(&file) {
        // What: `(points, stamped)` is the file's own reading.
        // Why: the record is one pass over the lines, and the answer says whether it has to be written again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [points, stamped] = mountPointsNamed(text)
        // ```
        Ok(text) => {
            let (points, stamped): (BTreeSet<PathBuf>, bool) = mount_points_named(&text);
            Record {
                points,
                stamped,
                unread: None,
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Record {
            points: BTreeSet::new(),
            stamped: false,
            unread: None,
        },
        Err(error) => Record {
            points: BTreeSet::new(),
            stamped: false,
            unread: Some(format!("{}: {error}", file.display())),
        },
    };
}

/// What:
/// `pub(super) fn remember(state: Option<&Path>, mounted: &[PathBuf]) -> Vec<String>` adds every mount point of the
/// mount table read now to the record,
/// and answers the lines a person needs when the record could not be kept.
/// Why:
/// Every pass adds what it saw,
/// so a file system that is unmounted after one pass ran while it was mounted is a folder this tool knows,
/// and a pass that runs during the outage keeps what lies under it.
/// A record that is there and cannot be read is not overwritten:
/// overwriting it would drop exactly the evidence the pass could not read,
/// so the pass says so and goes on keeping.
/// A pass with no state directory cannot keep a record at all,
/// and says what that costs the rule rather than going silent.
/// Nothing is ever dropped from the record,
/// because a mount point that goes is the one fact the next pass needs;
/// a person removes a line when nothing will be mounted there again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const remember = (state: string | undefined, mounted: string[]): string[] => { if (state === undefined) return ['mount record: neither XDG_STATE_HOME nor HOME names a state directory ...']; const record = readApart(state); if (record.unread !== undefined) return [`mount record: ${record.unread} ...`]; let changed = record.stamped; for (const point of mounted) { if (isDirectory(point) && !record.points.has(point)) { record.points.add(point); changed = true; } } if (!changed) return []; try { saveStaged(state, MOUNT_RECORD_FILE_NAME, recordText(record.points)); } catch (error) { return [`mount record: ${error} ...`]; } return []; };
/// ```
pub(super) fn remember(
    state: Option<&Path>,
    mounted: &[PathBuf],
) -> Vec<String> {
    let Some(directory) = state else {
        return vec![String::from(
            "mount record: neither XDG_STATE_HOME nor HOME names a state directory, so the mount points this pass saw are not kept, and a file system unmounted from now on is a folder this tool will not know",
        )];
    };
    // What: `record` is what the file says, and `points` the set this pass writes again.
    // Why: a line of the withdrawn shape has to be written in the plain shape, which is a change even when no mount
    // point is new.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = readApart(directory); const points = record.points
    // ```
    let record: Record = read_apart(Some(directory));
    if let Some(why) = record.unread {
        return vec![format!(
            "mount record: {why}, so no folder is read as one a file system was mounted at, and nothing is removed or retired on an absence this pass could not qualify"
        )];
    }
    // What: `changed` says whether this pass has anything to write, so a pass that saw nothing new writes nothing.
    // Why: the file's own time tells a person a change of state from an ordinary pass, and a record rewritten every pass
    // has no such time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let changed = record.stamped
    // ```
    let mut changed: bool = record.stamped;
    // What: `points` is the record's own set, written again by this pass, and `added` counts the folders this pass is
    // the first to name.
    // Why: the count is what decides whether the file has to be written at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const points = record.points; let added = 0
    // ```
    let mut points: BTreeSet<PathBuf> = record.points;
    let mut added: usize = 0;
    for point in mounted {
        if !point.is_dir() {
            continue;
        }
        // What: `is_new` is whether this folder had no line before this pass.
        // Why: a line the record already holds is one an earlier pass wrote, and a folder that is no directory is no
        // mount point.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const isNew = points.add(point)
        // ```
        let is_new: bool = points.insert(point.clone());
        if is_new {
            added += 1;
        }
    }
    // What: `added > 0 || changed` is what a pass owes the record.
    // Why: a pass that saw nothing new and read a file of this shape writes nothing at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // changed = changed || added > 0
    // ```
    changed = changed || added > 0;
    if !changed {
        return Vec::new();
    }
    return match crate::lean_progress::save_staged(
        directory,
        MOUNT_RECORD_FILE_NAME,
        &record_text(&points),
    ) {
        // What: `Ok(())` is the success variant of `Result`, holding the unit value.
        // Why: the record was written, so a person needs no line about it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return []
        // ```
        Ok(()) => Vec::new(),
        // What: `Err(why)` is the failure variant, holding the reason the staging file could not be written.
        // Why: a record that could not be kept is a file system the next pass will not know, and silence would read as
        // though it had been kept.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [`mount record: ${why}, ...`]
        // ```
        Err(why) => vec![format!(
            "mount record: {why}, so a file system unmounted from now on is a folder this tool will not know, and what lies under it will read as gone"
        )],
    };
}

/// What:
/// `fn record_text(points: &BTreeSet<PathBuf>) -> String` is the record's whole text for these mount points.
/// Why:
/// The header says what the file is,
/// one line holds one mount point,
/// and a path that is not valid UTF-8 is left out because a lossy copy would name a different folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordText = (points: Set<string>): string => [HEADER, ...[...points].sort().filter((p) => isWellFormed(p)).map((p) => `${MOUNT_LINE_PREFIX}${p}`), ''].join('\n');
/// ```
fn record_text(points: &BTreeSet<PathBuf>) -> String {
    // What: `text` is the file's text, opened with the header line.
    // Why: a person who opens the file reads what it is before the mount points.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = `${HEADER}\n`
    // ```
    let mut text: String = format!("{HEADER}\n");
    for point in points {
        if let Some(named) = point.to_str() {
            text.push_str(&format!("{MOUNT_LINE_PREFIX}{named}\n"));
        }
    }
    return text;
}

/// The tests of the record.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "remembered_mount_points_tests.rs"]
mod remembered_mount_points_tests;
