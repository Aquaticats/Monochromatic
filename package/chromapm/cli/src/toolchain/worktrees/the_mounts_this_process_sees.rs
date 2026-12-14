//! What:
//! The mount points of the file systems mounted in this process's namespace,
//! read from `/proc/self/mountinfo`.
//! Why:
//! The one state the machine-wide lock's absence cannot be told from by reading the folder is a mount point whose
//! file system is not mounted:
//! the folder stays behind as an ordinary directory and every path below it answers "no such file or directory".
//! The mount table is the fact that closes the other side of that state:
//! a folder the table names is a file system that is there now,
//! so a lock missing from a folder the table names is a lock that is not on that file system,
//! whatever a person wrote into the empty mount point while the file system was away.
//! A folder the table names above the lock's own folder is the weaker fact:
//! that file system holds a tree of its own,
//! which can be missing the folder the lock was read in,
//! so the rule asks the record of locks read or written before it rests on that answer
//! (L-6 of the second-pass read of `0.2.7-alpha.30`).
//! It is read here rather than through `findmnt`,
//! which reads these same bytes and adds a process start.
//! The kernel writes this file for the process's own namespace
//! (`proc_pid_mountinfo(5)`),
//! so a mount another namespace holds is not in it,
//! and a machine without the file is a machine where no folder can be qualified,
//! which is the answer that keeps what it cannot prove unwanted.
//! A caller imports from `worktrees` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const MOUNT_INFO = '/proc/self/mountinfo'
//! type TheMountsThisProcessSees = { kind: 'names'; points: Set<string> } | { kind: 'could-not-be-read'; why: string }
//! const read = (): TheMountsThisProcessSees => ...
//! ```

/// Imports the sorted set the mount points are kept in.
use std::collections::BTreeSet;
/// Imports the borrowed and owned path types a mount point is named by.
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// The file the kernel writes the mounted file systems of this process's namespace into.
/// Why:
/// It is the only place a program without privilege reads what is mounted now,
/// and it costs one file read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOUNT_INFO = '/proc/self/mountinfo'
/// ```
const MOUNT_INFO: &str = "/proc/self/mountinfo";

/// What:
/// The field of a mountinfo line that holds the mount point,
/// counted from zero.
/// Why:
/// A line is `<id> <parent> <major>:<minor> <root> <mount point> <options> [optional fields] - <file system>
/// <source> <super options>` (`proc_pid_mountinfo(5)`),
/// so the mount point is the fifth,
/// and the optional fields before the `-` cannot move it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOUNT_POINT_FIELD = 4
/// ```
const MOUNT_POINT_FIELD: usize = 4;

/// What:
/// What this process's mount table says:
/// the mount points it names,
/// or the reason it could not be read.
/// Why:
/// "Nothing is mounted at that folder" and "this run could not ask what is mounted" are different answers,
/// and a run that read the second as the first would take a live file system for an absent one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheMountsThisProcessSees = { kind: 'names'; points: Set<string> } | { kind: 'could-not-be-read'; why: string }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::toolchain::worktrees) enum TheMountsThisProcessSees {
    /// Every mount point of the file systems mounted now.
    Names(
        /// The mount points,
        /// with the octal escapes both files write undone.
        BTreeSet<PathBuf>,
    ),
    /// The table could not be read.
    CouldNotBeRead(
        /// The file and the system's own words for why.
        String,
    ),
}

/// What:
/// The mount points mounted in this process's namespace now.
/// Why:
/// The rule that decides what a missing machine-wide lock means asks one question of the folder above it,
/// and this is the answer to "is a file system mounted there".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = (): TheMountsThisProcessSees => { try { return { kind: 'names', points: mountPointsNamed(readFileSync(MOUNT_INFO, 'utf8')) }; } catch (error) { return { kind: 'could-not-be-read', why: `${MOUNT_INFO}: ${error}` }; } }
/// ```
pub(in crate::toolchain::worktrees) fn read() -> TheMountsThisProcessSees {
    let text: String = match std::fs::read_to_string(Path::new(MOUNT_INFO)) {
        Ok(text) => text,
        Err(error) => {
            return TheMountsThisProcessSees::CouldNotBeRead(format!("{MOUNT_INFO}: {error}"));
        }
    };
    return TheMountsThisProcessSees::Names(the_mount_points_named(&text));
}

/// What:
/// The mount points a mountinfo text names.
/// Why:
/// One line is one mounted file system,
/// and the line's fifth field is where it is mounted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mountPointsNamed = (text: string): Set<string> => new Set(text.split('\n').filter((line) => line !== '').map((line) => line.split(' ')[MOUNT_POINT_FIELD]).filter((point) => point !== undefined && point !== '').map(unescaped))
/// ```
fn the_mount_points_named(text: &str) -> BTreeSet<PathBuf> {
    let mut points: BTreeSet<PathBuf> = BTreeSet::new();
    for line in text.lines() {
        let Some(point) = line.split(' ').nth(MOUNT_POINT_FIELD) else {
            continue;
        };
        if point.is_empty() {
            continue;
        }
        points.insert(PathBuf::from(unescaped(point)));
    }
    return points;
}

/// What:
/// One field of the mount table with its octal escapes undone.
/// Why:
/// A mount point whose name holds a space is written `\040` (`proc(5)`),
/// so a reader that compared the escaped spelling with a path would find no mount point at a folder whose name holds
/// a space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unescaped = (field: string): string => field.replace(/\\([0-7]{3})/g, (_, octal) => String.fromCharCode(parseInt(octal, 8)))
/// ```
fn unescaped(field: &str) -> String {
    let bytes: &[u8] = field.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index: usize = 0;
    while index < bytes.len() {
        if bytes[index] == b'\\' && index + 4 <= bytes.len() {
            let digits: Option<&str> = std::str::from_utf8(&bytes[index + 1..index + 4]).ok();
            let octal: Option<u8> = digits
                .filter(|three| {
                    return three
                        .bytes()
                        .all(|digit| return (b'0'..=b'7').contains(&digit));
                })
                .and_then(|three| return u8::from_str_radix(three, 8).ok());
            if let Some(byte) = octal {
                out.push(byte);
                index += 4;
                continue;
            }
        }
        out.push(bytes[index]);
        index += 1;
    }
    return String::from_utf8_lossy(&out).into_owned();
}

/// The tests of the mount table reader.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "the_mounts_this_process_sees_tests.rs"]
mod the_mounts_this_process_sees_tests;
