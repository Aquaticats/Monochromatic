//! What:
//! The file locks the kernel reports as held,
//! and whether one of them is held on a file inside a version directory.
//! Why:
//! A process can use a copy without running from it,
//! standing in it,
//! holding a descriptor open or mapping it:
//! opening a file in the copy and locking it is readable evidence that the process uses that copy,
//! and `/proc/locks` is the one table that reports the file every file lock is held on.
//! Only locks held now count:
//! a queued waiter line is a process waiting for a lock,
//! not one holding the file.
//! A lock table this run cannot read is no evidence of a held lock,
//! so it keeps nothing by itself.
//! The table's device numbers differ from a Btrfs file's own device number,
//! so a lock is matched by its inode alone:
//! a false match keeps a copy until that other lock ends where the other error deletes a copy a process is holding.
//! A caller imports from `what_the_running_processes_hold` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-held-locks.ts
//! export type HeldLock = { inode: number };
//! export function theHeldLocks(): HeldLock[];
//! export function aLockedFileLiesIn(directory: string, locks: HeldLock[]): boolean;
//! ```

/// Imports `fs` from `std`,
/// whose calls list a version directory and read `/proc/locks`.
use std::fs;
/// Imports the inode number of a file,
/// which is the number a lock's line names that is compared with a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statSync } from 'node:fs';
/// ```
use std::os::unix::fs::MetadataExt;
/// Imports the borrowed directory and the owned paths the walk over it keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// The path of the kernel's table of held file locks.
/// Why:
/// No other table or call reports every lock the kernel holds on this machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_KERNEL_LOCK_TABLE = '/proc/locks';
/// ```
const THE_KERNEL_LOCK_TABLE: &str = "/proc/locks";

/// What:
/// One lock the kernel reports as held:
/// the file's inode number.
/// Why:
/// The lock table names a file by device and inode and no path,
/// and a Btrfs file's own device number differs from the table's,
/// so the inode is what a file inside a version directory is compared against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeldLock = { inode: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::toolchain) struct HeldLock {
    /// The inode number of the locked file.
    pub(in crate::toolchain) inode: u64,
}

/// What:
/// Every file lock the kernel reports as held now.
/// Why:
/// The table is read once per pass and asked about each candidate;
/// a table this run cannot read answers no lock at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theHeldLocks(): HeldLock[] {
///   let text = '';
///   try { text = readFileSync('/proc/locks', 'utf8'); } catch { return []; }
///   return text.split('\n').filter((line) => !line.includes('->')).flatMap(parseLockLine);
/// }
/// ```
pub(in crate::toolchain) fn the_held_locks() -> Vec<HeldLock> {
    // What: the table's whole text, or nothing when this run may not read it.
    // Why: a missing or refused table is no evidence that any lock is held,
    //  and no lock keeps no copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(THE_KERNEL_LOCK_TABLE, 'utf8');
    // ```
    let text: String = match fs::read_to_string(THE_KERNEL_LOCK_TABLE) {
        Ok(found) => found,
        Err(_) => return Vec::new(),
    };
    // What: the locks this table reports, one for each held line.
    // Why: a line that cannot be parsed is no evidence of a lock on any file.
    let mut locks: Vec<HeldLock> = Vec::new();
    for line in text.lines() {
        // What: whether this line describes a held lock rather than a queued waiter.
        // Why: a waiter has not taken the lock, so its line is no evidence that a process holds the file.
        if line.split_ascii_whitespace().nth(1) == Some("->") {
            continue;
        }
        if let Some(lock) = one_lock_from_a_line(line) {
            locks.push(lock);
        }
    }
    return locks;
}

/// What:
/// The lock one line of `/proc/locks` names,
/// or nothing when the line does not hold the shape the kernel documents.
/// Why:
/// A line names its lock type,
/// its owner and then `major:minor:inode`;
/// a line of any other shape is no lock this run can compare with a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oneLockFromALine(line: string): HeldLock | undefined {
///   const fields = line.trim().split(/\s+/);
///   if (fields.length < 6) return undefined;
///   const [majorHex, minorHex, inode] = fields[5].split(':');
///   return { major: parseInt(majorHex, 16), minor: parseInt(minorHex, 16), inode: Number(inode) };
/// }
/// ```
fn one_lock_from_a_line(line: &str) -> Option<HeldLock> {
    // What: the whitespace-separated fields of this line.
    // Why: the file identity is the sixth field, which only a line long enough can have.
    let fields: Vec<&str> = line.split_ascii_whitespace().collect();
    // What: the file identity field, which is the sixth of the kernel's format.
    // Why: a line shorter than that names no file this run could compare with a copy.
    let identity: &str = fields.get(5)?;
    let mut parts = identity.split(':');
    let major_part: &str = parts.next()?;
    let minor_part: &str = parts.next()?;
    let inode_part: &str = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    // What: whether the device's major and minor halves are hexadecimal numbers the table documents.
    // Why: a line of another shape is no lock this run can compare with a file.
    u32::from_str_radix(major_part, 16).ok()?;
    u32::from_str_radix(minor_part, 16).ok()?;
    // What: the inode number, written in decimal.
    // Why: the table prints the inode in decimal and no other number identifies the file.
    let inode_number: u64 = inode_part.parse().ok()?;
    return Some(HeldLock {
        inode: inode_number,
    });
}

/// What:
/// Whether any of `locks` is held on a file or folder inside `directory`.
/// Why:
/// A lock held on a file in a copy is readable evidence that a process uses that copy,
/// and the lock table names only the file's inode,
/// so the copy is walked once to find a file that inode names.
/// A directory or entry this run cannot read is skipped:
/// an entry nobody can stat is no evidence of a lock either way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aLockedFileLiesIn(directory: string, locks: HeldLock[]): boolean {
///   if (locks.length === 0) return false;
///   const pending = [directory];
///   while (pending.length > 0) {
///     const path = pending.pop()!;
///     if (aPathIsLocked(path, locks)) return true;
///     const entries = readdirSync(path, { withFileTypes: true });
///     for (const entry of entries) {
///       const child = join(path, entry.name);
///       if (entry.isDirectory()) pending.push(child);
///       else if (aPathIsLocked(child, locks)) return true;
///     }
///   }
///   return false;
/// }
/// ```
pub(in crate::toolchain) fn a_locked_file_lies_in(
    directory: &Path,
    locks: &[HeldLock],
) -> bool {
    // What: no lock at all means no copy can be kept by one.
    // Why: walking a directory for a lock that does not exist answers nothing.
    if locks.is_empty() {
        return false;
    }
    // What: the directories still to walk, starting with the copy itself.
    // Why: every file of the copy can carry a lock, including one in a nested folder.
    let mut pending: Vec<PathBuf> = vec![directory.to_path_buf()];
    while let Some(current) = pending.pop() {
        // What: whether the directory itself is locked.
        // Why: a process can lock a folder as well as a file inside it.
        if a_path_is_locked(&current, locks) {
            return true;
        }
        // What: the entries of this directory, or nothing when this run cannot list it.
        // Why: a directory that cannot be listed gives no evidence about its files,
        //  and the rest of the copy is still judged.
        let entries = match fs::read_dir(&current) {
            Ok(found) => found,
            Err(_) => continue,
        };
        for listed in entries.flatten() {
            // What: the path of one entry of this directory.
            // Why: a file's inode is read from its path.
            let path: PathBuf = listed.path();
            // What: the entry's type without following a symbolic link.
            // Why: a symbolic link named by a copy is not a folder to descend into,
            //  and following one could walk outside the copy or loop.
            let kind = match listed.file_type() {
                Ok(found) => found,
                Err(_) => continue,
            };
            if kind.is_dir() {
                pending.push(path);
                continue;
            }
            // What: whether a non-folder entry is the file a lock names.
            // Why: reading the entry's own metadata follows a symbolic link to the file it names,
            //  which is the file a lock on it holds.
            if a_path_is_locked(&path, locks) {
                return true;
            }
        }
    }
    return false;
}

/// What:
/// Whether the file at `path` is the file any of `locks` names.
/// Why:
/// A lock names an inode,
/// and a path whose file has that inode is the locked file;
/// the device is left out because a Btrfs file's own device differs from the lock table's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aPathIsLocked(path: string, locks: HeldLock[]): boolean {
///   const metadata = statSync(path, { throwIfNoEntry: false });
///   if (metadata === undefined) return false;
///   return locks.some((lock) => lock.inode === metadata.ino);
/// }
/// ```
fn a_path_is_locked(
    path: &Path,
    locks: &[HeldLock],
) -> bool {
    // What: the file's metadata, or nothing when the path is gone or cannot be read.
    // Why: a file nobody can stat is no evidence that a lock is held on it.
    let metadata = match fs::metadata(path) {
        Ok(found) => found,
        Err(_) => return false,
    };
    // What: the file's own inode number.
    // Why: `/proc/locks` and `stat` report different device numbers for a Btrfs subvolume,
    //  so the inode alone is the conservative comparison.
    let file_inode: u64 = metadata.ino();
    for lock in locks {
        if lock.inode == file_inode {
            return true;
        }
    }
    return false;
}

/// What:
/// The lock a control builds for the file at `path`,
/// with the inode that file has now.
/// Why:
/// A control of the held-lock evidence names a file of its own copy
/// and the lock a process holding that file would show in the kernel's table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aLockOn(path: string): HeldLock { const s = statSync(path); return { inode: s.ino }; }
/// ```
#[cfg(test)]
pub(in crate::toolchain) fn a_lock_on(path: &Path) -> Option<HeldLock> {
    // What: the file's metadata, or nothing when the file cannot be read.
    // Why: a control that names no file has no lock to name either.
    let metadata = fs::metadata(path).ok()?;
    return Some(HeldLock {
        inode: metadata.ino(),
    });
}

/// The unit tests of the lock parser and the inode question,
/// one of them holding a real lock on a scratch file.
#[cfg(test)]
#[path = "the_held_locks_tests.rs"]
mod tests;
