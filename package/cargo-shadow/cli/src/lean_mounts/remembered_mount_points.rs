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
//! The record is not a privilege and not a mount:
//! writing it reads the mount table and writes one file of this tool's
//! own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const MOUNT_RECORD_FILE_NAME = 'lean-mount-points'
//! export const mountPointsNamed = (text: string): Set<string>
//! export const readApart = (state: string | undefined): [Set<string>, string | undefined]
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

/// The first line of the record,
/// so a file of another shape is not read as this one.
const HEADER: &str =
    "# the mount points a pass of cargo-shadow has seen a file system mounted at, one to a line";

/// What:
/// `pub(super) fn mount_points_named(text: &str) -> BTreeSet<PathBuf>` is every mount point the record's text names.
/// Why:
/// The reading is one pass over the lines,
/// a line that is not one of this file's lines names nothing,
/// and the path itself is taken as written so a name that ends in a space is the folder it was written for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mountPointsNamed = (text: string): Set<string> => new Set(text.split('\n').filter((line) => line.startsWith(MOUNT_LINE_PREFIX)).map((line) => line.slice(MOUNT_LINE_PREFIX.length)));
/// ```
pub(super) fn mount_points_named(text: &str) -> BTreeSet<PathBuf> {
    let mut points: BTreeSet<PathBuf> = BTreeSet::new();
    for line in text.lines() {
        let Some(named) = line.strip_prefix(MOUNT_LINE_PREFIX) else {
            continue;
        };
        if named.is_empty() {
            continue;
        }
        points.insert(PathBuf::from(named));
    }
    return points;
}

/// What:
/// `pub(super) fn read_apart(state: Option<&Path>) -> (BTreeSet<PathBuf>, Option<String>)` is what the record holds,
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
/// const readApart = (state: string | undefined): [Set<string>, string | undefined] => { if (state === undefined) return [new Set(), undefined]; try { return [mountPointsNamed(readFileSync(join(state, MOUNT_RECORD_FILE_NAME), 'utf8')), undefined]; } catch (error) { return error.code === 'ENOENT' ? [new Set(), undefined] : [new Set(), `${join(state, MOUNT_RECORD_FILE_NAME)}: ${error}`]; } };
/// ```
pub(super) fn read_apart(state: Option<&Path>) -> (BTreeSet<PathBuf>, Option<String>) {
    let Some(directory) = state else {
        return (BTreeSet::new(), None);
    };
    let file: PathBuf = directory.join(MOUNT_RECORD_FILE_NAME);
    return match std::fs::read_to_string(&file) {
        Ok(text) => (mount_points_named(&text), None),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (BTreeSet::new(), None),
        Err(error) => (
            BTreeSet::new(),
            Some(format!("{}: {error}", file.display())),
        ),
    };
}

/// What:
/// `pub(super) fn remember(state: Option<&Path>, mounted: &[PathBuf]) -> Vec<String>` adds every mount point of the mount
/// table read now to the record,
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
/// const remember = (state: string | undefined, mounted: string[]): string[] => { if (state === undefined) return ['mount record: neither XDG_STATE_HOME nor HOME names a state directory ...']; const [points, unread] = readApart(state); const lines = unread === undefined ? [] : [`mount record: ${unread}: ...`]; if (unread !== undefined) return lines; const added = mounted.filter((point) => isDirectory(point) && !points.has(point) && points.add(point)); if (added.length === 0) return lines; try { saveStaged(state, MOUNT_RECORD_FILE_NAME, recordText(points)); } catch (error) { lines.push(`mount record: ${error} ...`); } return lines; };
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
    let (mut points, unread): (BTreeSet<PathBuf>, Option<String>) = read_apart(Some(directory));
    if let Some(why) = unread {
        return vec![format!(
            "mount record: {why}, so no folder is read as one a file system was mounted at, and nothing is removed or retired on an absence this pass could not qualify"
        )];
    }
    let mut added: usize = 0;
    for point in mounted {
        if point.is_dir() && points.insert(point.clone()) {
            added += 1;
        }
    }
    if added == 0 {
        return Vec::new();
    }
    return match crate::lean_progress::save_staged(
        directory,
        MOUNT_RECORD_FILE_NAME,
        &record_text(&points),
    ) {
        Ok(()) => Vec::new(),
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
