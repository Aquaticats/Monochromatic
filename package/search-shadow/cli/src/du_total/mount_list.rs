//! What:
//! Reads the process's own mount list from `/proc/self/mountinfo`,
//! decodes the octal escapes the kernel writes in a mount point path,
//! and classifies each mount's file-system type as one whose used-byte count describes its own tree
//! or one that must be walked.
//! Why:
//! It finds every file-system root below an operand without walking a folder,
//! and asks the system rather than naming any path of a workstation;
//! the type list is the kernel-source-backed guard that keeps a shared-storage file system
//! (overlay,
//! FUSE,
//! Btrfs subvolumes,
//! unknown types) out of the statvfs answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // mount-list.ts
//! export function readsMountPoints(): MountEntry[] { ... }
//! ```

/// Imports `OsStringExt`,
/// the trait that builds an owned operating-system text from raw bytes,
/// so a mount point whose label is not valid UTF-8 is kept exactly.
use std::os::unix::ffi::OsStringExt;

/// Imports `HashMap`,
/// the unordered map type whose sibling `BTreeMap` keeps order (not needed here);
/// it maps each mount point path to its position so a repeated path replaces its entry in one pass.
use std::collections::HashMap;

/// Imports the file-system module for reading the mount list.
use std::fs;

/// Imports `io` for the error type the system reader answers with.
use std::io;

/// Imports the owned path type for a decoded mount point.
use std::path::PathBuf;

/// What:
/// `pub(crate) struct MountEntry` is one line of the mount list that matters here:
/// the mount point's path,
/// whether that mount is the root of a file system of its own
/// (its root field is `/`),
/// as opposed to a bind mount or Btrfs subvolume mount with a non-`/` root field,
/// the kernel's file-system type name from the line's `-` separator,
/// and the mount source field after it.
/// Why:
/// Only a whole file system whose type counts its own tree may replace a walk;
/// a bind mount or Btrfs subvolume mount stays in the walk or is skipped when its source is already counted;
/// the source identifies a Btrfs subvolume mount of the same file system as its top mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MountEntry = { path: string; wholeFilesystem: boolean; filesystemType: string; source: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MountEntry {
    /// The decoded mount point path.
    pub path: PathBuf,
    /// Whether the mount's own root field is `/`.
    pub whole_filesystem: bool,
    /// The file-system type field after the line's `-` separator (`tmpfs`,
    /// `ext4`,
    /// `zfs`,
    /// `overlay`, ...).
    pub filesystem_type: String,
    /// The mount source field after the type (`/dev/loop3`,
    /// `tmpfs`,
    /// a dataset name, ...).
    pub source: String,
}

/// What:
/// `const TYPES_COUNTING_OWN_BLOCKS` names the file-system types whose `f_blocks - f_bfree` counts the bytes
/// of the mounted tree itself.
/// Why:
/// Each type here rests on its kernel source or a measurement recorded in
/// `doc/du-total-from-the-filesystem.md`;
/// every type not on either list is walked so a shared-storage file system is never answered from another disk's
/// used bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TYPES_COUNTING_OWN_BLOCKS = ['ext2', 'ext3', 'ext4', 'xfs', 'zfs', 'tmpfs', 'f2fs', 'vfat', 'exfat', 'ntfs3', 'squashfs', 'erofs', 'udf'];
/// ```
const TYPES_COUNTING_OWN_BLOCKS: &[&str] = &[
    "ext2", "ext3", "ext4", "xfs", "zfs", "tmpfs", "f2fs", "vfat", "exfat", "ntfs3", "squashfs",
    "erofs", "udf", "btrfs",
];

/// What:
/// `const TYPES_WITH_NO_BLOCKS_OF_ITS_OWN` names the virtual file-system types that report zero blocks in `statvfs`
/// (`simple_statfs` or a kernfs mount),
/// so their used-byte answer is 0.
/// Why:
/// Answering 0 from `statvfs` matches the entries' zero allocated blocks and avoids walking a kernel view;
/// any type not on either list,
/// such as `devtmpfs`,
/// is walked because its block figure is not its tree's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TYPES_WITH_NO_BLOCKS_OF_ITS_OWN = ['proc', 'sysfs', 'cgroup', 'cgroup2', 'devpts', 'securityfs', 'debugfs', 'tracefs', 'configfs', 'pstore', 'bpf', 'fusectl', 'mqueue', 'autofs', 'binfmt_misc'];
/// ```
const TYPES_WITH_NO_BLOCKS_OF_ITS_OWN: &[&str] = &[
    "proc",
    "sysfs",
    "cgroup",
    "cgroup2",
    "devpts",
    "securityfs",
    "debugfs",
    "tracefs",
    "configfs",
    "pstore",
    "bpf",
    "fusectl",
    "mqueue",
    "autofs",
    "binfmt_misc",
];

/// What:
/// `pub(crate) fn filesystem_counts_its_own_tree(filesystem_type: &str) -> bool` answers whether a mount of that
/// type may contribute its `statvfs` used bytes instead of a walk.
/// Why:
/// One decision serves the root test,
/// the nested-mount lists and the walk,
/// so overlay,
/// FUSE,
/// Btrfs and every unknown type are walked everywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filesystemCountsItsOwnTree(type: string): boolean {
///   return TYPES_COUNTING_OWN_BLOCKS.includes(type) || TYPES_WITH_NO_BLOCKS_OF_ITS_OWN.includes(type);
/// }
/// ```
pub(crate) fn filesystem_counts_its_own_tree(filesystem_type: &str) -> bool {
    return TYPES_COUNTING_OWN_BLOCKS.contains(&filesystem_type)
        || TYPES_WITH_NO_BLOCKS_OF_ITS_OWN.contains(&filesystem_type);
}

/// What:
/// `pub(crate) fn decode_mount_path(field: &str) -> PathBuf` decodes the octal escapes the kernel writes in a mount point
/// (`\040` for a space,
/// `\011` for a tab,
/// `\012` for a newline and `\134` for a backslash).
/// Why:
/// A folder whose name holds a space or another of those bytes is one mount point,
/// and comparing the escaped text to a real path would never match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeMountPath(field: string): string {
///   const bytes: number[] = [];
///   for (let i = 0; i < field.length; i++) {
///     if (field[i] === '\\' && /[0-7]{3}/.test(field.slice(i + 1, i + 4))) { bytes.push(parseInt(field.slice(i + 1, i + 4), 8)); i += 3; }
///     else bytes.push(field.charCodeAt(i));
///   }
///   return Buffer.from(bytes).toString();
/// }
/// ```
pub(crate) fn decode_mount_path(field: &str) -> PathBuf {
    // What:     `bytes` collects the decoded raw bytes; the field is kernel text, so each unescaped character is one
    //           byte of the path it names.
    // Why:      Building bytes and then an `OsString` keeps a path whose byte is not valid text intact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes: number[] = [];
    // ```
    let mut bytes: Vec<u8> = Vec::new();
    let field_bytes: &[u8] = field.as_bytes();
    let mut index: usize = 0;
    while index < field_bytes.len() {
        if field_bytes[index] == b'\\'
            && index + 3 < field_bytes.len()
            && field_bytes[index + 1].is_ascii_digit()
            && field_bytes[index + 1] < b'8'
            && field_bytes[index + 2] >= b'0'
            && field_bytes[index + 2] < b'8'
            && field_bytes[index + 3] >= b'0'
            && field_bytes[index + 3] < b'8'
        {
            // What:     Three octal digits after a backslash name one byte.
            // Why:      This is the kernel's own escape in `/proc/self/mountinfo`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const value = (d1 - 48) * 64 + (d2 - 48) * 8 + (d3 - 48);
            // ```
            let value: u8 = (field_bytes[index + 1] - b'0') * 64
                + (field_bytes[index + 2] - b'0') * 8
                + (field_bytes[index + 3] - b'0');
            bytes.push(value);
            index += 4;
            continue;
        }
        bytes.push(field_bytes[index]);
        index += 1;
    }
    return PathBuf::from(std::ffi::OsString::from_vec(bytes));
}

/// What:
/// `pub(crate) fn parse_mount_points(text: &str) -> Vec<MountEntry>` reads one written `/proc/self/mountinfo` text
/// into its mount entries,
/// marking which ones are roots of whole file systems and recording each file-system type.
/// Why:
/// Reading the live list and testing a written list go through one parser,
/// so a mounted case and its written control cannot disagree about a field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function parseMountPoints(text: string): MountEntry[] {
///   const entries = [];
///   for (const line of text.split('\n')) { ... }
///   return entries;
/// }
/// ```
pub(crate) fn parse_mount_points(text: &str) -> Vec<MountEntry> {
    let mut mount_points: Vec<MountEntry> = Vec::new();
    // What:     `positions` maps each decoded mount path to the index of its entry in `mount_points`.
    // Why:      A repeated path replaces its entry by one map lookup instead of scanning every earlier line,
    //           so the parser makes one linear pass over the mount list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const positions = new Map<string, number>();
    // ```
    let mut positions: HashMap<PathBuf, usize> = HashMap::new();
    for line in text.lines() {
        // What:     Split on single spaces, because the kernel escapes every space inside a path as `\040`.
        // Why:      Taking the fifth field then cannot be shifted by a folder name with a space.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fields = line.split(' ');
        // ```
        let fields: Vec<&str> = line.split(' ').collect();
        if fields.len() < 5 {
            continue;
        }
        // What:     Find the `-` separator after the fixed fields and optional fields, then read the type field after it.
        // Why:      The separator's position moves with the number of optional fields, while the type is always its next
        //           field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const separator = fields.indexOf('-', 6);
        // if (separator < 0 || separator + 1 >= fields.length) continue;
        // const filesystemType = fields[separator + 1];
        // ```
        let mut separator: Option<usize> = None;
        for (position, field) in fields.iter().enumerate().skip(6) {
            if *field == "-" {
                separator = Some(position);
                break;
            }
        }
        let Some(separator_index) = separator else {
            continue;
        };
        if separator_index + 1 >= fields.len() {
            continue;
        }
        let source: String = if separator_index + 2 < fields.len() {
            fields[separator_index + 2].to_string()
        } else {
            String::new()
        };
        let entry: MountEntry = MountEntry {
            path: decode_mount_path(fields[4]),
            whole_filesystem: fields[3] == "/",
            filesystem_type: fields[separator_index + 1].to_string(),
            source,
        };
        // What:     A later line at the same mount point is the mount stacked on top of an earlier one.
        // Why:      The visible file system at that path is the top mount, so keeping the last entry names the type
        //           the path really shows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const position = positions.get(entry.path);
        // if (position === undefined) { positions.set(entry.path, mountPoints.length); mountPoints.push(entry); }
        // else mountPoints[position] = entry;
        // ```
        let existing_position: Option<usize> = positions.get(&entry.path).copied();
        if let Some(position) = existing_position {
            mount_points[position] = entry;
        } else {
            let position: usize = mount_points.len();
            positions.insert(entry.path.clone(), position);
            mount_points.push(entry);
        }
    }
    return mount_points;
}

/// What:
/// `pub(crate) fn reads_mount_points() -> io::Result<Vec<MountEntry>>` reads every mount point of this process's
/// mount namespace from `/proc/self/mountinfo`,
/// marking which ones are roots of whole file systems and recording each file-system type.
/// Why:
/// It finds every file-system root below an operand in one read without walking any folder,
/// so discovering a nested file-system root never descends into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function readsMountPoints(): MountEntry[] {
///   return parseMountPoints(readFileSync('/proc/self/mountinfo', 'utf8'));
/// }
/// ```
pub(crate) fn reads_mount_points() -> io::Result<Vec<MountEntry>> {
    // What:     Read the kernel's mount list as text.
    // Why:      Each line ends in a newline and has the mount point as its fifth space-separated field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = fs.readFileSync('/proc/self/mountinfo', 'utf8');
    // ```
    let text: String = fs::read_to_string("/proc/self/mountinfo")?;
    // What:     `Ok(...)` constructs the success value of `Result` around the parsed list.
    // Why:      The caller's `?` turns a read error into a declined shortcut.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parseMountPoints(text);
    // ```
    return Ok(parse_mount_points(text.as_str()));
}
