//! What:
//! The reading of the two files that say what is mounted now and what a register declares should be mounted,
//! and the mount points each names.
//! Why:
//! The mount table (`/proc/self/mountinfo`) says what is mounted and never what is missing,
//! so it is only half the evidence a pass needs:
//! a mount point a register names and the table does not is a file system that is not mounted,
//! and a folder that is a mount point of the table now is a file system that is there.
//! This machine's `/etc/fstab` names no ZFS dataset (measured 2026-11-29:
//! `awk '$1 !~ /^#/ && NF >= 2 {print $2}' /etc/fstab` printed
//! `/boot` and `none`,
//! while `findmnt --target ~/.cargo/build` showed that folder is a `zfs` mount point of its own),
//! which is why the register is read for the sentence a line says and the empty folder is what decides.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type DeclaredMounts = { kind: 'names'; names: string[] } | { kind: 'not-read'; why: string };
//! export const declaredMounts = (text: string): DeclaredMounts
//! export const mountedMountPoints = (text: string): DeclaredMounts
//! ```

/// What:
/// `use std::path::PathBuf;` imports the owned path type a mount point is.
/// Why:
/// A register names a directory,
/// and the answer is those directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string
/// ```
use std::path::PathBuf;
/// What:
/// `pub enum DeclaredMounts` is what one file said:
/// the mount points it names,
/// or the reason it could not be read.
/// Why:
/// "This file names nothing here" and "this file could not be read" are two different answers,
/// and a pass that read the second as the first would report a mount as confirmed absent on no evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DeclaredMounts = { kind: 'names'; names: string[] } | { kind: 'not-read'; why: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DeclaredMounts {
    /// The mount points the file names.
    Names(
        /// Each mount point,
        /// as the file spells it and unescaped.
        Vec<PathBuf>,
    ),
    /// The file could not be read.
    NotRead(
        /// Why it could not be read.
        String,
    ),
}

/// What:
/// `pub fn declared_mounts(text: &str) -> DeclaredMounts` is the mount points a register of mounts names.
/// Why:
/// `/etc/fstab` is the file a boot of this kind of machine reads,
/// and a `zfs`,
/// `ext4` or `nfs` row names a directory a file system is meant to be at.
/// A row without a second field names no mount point and is skipped,
/// and a comment or a blank line is not a row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const declaredMounts = (text: string): DeclaredMounts => ({ kind: 'names', names: text.split('\n').filter((l) => l.trim() !== '' && !l.trimStart().startsWith('#')).map((l) => l.trim().split(/\s+/)[1]).filter((p) => p !== undefined).map(unescape) });
/// ```
pub fn declared_mounts(text: &str) -> DeclaredMounts {
    let mut names: Vec<PathBuf> = Vec::new();
    for line in text.lines() {
        let trimmed: &str = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some(point) = trimmed.split_whitespace().nth(1) else {
            continue;
        };
        names.push(PathBuf::from(unescaped(point)));
    }
    return DeclaredMounts::Names(names);
}

/// What:
/// `pub fn mounted_mount_points(text: &str) -> DeclaredMounts` is the mount points the mount table of this process names.
/// Why:
/// Each line of `/proc/self/mountinfo` is
/// `<id> <parent> <major>:<minor> <root> <mount point> <options> [optional fields] - <file system> <source> <super options>`
/// (`proc(5)`,
/// "`/proc/pid/mountinfo`"),
/// so the mount point is the fifth field and the rest of the line is not read.
/// The file is written by the kernel of this process's namespace,
/// so a mount another namespace holds is not in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mountedMountPoints = (text: string): DeclaredMounts => ({ kind: 'names', names: text.split('\n').filter((l) => l !== '').map((l) => l.split(' ')[4]).filter((p) => p !== undefined).map(unescape) });
/// ```
pub fn mounted_mount_points(text: &str) -> DeclaredMounts {
    let mut names: Vec<PathBuf> = Vec::new();
    for line in text.lines() {
        let Some(point) = line.split(' ').nth(4) else {
            continue;
        };
        if point.is_empty() {
            continue;
        }
        names.push(PathBuf::from(unescaped(point)));
    }
    return DeclaredMounts::Names(names);
}

/// What:
/// `pub(super) fn unescaped(field: &str) -> String` is one field of either file with the octal escapes both write undone.
/// Why:
/// A mount point whose name holds a space is written `\040` by both files
/// (`proc(5)`,
/// "`/proc/pid/mountinfo`";
/// `fstab(5)`),
/// so a reader that compared the escaped spelling with a path would find no mount point at a folder whose name holds a space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unescaped = (field: string): string => field.replace(/\\([0-7]{3})/g, (_, octal) => String.fromCharCode(parseInt(octal, 8)));
/// ```
pub(super) fn unescaped(field: &str) -> String {
    let bytes: &[u8] = field.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index: usize = 0;
    while index < bytes.len() {
        if bytes[index] == b'\\' && index + 4 <= bytes.len() {
            let octal: Option<u8> = std::str::from_utf8(&bytes[index + 1..index + 4])
                .ok()
                .filter(|digits| {
                    return digits.bytes().all(|digit| {
                        return (b'0'..=b'7').contains(&digit);
                    });
                })
                .map(|digits| {
                    return u8::from_str_radix(digits, 8).unwrap_or(bytes[index]);
                });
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

/// The tests of the two readings.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "declared_and_mounted_tests.rs"]
mod declared_and_mounted_tests;
