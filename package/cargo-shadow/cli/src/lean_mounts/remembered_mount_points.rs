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
//! A missing folder keeps its mount line.
//! Only Git's confirmation of the exact mounted clone Cargo observed can retire a line automatically.
//! Other entries need manual reconciliation.
//! A pass takes a nonblocking kernel lock on a stable sibling while updating the record.
//! A bound on the record was built and withdrawn before any release carried it
//! (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! "The mount record's seven-day drop in `cargo-shadow`:
//! what the session takes,
//! with the owner's veto open"),
//! and a record a build of that shape wrote is read here:
//! a line `mount <ten digits> <path>` is taken as the folder after its second,
//! and the pass writes the whole file again with one line a folder,
//! so a file of that shape is the plain shape after one pass,
//! and that pass writes the mark of a whole record into it as well.
//! A whole record ends with a line that says so,
//! and a text that does not end with that line is not read as a record of the folders it names:
//! a write a power loss stopped inside its last line loses the line feed,
//! and a write it stopped exactly between two lines loses a line and leaves a file that looks whole.
//! The two shapes a text without the mark can have are told apart by nothing inside it,
//! so what this version does with them is the one choice in `a_record_that_carries_no_mark_is_read_as_whole`.
//! The record is read the way the three records beside it are:
//! with an open that refuses to follow a link,
//! and an answer that what it reached is a regular file,
//! so a link,
//! a folder,
//! a pipe,
//! a device or a socket at the name is refused rather than opened,
//! and the pass says one line about the file it could not read.
//! The read checks neither who owns the file nor what its mode is:
//! the record is whatever regular file of text stands at that name,
//! and the mode of the state directory around it is all that keeps another account's file out
//! (L-3 of the second-pass read of `0.1.5-alpha.31`).
//! That line carries the reason and what a person can do about it,
//! because the kinds are not one:
//! a link,
//! a folder,
//! a pipe,
//! a device,
//! a socket,
//! a mode and bytes that are not text are refused for what they are,
//! and no later pass reads them differently,
//! while a read that failed for a moment is read again by the next pass,
//! and a read whose error number is neither is one to look at when a later pass says the same
//! (L-2 of the second-pass read of `0.1.5-alpha.31`).
//! A folder that cannot stand on one line is left out of the record and named in one line instead,
//! because a folder that held a line feed would be written as two lines and read as another folder and a lost one
//! (L-2 of the second-pass read of `0.1.5-alpha.30`).
//! The record is not a privilege and not a mount:
//! the pass writes its own mount history and coordinates writers through a sibling file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const MOUNT_RECORD_FILE_NAME = 'lean-mount-points'
//! export const mountPointsNamed = (text: string): [Set<string>, boolean]
//! export const readApart = (state: string | undefined): Record
//! export const remember = (state: string | undefined, mounted: string[]): string[]
//! ```

/// Keep mount points and their optional creation evidence ordered by path.
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// Only a complete proof from the Git wrapper can retire one observed mount.
#[path = "the_mount_git_confirmed.rs"]
mod confirmed;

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

/// The opening of the comment that names the ZFS pool of the mount line above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POOL_LINE_PREFIX = '# zfs-pool '
/// ```
const POOL_LINE_PREFIX: &str = "# zfs-pool ";

/// The number of digits a second has when a line carries one in front of its folder.
/// A second of the Unix epoch has ten digits from 2001 to 2286,
/// which is the range of a line a build writes that bounds the record,
/// and no absolute path opens with digits,
/// so the two shapes are told apart without a second field or an escape.
const STAMP_DIGITS: usize = 10;

/// The first line of the record,
/// so a file of another shape is not read as this one.
const HEADER: &str =
    "# the mount points a pass of cargo-shadow has seen a file system mounted at, one to a line";

/// The last line of a whole record,
/// so a text a write stopped inside or between its lines is not read as one.
/// A person adds it to a record an older release wrote,
/// and no older release wrote it,
/// which is the one thing a reader can rest on when the text itself has nothing to tell the two apart.
const RECORD_END: &str = "# end of the record: every line above it was written by one pass";

/// What:
/// `pub(super) enum Wholeness` is the two ways a text can be a record this version does not read as whole.
/// Why:
/// A text that does not end with a line feed stopped in the middle of its last line,
/// and one that ends with a line feed and no mark may have lost a line at a boundary:
/// the repair differs,
/// so the answer says which one it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Wholeness = 'cut-short' | 'unmarked'
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Wholeness {
    /// The text stops before a line feed,
    /// so its last line holds what the write had written when it stopped.
    CutShort,
    /// The text ends with a line feed and its last line is not the mark of a whole record.
    Unmarked,
}

/// What:
/// `pub(super) struct Record` is what the record's file says:
/// the mount points it names,
/// whether it held a line a build of the withdrawn shape wrote,
/// whether it is a text that carries no mark of being whole,
/// and the reason it could not be read when it is there and denies the way.
/// Why:
/// A line of that shape carries the second a pass last saw a file system mounted there,
/// which this record does not keep,
/// so a pass that reads one writes the whole file again in the plain shape
/// and the file a person opens is one shape after one pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Record = { points: Set<string>; stamped: boolean; unmarked: boolean; unread: string | undefined }
/// ```
#[derive(Debug, Default)]
pub(super) struct Record {
    /// Every mount point the record names.
    pub(super) points: BTreeSet<PathBuf>,
    /// Optional comments attached to the normal mount lines for new managed clones.
    observations: BTreeMap<PathBuf, String>,
    /// The ZFS pool each mount point was last seen mounted from,
    /// for the ones that were.
    pools: BTreeMap<PathBuf, String>,
    /// Whether a line carried a second in front of its folder,
    /// which no release with this record's shape writes.
    pub(super) stamped: bool,
    /// Whether the file ended with a line feed and carried no mark,
    /// which is set only by the answer that reads such a record as whole,
    /// and is what makes that pass write the mark into the file even when it saw nothing new.
    pub(super) unmarked: bool,
    /// The reason the record could not be read as whole,
    /// when it is there and denies the way or is a text no whole record has,
    /// with what a person can do about that reason.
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
/// `pub(super) fn not_whole(text: &str) -> Option<Wholeness>` is the way this text is no whole record,
/// and nothing when it is one.
/// Why:
/// The record's last line is the mark of a whole record,
/// so a text that does not end with it was not written whole:
/// a text that stops before the line feed after that line was cut inside the line,
/// and one that ends with a line feed and no mark may have lost a line at a boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notWhole = (text: string): Wholeness | undefined => { if (!text.endsWith('\n')) return 'cut-short'; if (text.split('\n').at(-2) === RECORD_END) return undefined; return 'unmarked'; };
/// ```
pub(super) fn not_whole(text: &str) -> Option<Wholeness> {
    if !text.ends_with('\n') {
        return Some(Wholeness::CutShort);
    }
    if text.lines().next_back() == Some(RECORD_END) {
        return None;
    }
    return Some(Wholeness::Unmarked);
}

/// What:
/// `fn why_not_whole(file: &Path, found: Wholeness) -> String` is the reason the record could not be called whole,
/// with the repair its own state takes.
/// Why:
/// A person is the only one who can say whether a line a write stopped at was a line the record should hold,
/// so the reason names the file,
/// the state,
/// and the line to add at the end of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whyNotWhole = (file: string, found: Wholeness): string => found === 'cut-short' ? `${file} does not end with a line feed ... add this line at the end of the file: ${RECORD_END}` : `${file} carries no mark of being whole ... add this line at the end of the file: ${RECORD_END}`;
/// ```
fn why_not_whole(
    file: &Path,
    found: Wholeness,
) -> String {
    return match found {
        Wholeness::CutShort => format!(
            "{} does not end with a line feed, so the last line a write left holds the characters it had written when it stopped (to repair it: remove that line if this record should not hold it, then add this line at the end of the file: {RECORD_END})",
            file.display()
        ),
        Wholeness::Unmarked => format!(
            "{} ends with a line feed and carries no mark of being whole, which is what a record a build before this one wrote looks like, so whether a write stopped exactly between two of its lines cannot be told (to repair it: look at its last line, remove it if the write cut it short, then add this line at the end of the file: {RECORD_END})",
            file.display()
        ),
    };
}

/// What:
/// `fn why_the_record_could_not_be_read(file: &Path, error: &std::io::Error) -> String` is the reason the read of the record
/// answered with,
/// and what a person can do about that reason.
/// Why:
/// The record is read as a regular file and never through a link,
/// so the read is refused for what is at the name and not only for what reading it would have given:
/// a link,
/// a folder,
/// a pipe,
/// a device and a socket are refused as they stand,
/// and no later pass reads them differently,
/// so a sentence that sends a person to read the file again sends them nowhere (issue 6866).
/// What is at the name is what those kinds differ in,
/// and the kernel answers that without following it,
/// so one question is asked before the sentence is chosen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whyTheRecordCouldNotBeRead = (file: string, error: Error): string => { const at = lstatSync(file, { throwIfNoEntry: false })?.fileType(); if (at?.isSymbolicLink()) return `${file} is a symbolic link, ...`; if (at?.isDirectory()) return `${file} is a folder, ...`; if (at?.isFile()) return whyARegularFileCouldNotBeRead(file, error); if (at !== undefined) return `${file} is not a regular file but a pipe, a device or a socket, ...`; return `${file} could not be read (${error}), ...`; };
/// ```
fn why_the_record_could_not_be_read(
    file: &Path,
    error: &std::io::Error,
) -> String {
    // What: `at_the_name` is the kernel's own answer about the entry at the record's name, read without following a link, or
    // `None` when even that could not be answered.
    // Why: the entry's kind is the one fact the read's error does not carry for a folder, a pipe, a device and a socket, which
    // all answer one refusal the reader writes itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const atTheName = lstatSync(file, { throwIfNoEntry: false })?.fileType()
    // ```
    let at_the_name: Option<std::fs::FileType> =
        std::fs::symlink_metadata(file).ok().map(|entry| {
            return entry.file_type();
        });
    return match at_the_name {
        // What: a symbolic link at the name is refused by the open that may not follow it, and the file it leads to may be one a
        // person can read.
        // Why: this is the kind the issue reports: the file can be read, and the pass refuses it for what it is, so the sentence
        // says what to do with the text the link leads to rather than sending a person to read it again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // at?.isSymbolicLink() => `${file} is a symbolic link, ... copy its text into a file at the name and take the link away ...`
        // ```
        Some(the_kind_of_the_entry) if the_kind_of_the_entry.is_symlink() => format!(
            "{} is a symbolic link, and this tool reads its record from a regular file at that name and never through a link (the file the link leads to may be one you can read: if it holds a record this tool wrote, copy its text into a file at the name and take the link away; if it holds no record this tool wrote, take the link away, and a pass with no record there writes a new one from the mount table it reads)",
            file.display()
        ),
        // What: a folder at the name holds no record, and the reader refuses it before reading anything.
        // Why: a folder is a state a person made by hand or a stray write left, so the sentence says to move it away rather than to
        // read it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // at?.isDirectory() => `${file} is a folder, ... move it away or remove it ...`
        // ```
        Some(the_kind_of_the_entry) if the_kind_of_the_entry.is_dir() => format!(
            "{} is a folder, and this tool reads its record from a regular file at that name (if the folder is not the record this tool wrote, move it away or remove it, and a pass with no record there writes a new one from the mount table it reads)",
            file.display()
        ),
        // What: a regular file is the one entry kind that can hold a record, so the reason is the read's own.
        // Why: a mode that refuses the read, bytes that are not text and a read that failed for a moment are three repairs, and
        // only the last of them is a pass that comes again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // at?.isFile() => whyARegularFileCouldNotBeRead(file, error)
        // ```
        Some(the_kind_of_the_entry) if the_kind_of_the_entry.is_file() => {
            why_a_regular_file_could_not_be_read(file, error)
        }
        // What: a pipe, a device or a socket is not a regular file, and the reader refuses it by the kind of the entry it opened.
        // Why: the three are refused for what they are as well, so the sentence names all three and says what a person does about
        // them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // at !== undefined => `${file} is not a regular file but a pipe, a device or a socket, ... move it away or remove it ...`
        // ```
        Some(_) => format!(
            "{} is not a regular file but a pipe, a device or a socket, and this tool reads its record from a regular file at that name (if what is at the name is not the record this tool wrote, move it away or remove it, and a pass with no record there writes a new one from the mount table it reads)",
            file.display()
        ),
        // What: the entry itself could not be looked at, so the answer is the read's error and the two things a person can look at.
        // Why: a folder on the way that is not a folder and a name too long are refused by every pass, and neither a removal nor a
        // mode is the repair, so the sentence names the file and the folders that lead to it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // undefined => `${file} could not be read (${error}), ... a record is a regular file of text at that name ...`
        // ```
        None => format!(
            "{} could not be read ({error}), and what is at that name could not be looked at either (look at the file and at the folders that lead to it: a record is a regular file of text at that name, and a pass with nothing there writes a new one from the mount table it reads)",
            file.display()
        ),
    };
}

/// What:
/// `fn why_a_regular_file_could_not_be_read(file: &Path, error: &std::io::Error) -> String` is the reason a regular file at the
/// record's name answered with,
/// and what a person can do about that reason.
/// Why:
/// Three states are left once the entry is a regular file,
/// and they are the three the read's own error tells apart:
/// a mode that refuses this user the read,
/// bytes that are not text,
/// and every other failure of the read,
/// which is the state of the moment a process out of descriptors is in
/// and the state a file system's input error or a stale network file handle is in,
/// which no pass is known to recover from
/// (L-2 of the second-pass read of `0.1.5-alpha.31`).
/// The first two are the file's own state,
/// which a person changes once,
/// and the third asks nothing of a person while it lasts,
/// so its sentence says what this pass left and what a repeat of the same line means,
/// and promises no read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whyARegularFileCouldNotBeRead = (file: string, error: Error): string => { if (error.kind === 'permission-denied') return `${file} is a regular file this user may not read, ...`; if (error.kind === 'invalid-data') return `${file} holds bytes that are not text, ...`; return `${file} could not be read (${error}), ... the next pass reads that file again ...`; };
/// ```
fn why_a_regular_file_could_not_be_read(
    file: &Path,
    error: &std::io::Error,
) -> String {
    return match error.kind() {
        // What: a mode that refuses this user the read is a property of the file, and the trace of the read is what says so.
        // Why: the record is this account's own inside this account's state directory, so a pass elsewhere reads nothing, and the
        // repair is a mode or a removal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // 'permission-denied' => `${file} is a regular file this user may not read (make it readable by you ...)`
        // ```
        std::io::ErrorKind::PermissionDenied => format!(
            "{} is a regular file this user may not read (make it readable by you if it is the record this tool wrote, or move it away, and a pass with no record there writes a new one from the mount table it reads)",
            file.display()
        ),
        // What: bytes that are not UTF-8 are the one `InvalidData` this reader answers, because it is the one reader of a record
        // that takes no bound on the length it reads.
        // Why: a record of this tool is text, so a file of bytes no pass wrote is a file to take away and not to read again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // 'invalid-data' => `${file} holds bytes that are not text (move it away or remove it ...)`
        // ```
        std::io::ErrorKind::InvalidData => format!(
            "{} holds bytes that are not text, and every record this tool writes is text (move it away or remove it, and a pass with no record there writes a new one from the mount table it reads)",
            file.display()
        ),
        // What: every other failure of a read of a regular file: a process out of descriptors, a file system's input error, a stale
        // network file handle and every number like them.
        // Why: the next pass opens the same file again, so nothing is asked of a person while the failure lasts, and the sentence
        // may not promise that the next pass reads a file that stays unreadable, so it says what a repeat of the same line means
        // (L-2 of the second-pass read of `0.1.5-alpha.31`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // _ => `${file} could not be read (${error}), which is a failure of the read rather than of the entry at that name (this pass leaves it exactly as it was, and the next pass opens that file again: a later pass that prints this same line is the sign to look at that file)`
        // ```
        _ => format!(
            "{} could not be read ({error}), which is a failure of the read rather than of the entry at that name (this pass leaves it exactly as it was, and the next pass opens that file again: a later pass that prints this same line is the sign to look at that file)",
            file.display()
        ),
    };
}

/// What:
/// `pub(super) fn a_record_that_carries_no_mark_is_read_as_whole() -> bool` is this version's answer about a text
/// that ends with a line feed and whose last line is not the mark of a whole record.
/// Why:
/// Two files have that text and nothing inside them tells them apart:
/// a whole record an older release wrote,
/// which carries no mark because no older release wrote one,
/// and a file a write a power loss stopped exactly between two lines,
/// which lost a line and every mount point below it.
/// The three answers,
/// and what the first pass after an upgrade does with one:
/// read the lines and leave the file as it is (nothing is asked of a person,
/// and a cut record's lost lines leave the rule at once and for good);
/// read nothing,
/// write nothing,
/// keep every absence open on the record's account and say why (no wrong removal is possible,
/// and every account that ran an older release must add one line by hand before the mount rule weighs anything);
/// read the lines and write the file again with the mark (nothing is asked of a person,
/// and a cut record loses the same lines the first answer loses,
/// with the file saying it is whole from then on).
/// The answer taken is the third:
/// the second closes more,
/// and it is the answer to take in the round that makes the crate's own tests stop resting on this account's record,
/// because with the second a run at the crate's suite measured 1377 tests run,
/// 1329 passed and 48 failed:
/// 47 of them judge a fixture's absence against this account's own record of the mount points a pass saw,
/// and the 48th is this round's control of the choice.
/// What stays open is the line a write stopped at before this version ran:
/// it is gone from the file,
/// and the mark this pass writes says the rest of it was written whole.
/// The guarantee this function buys is the one after that pass:
/// from then on the file ends with the mark,
/// and a write that stops in it leaves a text that ends without it.
/// A different answer is this function's return,
/// because the reader sets `Record.unmarked` from it and `remember` writes the mark when that is set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aRecordThatCarriesNoMarkIsReadAsWhole = (): boolean => true;
/// ```
pub(super) fn a_record_that_carries_no_mark_is_read_as_whole() -> bool {
    return true;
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
/// A text that is no whole record takes the same direction,
/// because a folder read out of a text a write cut is a folder no pass saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readApart = (state: string | undefined): Record => { if (state === undefined) return { points: new Set(), stamped: false, unmarked: false, unread: undefined }; const file = join(state, MOUNT_RECORD_FILE_NAME); try { const text = readFileSync(file, 'utf8'); const found = notWhole(text); if (found === undefined) { const [points, stamped] = mountPointsNamed(text); return { points, stamped, unmarked: false, unread: undefined }; } if (found === 'unmarked' && aRecordThatCarriesNoMarkIsReadAsWhole()) { const [points, stamped] = mountPointsNamed(text); return { points, stamped, unmarked: true, unread: undefined }; } return { points: new Set(), stamped: false, unmarked: false, unread: whyNotWhole(file, found) }; } catch (error) { const unread = error.code === 'ENOENT' ? undefined : whyTheRecordCouldNotBeRead(file, error); return { points: new Set(), stamped: false, unmarked: false, unread }; } };
/// ```
pub(super) fn read_apart(state: Option<&Path>) -> Record {
    let Some(directory) = state else {
        return Record::default();
    };
    let file = directory.join(MOUNT_RECORD_FILE_NAME);
    let text = match crate::lean_text::read_unlinked_regular_file(&file) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Record::default(),
        Err(error) => {
            return Record {
                unread: Some(why_the_record_could_not_be_read(&file, &error)),
                ..Record::default()
            };
        }
    };
    let unmarked = match not_whole(&text) {
        None => false,
        Some(Wholeness::Unmarked) if a_record_that_carries_no_mark_is_read_as_whole() => true,
        Some(found) => {
            return Record {
                unread: Some(why_not_whole(&file, found)),
                ..Record::default()
            };
        }
    };
    // What: an earlier format still protects mount points but cannot authorize retirement.
    // Why: an interrupted write could leave a comment beside the wrong line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const observations = legacy ? new Map() : readObservations(text)
    // ```
    let (points, stamped) = mount_points_named(&text);
    let observations = if stamped || unmarked {
        BTreeMap::new()
    } else {
        confirmed::recorded(&text)
    };
    // Reads the pool lines beside the mount lines.
    let pools: BTreeMap<PathBuf, String> = recorded_pools(&text);
    return Record {
        points,
        observations,
        pools,
        stamped,
        unmarked,
        unread: None,
    };
}

/// What:
///     `fn recorded_pools` reads the `# zfs-pool NAME` comment below a mount line.
///     `&str` borrows the record's text and
///     `BTreeMap` is a sorted `Map` from mount point to pool.
/// Why:
///     A pool that is not imported is listed nowhere,
///     so only an earlier pass can say that a mount point was on it.
///     An older
///     release reads the mount lines alone and drops the comments when it writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordedPools(text: string): Map<string, string>
/// ```
fn recorded_pools(text: &str) -> BTreeMap<PathBuf, String> {
    let mut pools: BTreeMap<PathBuf, String> = BTreeMap::new();
    // `Option<&str>` is the mount line the comments belong to, or nothing before the first.
    let mut point: Option<&str> = None;
    for line in text.lines() {
        // `strip_prefix` answers the rest of the line when it starts so; `Some(..)` remembers it.
        if let Some(named) = line.strip_prefix(MOUNT_LINE_PREFIX) {
            point = Some(named);
        } else if let Some(pool) = line.strip_prefix(POOL_LINE_PREFIX)
            && let Some(named) = point
        {
            // `PathBuf::from` and `to_owned` copy the two texts into the map.
            pools.insert(PathBuf::from(named), pool.to_owned());
        }
    }
    return pools;
}

/// Exercise the ordinary mount record without any Git evidence.
#[cfg(test)]
pub(super) fn remember(
    state: Option<&Path>,
    mounted: &[PathBuf],
) -> Vec<String> {
    return remember_in(state, mounted, None, None);
}

/// The rule that takes a mount point out of the record.
use super::forgetting_a_mount_point as forgetting;

/// Collect live observations while preserving the mount writer's single entry point.
pub(super) use confirmed::remember_for_run;

/// What:
///  Keep each mount and any exact confirmation together in one staged write.
/// Why:
///  Only a newly added mount can gain evidence.
///  An old line might protect a different filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const retired = reconcile(record, live)
/// if (changed) saveTogether(record)
/// ```
fn remember_in(
    state: Option<&Path>,
    mounted: &[PathBuf],
    facts: Option<&confirmed::Observations<'_>>,
    computer: Option<&forgetting::Computer<'_>>,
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
    // let changed = record.stamped || record.unmarked
    // ```
    let mut changed: bool = record.stamped || record.unmarked;
    // What: `points` is the record's own set, written again by this pass, and `added` counts the folders this pass is
    // the first to name.
    // Why: the count is what decides whether the file has to be written at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const points = record.points; let added = 0
    // ```
    let mut points: BTreeSet<PathBuf> = record.points;
    let mut observations = record.observations;
    let previous = observations.len();
    let mut pools = record.pools;
    // `clone` copies both, to compare after the pass has worked on them.
    let before: (BTreeSet<PathBuf>, BTreeMap<PathBuf, String>) = (points.clone(), pools.clone());
    // `map_or(&[], ..)` is the mount table's rows, or none when this call was given no observation.
    let lines = facts.map_or(&[][..], |found| return found.lines);
    // What: keep proposed retirements and skipped mounts in the same report.
    // Why: a dry run can have something to tell the user even when no file needs rewriting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notes: string[] = []
    // ```
    let mut notes: Vec<String> = Vec::new();
    let retired = facts
        .map(|found| return found.reconcile(&mut observations, &mut points, &mut notes))
        .unwrap_or_default();
    changed |= observations.len() != previous;
    let mut added: usize = 0;
    for point in mounted {
        if !point.is_dir() || forgetting::is_a_snapshot_folder(point, lines) {
            continue;
        }
        // What: `match` on what the mount table says the pool is.
        // Why: the line keeps the pool it was last seen on, and loses it when something else is mounted there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // pool ? pools.set(point, pool) : pools.delete(point)
        // ```
        if lines.iter().any(|line| return line.point == *point) {
            match forgetting::pool_mounted_at(point, lines) {
                Some(pool) => pools.insert(point.clone(), pool),
                None => pools.remove(point),
            };
        }
        // What: `why_not_one_line(point)` is the reason this folder cannot be one line of the record, and nothing when it can.
        // Why: such a folder is not added at all, so it neither makes this pass write the record nor names a folder the reader
        // would cut in two.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const why = whyNotOneLine(point); if (why !== undefined) { notes.push(`mount record: ${point} ${why}, ...`); continue }
        // ```
        if let Some(why) = why_not_one_line(point) {
            // What: `{point:?}` is the path in Rust's own quoted form, which writes a line feed as `\n` and a carriage
            // return as `\r` and a byte that is not UTF-8 as `\xNN`.
            // Why: the note is one line, and a raw path would put the very character the record cannot hold into the line
            // that says the record cannot hold it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // notes.push(`mount record: ${JSON.stringify(point)} ${why}, ...`)
            // ```
            notes.push(format!(
                "mount record: {point:?} {why}, so it is not written into the record; a file system unmounted from it later is a folder this tool will not know, and what lies under it will read as gone"
            ));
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
            if let Some(observation) = facts.and_then(|found| return found.observe(point)) {
                observations.insert(point.clone(), observation);
            }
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
    // Forgets what nothing can mount again, when this pass was given the questions to ask.
    if let (Some(found), Some(asked)) = (facts, computer) {
        forgetting::forget_what_nothing_can_mount(
            &mut points,
            &pools,
            found.lines,
            asked,
            found.dry_run,
            &mut notes,
        );
    }
    // `!=` compares the sets and maps by what they hold.
    changed = changed || points != before.0 || pools != before.1;
    if !changed {
        // What: `notes` is the tail expression here, so a pass that writes nothing still says which folders the record cannot
        // hold.
        // Why: the note is owed whether or not the file had to be written.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return notes
        // ```
        return notes;
    }
    return match crate::lean_progress::save_staged(
        directory,
        MOUNT_RECORD_FILE_NAME,
        &record_text(&points, &observations, &pools),
    ) {
        // What: `Ok(())` is the success variant of `Result`, holding the unit value.
        // Why: the record was written, so a person needs no line about it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return []
        // ```
        Ok(()) => {
            for point in retired {
                notes.push(format!(
                    "mount record: retired {point:?} after Git confirmed destruction of this exact clone. This pass keeps its starting mount list. The next pass reads the change."
                ));
            }
            notes
        }
        // What: `Err(why)` is the failure variant, holding the reason the staging file could not be written.
        // Why: a record that could not be kept is a file system the next pass will not know, and silence would read as
        // though it had been kept.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [`mount record: ${why}, ...`]
        // ```
        Err(why) => {
            notes.push(format!(
                "mount record: {why}, so a file system unmounted from now on is a folder this tool will not know, and what lies under it will read as gone"
            ));
            notes
        }
    };
}

/// What:
/// `fn why_not_one_line(point: &Path) -> Option<&'static str>` is the reason a folder cannot stand on one line of the record,
/// and nothing when it can.
/// Why:
/// One mount point is one line,
/// and three shapes of a path break that:
/// a line feed ends the line the path is on,
/// so the reader keeps the part before it as another folder and drops the rest;
/// a carriage return before the line feed is what the reader of a line takes for the end of the line
/// (`str::lines`),
/// so a folder whose own last character is one loses it;
/// and a name that is not valid UTF-8 cannot be written into a file of text at all,
/// because a lossy copy would name a different folder.
/// None can be written as itself and read back,
/// and no escape is a folder `0.1.5-alpha.29` still reads:
/// that release reads an escaped line as a folder whose name holds the escape,
/// which is a folder no pass saw mounted.
/// So such a folder is left out of the record,
/// and the pass says so in one line,
/// with the path written so that the very character it cannot hold is not in that line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whyNotOneLine = (point: string): string | undefined => { if (point.includes('\n')) return 'holds a line feed'; if (point.endsWith('\r')) return 'ends with a carriage return'; return undefined }
/// ```
fn why_not_one_line(point: &Path) -> Option<&'static str> {
    // What: `named` is the folder as text, and a name that is not valid UTF-8 answers its own reason here.
    // Why: a record of text cannot hold such a name,
    // and the writer that left it out without a word would drop a mount point no pass could be told about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = point as string; if (named === undefined) return 'is not valid UTF-8, so no line of text can hold it'
    // ```
    let Some(named): Option<&str> = point.to_str() else {
        return Some("is not valid UTF-8, so no line of text can hold it");
    };
    // What: `named.contains('\n')` is whether the path holds a line feed anywhere.
    // Why: that character is where the reader ends the line, whatever stands after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (named.includes('\n')) return 'holds a line feed'
    // ```
    if named.contains('\n') {
        return Some("holds a line feed");
    }
    // What: `named.ends_with('\r')` is whether the path's own last character is a carriage return.
    // Why: the reader of a text takes a carriage return before a line feed for part of the line's end, so that character is
    // lost from the folder it belongs to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (named.endsWith('\r')) return 'ends with a carriage return'
    // ```
    if named.ends_with('\r') {
        return Some("ends with a carriage return");
    }
    // What: `None` is the absent variant of `Option`, and the tail expression, so a folder that can be one line answers nothing.
    // Why: the caller writes every folder that answers nothing.
    return None;
}

/// What:
/// `fn record_text(points: &BTreeSet<PathBuf>) -> String` is the record's whole text for these mount points.
/// Why:
/// The header says what the file is,
/// one line holds one mount point,
/// the last line says every line above it was written in one pass,
/// and a path that is not valid UTF-8 is left out because a lossy copy would name a different folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordText = (points: Set<string>): string => [HEADER, ...[...points].sort().filter((p) => isWellFormed(p)).map((p) => `${MOUNT_LINE_PREFIX}${p}`), RECORD_END, ''].join('\n');
/// ```
fn record_text(
    points: &BTreeSet<PathBuf>,
    observations: &BTreeMap<PathBuf, String>,
    pools: &BTreeMap<PathBuf, String>,
) -> String {
    // What: `text` is the file's text, opened with the header line.
    // Why: a person who opens the file reads what it is before the mount points.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = `${HEADER}\n`
    // ```
    let mut text: String = format!("{HEADER}\n");
    for point in points {
        // What: `why_not_one_line` is the reason this folder cannot stand on one line of the file, or nothing when it can.
        // Why: a line is a folder, and a folder the reader would cut is a folder no pass saw a file system mounted at.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const why = whyNotOneLine(point)
        // ```
        if why_not_one_line(point).is_some() {
            continue;
        }
        if let Some(named) = point.to_str() {
            text.push_str(&format!("{MOUNT_LINE_PREFIX}{named}\n"));
            if let Some(observation) = observations.get(point) {
                text.push_str(&format!("# {observation}\n"));
            }
            // The pool comment comes after the observation, which its reader looks for directly below the mount line.
            if let Some(pool) = pools.get(point) {
                text.push_str(&format!("{POOL_LINE_PREFIX}{pool}\n"));
            }
        }
    }
    // What: `RECORD_END` is the line a reader of this version requires at the end of the file.
    // Why: a write that stops inside or between the lines above leaves a text that does not end with it, and a record
    // an older release wrote carries no such line, so the one place the two differ is here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text += `${RECORD_END}\n`
    // ```
    text.push_str(&format!("{RECORD_END}\n"));
    return text;
}

/// The tests of the record.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "remembered_mount_points_tests.rs"]
mod remembered_mount_points_tests;
