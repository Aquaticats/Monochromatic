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
//! so a line stays after the file system goes,
//! which is what keeps the next pass from reading its absence as a deletion,
//! and a person removes a line when nothing will be mounted there again.
//! Each line carries the second a pass last saw a file system mounted there,
//! because a line cannot stay for ever without the file growing without end:
//! a pass that ran inside a container records that container's overlay folders and per-run tmpfs mounts,
//! and no container mounts them twice.
//! A pass drops a line whose own folder is not there at all any more,
//! and that no pass has seen mounted for `MOUNT_RECORD_STALE_SECONDS`,
//! which is the seven days the age rule removes a tree at:
//! a line older than that cannot be keeping a tree the age rule would keep.
//! Every other line stays,
//! however long its file system is away,
//! because the folder is still there and something may be mounted at it again.
//! A line written before this release carried a second is taken as seen now and written again in this pass's shape,
//! so a record of an earlier release is one pass of a shape the rule can weigh.
//! The record is not a privilege and not a mount:
//! writing it reads the mount table and writes one file of this tool's own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const MOUNT_RECORD_FILE_NAME = 'lean-mount-points'
//! export const mountPointsSeen = (text: string, written: number): Map<string, number>
//! export const readApart = (state: string | undefined, now: number): [Map<string, number>, string | undefined]
//! export const remember = (state: string | undefined, mounted: string[], now: number): string[]
//! ```

/// What:
/// `use std::collections::BTreeMap;` imports the sorted map the mount points and the second each was last seen at are kept in.
/// Why:
/// One mount point is one line,
/// the line carries when a pass last saw a file system mounted there,
/// and a sorted file is one a person can read and diff.
/// Its sibling `BTreeSet` holds one value a key and would have to hold the pair as one string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BTreeMap<K, V> = Map<K, V>
/// ```
use std::collections::BTreeMap;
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
/// so everything after this prefix is the second a pass last saw a file system mounted there,
/// one space,
/// and then the path as the file system spells it.
const MOUNT_LINE_PREFIX: &str = "mount ";

/// The number of digits of the second a line carries.
/// A second of the Unix epoch has ten digits from 2001 to 2286,
/// which is the whole range this record has to name.
const STAMP_DIGITS: usize = 10;

/// The first line of the record,
/// so a file of another shape is not read as this one.
const HEADER: &str = "# the mount points a pass of cargo-shadow has seen a file system mounted at, and the second it last saw one there, one to a line";

/// What:
/// `pub(super) struct Record` is what the record's file says:
/// the mount points it names with the second a pass last saw a file system mounted at each,
/// whether it holds a line of the older shape,
/// and the reason it could not be read when it is there and denies the way.
/// Why:
/// A line of the older shape carries no second of its own,
/// and a pass that reads one takes it as seen now and writes the record again in the shape this release writes,
/// so the older lines are gone after one pass instead of weighing on a clock that is not theirs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Record = { points: Map<string, number>; olderShape: boolean; unread: string | undefined }
/// ```
#[derive(Debug)]
pub(super) struct Record {
    /// Every mount point the record names,
    /// and the second a pass last saw a file system mounted there.
    pub(super) points: BTreeMap<PathBuf, i64>,
    /// Whether a line of the older shape,
    /// a mount point with no second,
    /// was read.
    pub(super) older_shape: bool,
    /// The reason the record could not be read,
    /// when it is there and denies the way.
    pub(super) unread: Option<String>,
}

/// What:
/// `pub(super) fn mount_points_seen(text: &str, now: i64) -> (BTreeMap<PathBuf, i64>, bool)` is every mount point the
/// record's text names,
/// with the second a pass last saw a file system mounted there,
/// and whether a line carried no second of its own.
/// Why:
/// The reading is one pass over the lines,
/// a line that is not one of this file's lines names nothing,
/// and the path itself is taken as written so a name that ends in a space is the folder it was written for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mountPointsSeen = (text: string, now: number): [Map<string, number>, boolean] => { ... };
/// ```
pub(super) fn mount_points_seen(
    text: &str,
    now: i64,
) -> (BTreeMap<PathBuf, i64>, bool) {
    // What: `points` is one entry for each line that names a folder, and the second that line carries.
    // Why: a folder named twice keeps the later second, which is the reading that never shortens a line's life.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const points = new Map<string, number>()
    // ```
    let mut points: BTreeMap<PathBuf, i64> = BTreeMap::new();
    // What: `older_shape` says a line carried no second, so this pass has to write the record again.
    // Why: a line nothing can date is a line the drop rule cannot weigh, and one write turns it into one it can.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let olderShape = false
    // ```
    let mut older_shape: bool = false;
    for line in text.lines() {
        let Some(rest) = line.strip_prefix(MOUNT_LINE_PREFIX) else {
            continue;
        };
        if rest.is_empty() {
            continue;
        }
        // What: `found` is the second this line carries and the folder it names, or nothing when it carries no second.
        // Why: a line of the older shape names a folder and no time, and this pass is the first that can say when it saw it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const found = lineAndTime(rest)
        // ```
        let found: Option<(i64, &str)> = line_and_time(rest);
        let (seen, named): (i64, &str) = match found {
            Some((second, point)) => (second, point),
            None => {
                older_shape = true;
                (now, rest)
            }
        };
        if named.is_empty() {
            continue;
        }
        points.insert(
            PathBuf::from(named),
            seen,
        );
    }
    return (points, older_shape);
}

/// What:
/// `fn line_and_time(rest: &str) -> Option<(i64, &str)>` is the second and the folder one line of the record carries,
/// and nothing when the line carries no second.
/// Why:
/// A line this release writes opens with ten digits and one space,
/// a line an earlier release wrote opens with the folder itself,
/// and the two are told apart without a second field or an escape:
/// an absolute path begins with `/`,
/// so it can never open with ten digits and a space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lineAndTime = (rest: string): [number, string] | undefined => { const digits = rest.slice(0, STAMP_DIGITS); if (rest.length > STAMP_DIGITS && rest[STAMP_DIGITS] === ' ' && /^[0-9]+$/.test(digits)) return [Number(digits), rest.slice(STAMP_DIGITS + 1)]; return undefined; };
/// ```
fn line_and_time(rest: &str) -> Option<(i64, &str)> {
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
    // What: `seen` is the ten digits as a second, built one digit at a time.
    // Why: the digits were just checked, so nothing can fail, and a number built from them needs no string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let seen = 0; for (const byte of bytes.slice(0, STAMP_DIGITS)) seen = seen * 10 + (byte - 0x30);
    // ```
    let mut seen: i64 = 0;
    for byte in &bytes[..STAMP_DIGITS] {
        seen = seen * 10 + i64::from(byte - b'0');
    }
    return Some((seen, &rest[STAMP_DIGITS + 1..]));
}

/// What:
/// `pub(super) fn read_apart(state: Option<&Path>, now: i64) -> Record` is what the record holds,
/// and the reason it could not be read when it is there and denies the way.
/// Why:
/// A record that is not there is a first pass and names nothing,
/// while a record that cannot be read is a pass that cannot say where a file system was mounted,
/// which is the direction that keeps what it cannot prove unwanted
/// (`Absence::MaybeNotMounted`,
/// `why: TheRecordCouldNotBeRead`).
/// A line of the older shape carries no second,
/// so this pass takes it as seen now and the record is written again in the shape this release writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readApart = (state: string | undefined, now: number): Record => { if (state === undefined) return { points: new Map(), olderShape: false, unread: undefined }; const file = join(state, MOUNT_RECORD_FILE_NAME); try { const [points, olderShape] = mountPointsSeen(readFileSync(file, 'utf8'), now); return { points, olderShape, unread: undefined }; } catch (error) { const unread = error.code === 'ENOENT' ? undefined : `${file}: ${error}`; return { points: new Map(), olderShape: false, unread }; } };
/// ```
pub(super) fn read_apart(
    state: Option<&Path>,
    now: i64,
) -> Record {
    let Some(directory) = state else {
        return Record {
            points: BTreeMap::new(),
            older_shape: false,
            unread: None,
        };
    };
    let file: PathBuf = directory.join(MOUNT_RECORD_FILE_NAME);
    return match std::fs::read_to_string(&file) {
        // What: `(points, older_shape)` is the file's own reading, with this pass's second standing for a line that has none.
        // Why: the record is one pass over the lines, and the answer says whether it has to be written again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [points, olderShape] = mountPointsSeen(text, now)
        // ```
        Ok(text) => {
            let (points, older_shape): (BTreeMap<PathBuf, i64>, bool) =
                mount_points_seen(
                    &text,
                    now,
                );
            Record {
                points,
                older_shape,
                unread: None,
            }
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Record {
            points: BTreeMap::new(),
            older_shape: false,
            unread: None,
        },
        Err(error) => Record {
            points: BTreeMap::new(),
            older_shape: false,
            unread: Some(format!("{}: {error}", file.display())),
        },
    };
}

/// What:
/// `pub(super) fn remember(state: Option<&Path>, mounted: &[PathBuf], now: i64) -> Vec<String>` adds every mount point of the
/// mount table read now to the record,
/// drops the lines the record itself says are over,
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
/// A line is dropped when its own mount point folder is not there any more
/// and no pass has seen a file system mounted there for `MOUNT_RECORD_STALE_SECONDS`:
/// until then the line is the one fact that keeps an absence below it open,
/// and a record that never dropped a line is the record that grows with every container run a pass met.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const remember = (state: string | undefined, mounted: string[], now: number): string[] => { if (state === undefined) return ['mount record: neither XDG_STATE_HOME nor HOME names a state directory ...']; const [points, unread] = readApart(state, now); const lines = unread === undefined ? [] : [`mount record: ${unread}: ...`]; if (unread !== undefined) return lines; let changed = false; for (const point of mounted) { if (!isDirectory(point)) continue; const seen = points.get(point); if (seen === undefined) { points.set(point, now); changed = true; } else if (now - seen >= STAMP_REFRESH) { points.set(point, now); changed = true; } } const stale = [...points].filter(([point, seen]) => now - seen >= STALE && !exists(point)).map(([point]) => point); for (const point of stale) { points.delete(point); changed = true; } if (!changed) return lines; try { saveStaged(state, MOUNT_RECORD_FILE_NAME, recordText(points)); } catch (error) { lines.push(`mount record: ${error} ...`); return lines; } if (stale.length > 0) lines.push(`mount record: ${stale.length} ...`); return lines; };
/// ```
pub(super) fn remember(
    state: Option<&Path>,
    mounted: &[PathBuf],
    now: i64,
) -> Vec<String> {
    let Some(directory) = state else {
        return vec![String::from(
            "mount record: neither XDG_STATE_HOME nor HOME names a state directory, so the mount points this pass saw are not kept, and a file system unmounted from now on is a folder this tool will not know",
        )];
    };
    // What: `record` is what the file says, and `points` the map this pass writes again.
    // Why: a line of the older shape has to be written in this pass's shape, which is a change even when no mount point is new.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = readApart(directory, now); let points = record.points;
    // ```
    let record: Record = read_apart(
        Some(directory),
        now,
    );
    if let Some(why) = record.unread {
        return vec![format!(
            "mount record: {why}, so no folder is read as one a file system was mounted at, and nothing is removed or retired on an absence this pass could not qualify"
        )];
    }
    // What: `changed` says whether this pass has anything to write, so a pass that saw nothing new writes nothing.
    // Why: the file's own time tells a person a change of state from an ordinary pass, and a record rewritten every pass has no such
    // time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let changed = false
    // ```
    let mut changed: bool = record.older_shape;
    // What: `points` is the record's own map, written again by this pass.
    // Why: the stamps below move it, and the drops remove a line from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const points = record.points
    // ```
    let mut points: BTreeMap<PathBuf, i64> = record.points;
    for point in mounted {
        if !point.is_dir() {
            continue;
        }
        // What: `seen` is the line's own second, or nothing when the record has no line for this folder yet.
        // Why: a line a pass added is new, and a line whose second is a day old is written down again so a later pass can tell a
        // mount point that is still mounted from one that went.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const seen = points.get(point)
        // ```
        let seen: Option<&mut i64> = points.get_mut(point);
        match seen {
            None => {
                points.insert(
                    point.clone(),
                    now,
                );
                changed = true;
            }
            Some(second) => {
                if now - *second >= crate::lean_policy::MOUNT_RECORD_STAMP_REFRESH_SECONDS {
                    *second = now;
                    changed = true;
                }
            }
        }
    }
    // What: `gone` is every line whose folder is not there at all any more, so that no entry can be under it now.
    // Why: a mount point folder that went with its dataset, or a container's overlay folder that went with the container, is a path
    // nothing can be written to again unless something mounts there,
    // and the second is what tells the line a pass saw mounted last week from one it has not seen for months.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gone: string[] = []
    // ```
    let mut gone: Vec<PathBuf> = Vec::new();
    for (point, second) in &points {
        if now - *second < crate::lean_policy::MOUNT_RECORD_STALE_SECONDS {
            continue;
        }
        if !crate::lean_identity::missing(point) {
            continue;
        }
        gone.push(point.clone());
    }
    for point in &gone {
        points.remove(point);
        changed = true;
    }
    if !changed {
        return Vec::new();
    }
    return match crate::lean_progress::save_staged(
        directory,
        MOUNT_RECORD_FILE_NAME,
        &record_text(&points),
    ) {
        // What: the lines a person needs after the record was written, which is one line for the mount points this pass dropped.
        // Why: a line a person wrote, or one an earlier pass wrote, going away without a word is a state change nobody could see in
        // the file's own past.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Ok(()) => gone.length === 0 ? [] : [`mount record: ${gone.length} mount points ...`]
        // ```
        Ok(()) => {
            if gone.is_empty() {
                return Vec::new();
            }
            return vec![format!(
                "mount record: {} lines are no longer kept, because each names a folder that is not there any more and no pass has seen a file system mounted there for {} days, so a path a ledger names below one of them reads as gone: {}. A mount point whose folder is there keeps its line however long its file system is away, and mounting one of these folders and running a pass adds its line again",
                gone.len(),
                crate::lean_policy::MOUNT_RECORD_STALE_SECONDS / crate::lean_policy::DAY_SECONDS,
                gone.iter().map(|point| {
                    return point.display().to_string();
                }).collect::<Vec<String>>().join(", ")
            )];
        }
        Err(why) => vec![format!(
            "mount record: {why}, so a file system unmounted from now on is a folder this tool will not know, and what lies under it will read as gone"
        )],
    };
}

/// What:
/// `fn record_text(points: &BTreeMap<PathBuf, i64>) -> String` is the record's whole text for these mount points and seconds.
/// Why:
/// The header says what the file is,
/// one line holds one mount point and the second a pass last saw a file system mounted there,
/// and a path that is not valid UTF-8 is left out because a lossy copy would name a different folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordText = (points: Map<string, number>): string => [HEADER, ...[...points].sort(([a], [b]) => a < b ? -1 : 1).filter(([p]) => isWellFormed(p)).map(([p, seen]) => `${MOUNT_LINE_PREFIX}${seen} ${p}`), ''].join('\n');
/// ```
fn record_text(points: &BTreeMap<PathBuf, i64>) -> String {
    let mut text: String = format!("{HEADER}\n");
    for (point, seen) in points {
        if let Some(named) = point.to_str() {
            text.push_str(&format!("{MOUNT_LINE_PREFIX}{seen} {named}\n"));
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
