//! What:
//! Reads Linux `/proc/<pid>/mountinfo` lines into the mount point,
//! root and device of each mount,
//! and says whether one mount entry covers a folder path and whether it stands in another mount namespace.
//! Why:
//! Podman joins a pause process's mount namespace;
//! a folder that is a mount only in this process's namespace and not in the pause process's list is a folder
//! Podman cannot see.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type MountEntry = { mountPoint: string; root: string; device: string };
//! export function parseMountinfo(text: string): MountEntry[]
//! export function coveringMount(entries: MountEntry[], path: string): MountEntry | undefined
//! export function folderVisible(own: MountEntry[], pause: MountEntry[], cwd: string): boolean | undefined
//! ```

/// Import the borrowed path type.
use std::path::Path;

/// One mount entry,
/// with the fields this shadow compares.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MountEntry {
    /// The folder where the mount appears,
    /// with octal escapes decoded.
    pub mount_point: String,
    /// The root of the mounted tree inside its file system.
    pub root: String,
    /// The major and minor device numbers as the line writes them.
    pub device: String,
}

/// What:
/// `fn decode_field(bytes: &[u8]) -> String` turns one mountinfo field into text,
/// decoding the octal escapes
/// `\040`,
/// `\011`,
/// `\012` and `\134` that the kernel uses for space,
/// tab,
/// newline and backslash.
/// Why:
/// A folder name holding a space is spelled with `\040` in mountinfo;
/// leaving the escape in would make the path match no folder.
fn decode_field(bytes: &[u8]) -> String {
    let mut decoded: Vec<u8> = Vec::new();
    let mut index: usize = 0;
    while index < bytes.len() {
        if bytes[index] == b'\\'
            && index + 3 < bytes.len()
            && bytes[index + 1].is_ascii_digit()
            && bytes[index + 2].is_ascii_digit()
            && bytes[index + 3].is_ascii_digit()
        {
            let a: u8 = bytes[index + 1] - b'0';
            let b: u8 = bytes[index + 2] - b'0';
            let c: u8 = bytes[index + 3] - b'0';
            if a < 8 && b < 8 && c < 8 {
                decoded.push(a * 64 + b * 8 + c);
                index += 4;
                continue;
            }
        }
        decoded.push(bytes[index]);
        index += 1;
    }
    return String::from_utf8_lossy(&decoded).to_string();
}

/// What:
/// `pub fn parse_mountinfo(text: &str) -> Vec<MountEntry>` reads every line of a mountinfo text.
/// Why:
/// The first five fields of each line are always the mount id,
/// parent id,
/// device,
/// root and mount point;
/// a line with fewer fields is skipped rather than guessed at.
pub fn parse_mountinfo(text: &str) -> Vec<MountEntry> {
    let mut entries: Vec<MountEntry> = Vec::new();
    for line in text.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 5 {
            continue;
        }
        entries.push(MountEntry {
            device: fields[2].to_string(),
            root: decode_field(fields[3].as_bytes()),
            mount_point: decode_field(fields[4].as_bytes()),
        });
    }
    return entries;
}

/// Whether `mount_point` covers `path` as a folder prefix.
fn mount_point_covers(
    mount_point: &str,
    path: &str,
) -> bool {
    if mount_point == "/" {
        return path.starts_with('/');
    }
    if path == mount_point {
        return true;
    }
    if !path.starts_with(mount_point) {
        return false;
    }
    return path.as_bytes().get(mount_point.len()) == Some(&b'/');
}

/// What:
/// `pub fn covering_mount<'a>(entries: &'a [MountEntry], path: &str) -> Option<&'a MountEntry>` answers the mount
/// entry with the longest mount point that covers `path`.
/// Why:
/// The longest matching mount point is the mount the folder actually stands on,
/// which is the mount a pause process must have in its namespace.
pub fn covering_mount<'a>(
    entries: &'a [MountEntry],
    path: &str,
) -> Option<&'a MountEntry> {
    let mut best: Option<&MountEntry> = None;
    for entry in entries {
        if !mount_point_covers(&entry.mount_point, path) {
            continue;
        }
        let longer: bool = match best {
            Some(current) => entry.mount_point.len() > current.mount_point.len(),
            None => true,
        };
        if longer {
            best = Some(entry);
        }
    }
    return best;
}

/// What:
/// `pub fn folder_visible(own: &[MountEntry], pause: &[MountEntry], cwd: &Path) -> Option<bool>` says whether the
/// mount covering `cwd` also stands in the pause process's mount list,
/// or `None` when `cwd` is not text.
/// Why:
/// A mount made after the pause process started is missing from its list;
/// an entry with the same mount point,
/// root and device is the same mount propagated into both namespaces.
pub fn folder_visible(
    own: &[MountEntry],
    pause: &[MountEntry],
    cwd: &Path,
) -> Option<bool> {
    let text: &str = cwd.to_str()?;
    let cover: &MountEntry = covering_mount(own, text)?;
    let present: bool = pause.iter().any(|entry| {
        return entry.mount_point == cover.mount_point
            && entry.root == cover.root
            && entry.device == cover.device;
    });
    return Some(present);
}
