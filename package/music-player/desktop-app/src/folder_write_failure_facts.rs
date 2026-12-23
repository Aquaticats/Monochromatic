//! Gathers Linux facts about a folder whose write just failed.
//!
//! What:
//! the mount from `/proc/self/mountinfo`,
//! the device flags from `/sys/dev/block`,
//! the btrfs subvolume flag,
//! the owner and the write error.
//! Why:
//! the pure decision in `folder_write_failure.rs` takes these facts and never touches the system.

/// What:
/// `use super::FolderWriteFailureFacts;` imports the fact record from the parent module.
/// Why:
/// the gathering function builds the same type the pure decision reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderWriteFailureFacts } from "./folder_write_failure";
/// ```
use super::FolderWriteFailureFacts;

/// What:
/// `use super::WriteFailureErrorKind;` imports the error classes from the parent module.
/// Why:
/// the Linux error numbers are mapped into these classes for the pure decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WriteFailureErrorKind } from "./folder_write_failure";
/// ```
use super::WriteFailureErrorKind;

/// What:
/// `use std::path::Path;` imports a borrowed read-only path.
/// Why:
/// gathering reads the folder path without owning it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // paths are strings in TypeScript
/// ```
use std::path::Path;

/// What:
/// `use std::os::unix::fs::MetadataExt;` adds the Unix owner id method to `Metadata` on Linux.
/// Why:
/// the owner sign compares the folder's uid with the current effective account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node stats expose uid on process.platform !== "win32"
/// ```
#[cfg(target_os = "linux")]
use std::os::unix::fs::MetadataExt;

/// What:
/// `use std::os::fd::AsRawFd;` gives a `File` its integer descriptor on Linux.
/// Why:
/// the btrfs subvolume flag is read with an ioctl on an open descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node fs constants and ioctl bindings are not built in
/// ```
#[cfg(target_os = "linux")]
use std::os::fd::AsRawFd;

/// What:
/// `BTRFS_SUBVOL_RDONLY` is the btrfs subvolume flag bit that says it is read-only.
/// Why:
/// a read-only snapshot shows no mount or device read-only flag on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BTRFS_SUBVOL_RDONLY = 1 << 1;
/// ```
#[cfg(target_os = "linux")]
const BTRFS_SUBVOL_RDONLY: u64 = 1 << 1;

/// What:
/// `BTRFS_IOC_SUBVOL_GETFLAGS` is the ioctl request number that reads a subvolume's flags.
/// Why:
/// Linux has no file or `/proc` entry that exposes the btrfs subvolume read-only bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BTRFS_IOC_SUBVOL_GETFLAGS = (2 << 30) | (8 << 16) | (0x94 << 8) | 25;
/// ```
#[cfg(target_os = "linux")]
const BTRFS_IOC_SUBVOL_GETFLAGS: libc::Ioctl = libc::_IOR::<u64>(BTRFS_IOCTL_MAGIC, 25);

/// What:
/// `BTRFS_IOCTL_MAGIC` is the number btrfs puts into each of its requests (`linux/btrfs.h`).
/// Why:
/// building the request from its parts keeps a mistyped number from asking for something else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BTRFS_IOCTL_MAGIC = 0x94;
/// ```
#[cfg(target_os = "linux")]
const BTRFS_IOCTL_MAGIC: u32 = 0x94;

/// What:
/// `BTRFS_SUBVOLUME_ROOT_INODE` is the inode number of the top folder of every btrfs subvolume.
/// Why:
/// only that folder answers the question for the flags,
/// and a music folder usually lies further down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BTRFS_SUBVOLUME_ROOT_INODE = 256;
/// ```
#[cfg(target_os = "linux")]
const BTRFS_SUBVOLUME_ROOT_INODE: u64 = 256;

/// What:
/// `subvolume_root_of` goes up from a folder to the top of the btrfs subvolume it lies in.
/// Why:
/// btrfs refuses the question for the flags everywhere else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let at = realpathSync(folder); ; at = dirname(at)) if (statSync(at).ino === 256) return at;
/// ```
#[cfg(target_os = "linux")]
fn subvolume_root_of(folder: &Path) -> Option<std::path::PathBuf> {
    // What:     `canonicalize` resolves symbolic links and relative parts; `.ok()?` gives up on an error.
    // Why:      going up from a link would leave the drive the folder is really on.
    //
    // In TS you'd write (pseudocode):
    // const resolved = realpathSync(folder);
    let resolved: std::path::PathBuf = std::fs::canonicalize(folder).ok()?;
    for ancestor in resolved.ancestors() {
        // What:     Read the inode number of this folder; an error gives up.
        // Why:      the top folder of a subvolume has a fixed number.
        //
        // In TS you'd write (pseudocode):
        // if (statSync(ancestor).ino === BTRFS_SUBVOLUME_ROOT_INODE) return ancestor;
        let metadata: std::fs::Metadata = std::fs::metadata(ancestor).ok()?;
        if metadata.ino() == BTRFS_SUBVOLUME_ROOT_INODE {
            return Some(ancestor.to_path_buf());
        }
    }
    return None;
}

/// What:
/// `MountEntry` is one line of `/proc/self/mountinfo` that the decision needs.
/// Why:
/// a folder can lie in a nested or stacked mount,
/// and the deepest matching entry supplies the file system and connection flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MountEntry = { mountPoint: string; fileSystem: string; mountReadOnly?: boolean; superblockReadOnly?: boolean; deviceMajor: number; deviceMinor: number };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MountEntry {
    /// The decoded mount point path,
    /// with mountinfo's octal escapes resolved.
    pub(crate) mount_point: String,
    /// The file system name after the `-` separator.
    pub(crate) file_system: String,
    /// Whether the mount options field says `ro`;
    /// `Some(false)` says `rw`.
    pub(crate) mount_read_only: Option<bool>,
    /// Whether the superblock options field says `ro`;
    /// `Some(false)` says `rw`.
    pub(crate) superblock_read_only: Option<bool>,
    /// The major number of the mount's device from the `major:minor` field.
    pub(crate) device_major: u32,
    /// The minor number of the mount's device from the `major:minor` field.
    pub(crate) device_minor: u32,
}

/// What:
/// `parse_mountinfo` parses mountinfo text into entries in file order.
/// Why:
/// the parser is pure so tests can give it every escaping and nesting case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseMountinfo(contents: string): MountEntry[]
/// ```
pub(crate) fn parse_mountinfo(contents: &str) -> Vec<MountEntry> {
    // What:     `Vec::new()` creates an empty growable list of entries; `mut` allows pushing later.
    // Why:      the parser builds one entry per valid line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries: MountEntry[] = [];
    // ```
    let mut entries: Vec<MountEntry> = Vec::new();
    // What:     `contents.lines()` yields each line without its newline; the loop visits them in file order.
    // Why:      file order decides which stacked mount is on top.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of contents.split("\n")) {
    // ```
    for line in contents.lines() {
        // What:     `split_whitespace().collect()` turns the line into a growable list of borrowed string slices.
        // Why:      mountinfo fields are separated by single spaces.
        //
        // In TS you'd write (pseudocode):
        // const fields = line.trim().split(/\s+/);
        let fields: Vec<&str> = line.split_whitespace().collect();
        // What:     Skip lines shorter than the fixed fields plus the three after `-`.
        // Why:      a malformed or truncated line cannot supply a mount entry.
        //
        // In TS you'd write (pseudocode):
        // if (fields.length < 10) continue;
        if fields.len() < 10 {
            continue;
        }
        // What:     Find the `-` separator among fields from index 6 onward; `Option<usize>` is either an index or nothing.
        // Why:      optional fields vary in count before the separator.
        //
        // In TS you'd write (pseudocode):
        // let separator: number | undefined;
        let mut separator: Option<usize> = None;
        // What:     `enumerate().skip(6)` walks fields with their index starting after the fixed six.
        // Why:      the mount point at index 4 is never the separator.
        //
        // In TS you'd write (pseudocode):
        // for (let index = 6; index < fields.length; index++) {
        for (index, field) in fields.iter().enumerate().skip(6) {
            // What:     `*field == "-"` dereferences the borrowed field and compares its text.
            // Why:      the first standalone hyphen starts the file system part.
            //
            // In TS you'd write (pseudocode):
            // if (field === "-") { separator = index; break; }
            if *field == "-" {
                separator = Some(index);
                break;
            }
        }
        // What:     Keep the separator index or skip when there was none.
        // Why:      without it the file system and superblock options are unknown.
        //
        // In TS you'd write (pseudocode):
        // if (separator === undefined) continue;
        let separator_index: usize = match separator {
            Some(index) => index,
            None => continue,
        };
        // What:     Require the three fields after the separator: file system, source, super options.
        // Why:      a line cut before them cannot supply the file system.
        //
        // In TS you'd write (pseudocode):
        // if (fields.length < separator + 4) continue;
        if fields.len() < separator_index + 4 {
            continue;
        }
        // What:     Split `major:minor` on its colon into the device pair.
        // Why:      `/sys/dev/block/<major>:<minor>` needs both numbers.
        //
        // In TypeScript:
        // ```ts
        // const [majorText, minorText] = fields[2].split(":");
        // ```
        let device_pair: (&str, &str) = match fields[2].split_once(':') {
            Some(pair) => pair,
            None => continue,
        };
        // What:     Parse both device numbers as unsigned 32-bit integers.
        // Why:      an unreadable device pair cannot name a sysfs device path.
        //
        // In TS you'd write (pseudocode):
        // const major = Number(majorText); const minor = Number(minorText);
        let device_major: u32 = match device_pair.0.parse::<u32>() {
            Ok(number) => number,
            Err(_) => continue,
        };
        let device_minor: u32 = match device_pair.1.parse::<u32>() {
            Ok(number) => number,
            Err(_) => continue,
        };
        // What:     Build one entry from the decoded mount point and the option fields.
        // Why:      each valid line contributes its mount to the selection.
        //
        // In TS you'd write (pseudocode):
        // entries.push({ mountPoint: unescape(fields[4]), fileSystem: fields[separator + 1], ... });
        entries.push(MountEntry {
            mount_point: unescape_mountinfo_path(fields[4]),
            file_system: String::from(fields[separator_index + 1]),
            mount_read_only: read_only_from_options(fields[5]),
            superblock_read_only: read_only_from_options(fields[separator_index + 3]),
            device_major,
            device_minor,
        });
    }
    // What:     Return the parsed entries. Tail expression.
    // Why:      the selector reads them in file order.
    //
    // In TS you'd write (pseudocode):
    // return entries;
    return entries;
}

/// What:
/// `unescape_mountinfo_path` decodes mountinfo's backslash-octal escapes into a path string.
/// Why:
/// a mount point with a space or newline arrives as `\040` or `\012` and would otherwise split fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unescapeMountinfoPath(value: string): string { return value.replace(/\\([0-7]{3})/g, ...); }
/// ```
fn unescape_mountinfo_path(value: &str) -> String {
    // What:     `as_bytes()` lends the UTF-8 text as bytes so each octal escape can be decoded.
    // Why:      mountinfo escapes are byte values, not characters.
    //
    // In TS you'd write (pseudocode):
    // const bytes = Buffer.from(value, "utf8");
    let bytes: &[u8] = value.as_bytes();
    // What:     A growable byte buffer with room for the original length.
    // Why:      decoding shrinks or keeps the length, so one allocation suffices.
    //
    // In TS you'd write (pseudocode):
    // const decoded = Buffer.alloc(bytes.length);
    let mut decoded: Vec<u8> = Vec::with_capacity(bytes.len());
    // What:     Walk the bytes with an index; `mut` lets it advance.
    // Why:      each escape consumes four bytes and plain bytes consume one.
    //
    // In TS you'd write (pseudocode):
    // let index = 0;
    let mut index: usize = 0;
    while index < bytes.len() {
        // What:     Check for a backslash followed by three octal digits, such as `\040`.
        // Why:      that is the only escape mountinfo writes.
        //
        // In TS you'd write (pseudocode):
        // if (bytes[index] === 92 && index + 3 < bytes.length && isOctal(bytes[index+1]) ...) {
        let is_escape: bool = bytes[index] == b'\\'
            && index + 3 < bytes.len()
            && (b'0'..=b'7').contains(&bytes[index + 1])
            && (b'0'..=b'7').contains(&bytes[index + 2])
            && (b'0'..=b'7').contains(&bytes[index + 3]);
        if is_escape {
            // What:     Combine the three octal digits into one byte value.
            // Why:      `\040` becomes the space byte 32.
            //
            // In TS you'd write (pseudocode):
            // const code = (bytes[index+1]-48)*64 + (bytes[index+2]-48)*8 + (bytes[index+3]-48);
            let code: u8 = (bytes[index + 1] - b'0') * 64
                + (bytes[index + 2] - b'0') * 8
                + (bytes[index + 3] - b'0');
            decoded.push(code);
            index += 4;
            continue;
        }
        // What:     Copy a plain byte unchanged.
        // Why:      most of a path contains no escape.
        //
        // In TS you'd write (pseudocode):
        // decoded.push(bytes[index]); index += 1;
        decoded.push(bytes[index]);
        index += 1;
    }
    // What:     Convert the decoded bytes back to an owned string, replacing invalid UTF-8 lossily.
    // Why:      mount points are paths, and a non-UTF-8 path must not crash the gatherer.
    //
    // In TS you'd write (pseudocode):
    // return decoded.toString("utf8");
    return String::from_utf8_lossy(&decoded).into_owned();
}

/// What:
/// `read_only_from_options` reads the first `ro` or `rw` token from a mount option list.
/// Why:
/// mount and superblock options carry the connection's read-only flag as comma-separated words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readOnlyFromOptions(options: string): boolean | undefined { ... }
/// ```
fn read_only_from_options(options: &str) -> Option<bool> {
    // What:     `split(',')` yields one borrowed token per option; the loop checks each in order.
    // Why:      the first `ro` or `rw` token states the flag.
    //
    // In TS you'd write (pseudocode):
    // for (const option of options.split(",")) {
    for option in options.split(',') {
        // What:     `ro` means read-only; `false` is the returned flag value.
        // Why:      mountinfo always writes one of `ro` or `rw` for the mount options.
        //
        // In TS you'd write (pseudocode):
        // if (option === "ro") return true;
        if option == "ro" {
            return Some(true);
        }
        // What:     `rw` means not read-only; `false` is the returned flag value.
        // Why:      the options may list many other flags after it.
        //
        // In TS you'd write (pseudocode):
        // if (option === "rw") return false;
        if option == "rw" {
            return Some(false);
        }
    }
    // What:     No read-only token was present. Tail expression.
    // Why:      an option list without either token does not settle the flag.
    //
    // In TS you'd write (pseudocode):
    // return undefined;
    return None;
}

/// What:
/// `select_mount` returns the deepest mount whose mount point contains the folder.
/// Why:
/// nested and stacked mounts need the most specific entry,
/// and a sibling with a shared string prefix must not match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectMount(entries: MountEntry[], folder: string): MountEntry | undefined
/// ```
pub(crate) fn select_mount<'entries>(
    entries: &'entries [MountEntry],
    folder: &str,
) -> Option<&'entries MountEntry> {
    // What:     `Path::new(folder)` wraps the folder string as a path for component-wise prefix checks.
    // Why:      `Path::starts_with` checks whole components, so `/music` does not match `/music2`.
    //
    // In TS you'd write (pseudocode):
    // const folderPath = path.parse(folder);
    let folder_path: &Path = Path::new(folder);
    // What:     Hold the best entry and the depth of its mount point; both start empty.
    // Why:      a longer mount point lies deeper and is the one the folder is on.
    //
    // In TS you'd write (pseudocode):
    // let best: MountEntry | undefined = undefined; let bestDepth = -1;
    let mut best_entry: Option<&'entries MountEntry> = None;
    let mut best_depth: usize = 0;
    // What:     Walk the entries in file order, borrowing each one read-only.
    // Why:      on equal mount points the later line is the stacked mount on top.
    //
    // In TS you'd write (pseudocode):
    // for (const entry of entries) {
    for entry in entries {
        // What:     Check whether the folder is inside this entry's mount point as whole path components.
        // Why:      only such an entry can describe the folder.
        //
        // In TS you'd write (pseudocode):
        // if (!folderPath.startsWith(entry.mountPoint)) continue;
        if !folder_path.starts_with(Path::new(&entry.mount_point)) {
            continue;
        }
        // What:     Count the mount point's path components to compare depths.
        // Why:      a nested mount has more components than the mount above it.
        //
        // In TS you'd write (pseudocode):
        // const depth = entry.mountPoint.split("/").length;
        let depth: usize = Path::new(&entry.mount_point).components().count();
        // What:     Keep this entry when it is deeper or equally deep (later on top).
        // Why:      equal depth means two mounts stacked at one point, and the later line is on top.
        //
        // In TS you'd write (pseudocode):
        // if (depth >= bestDepth) { best = entry; bestDepth = depth; }
        if best_entry.is_none() || depth >= best_depth {
            best_entry = Some(entry);
            best_depth = depth;
        }
    }
    // What:     Return the best matching entry or `None`. Tail expression.
    // Why:      no match leaves every mount-derived sign unknown.
    //
    // In TS you'd write (pseudocode):
    // return best;
    return best_entry;
}

/// What:
/// `system_reason_text` returns the operating system's message without Rust's numeric suffix.
/// Why:
/// the design shows the system's own reason as `Permission denied`,
/// not `Permission denied (os error 13)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function systemReasonText(error: Error): string { ... }
/// ```
fn system_reason_text(error: &std::io::Error) -> String {
    // What:     `error.to_string()` formats the OS message plus Rust's ` (os error N)` suffix.
    // Why:      the suffix is Rust's addition and not the system's own message.
    //
    // In TS you'd write (pseudocode):
    // const rendered = String(error);
    let rendered: String = error.to_string();
    // What:     `rsplit_once` splits at the last ` (os error ` and hands back the part before it.
    // Why:      a raw OS error always carries that suffix, while a custom message does not.
    //
    // In TS you'd write (pseudocode):
    // const at = rendered.lastIndexOf(" (os error ");
    // if (at >= 0) return rendered.slice(0, at);
    if let Some((message, _)) = rendered.rsplit_once(" (os error ") {
        return String::from(message);
    }
    return rendered;
}

/// What:
/// `classify_error` maps a Linux write error into the classes the decision reads.
/// Why:
/// the design recognizes the full drive and the turned-read-only drive by their errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function classifyError(error: Error): WriteFailureErrorKind { ... }
/// ```
#[cfg(target_os = "linux")]
fn classify_error(error: &std::io::Error) -> WriteFailureErrorKind {
    // What:     `raw_os_error()` returns the OS error number if the error came from an OS call.
    // Why:      the Linux error numbers tell no-space, quota, read-only, I/O and permission apart.
    //
    // In TS you'd write (pseudocode):
    // const code = (error as NodeJS.ErrnoException).errno;
    let code: Option<i32> = error.raw_os_error();
    // What:     Match the optional error number against the known Linux constants.
    // Why:      each constant maps to one class the design names.
    //
    // In TS you'd write (pseudocode):
    // switch (code) { case ENOSPC: case EDQUOT: return "storageFull"; ... }
    return match code {
        Some(number) if number == libc::ENOSPC || number == libc::EDQUOT => {
            WriteFailureErrorKind::StorageFull
        }
        Some(number) if number == libc::EROFS => WriteFailureErrorKind::ReadOnlyFileSystem,
        Some(number) if number == libc::EIO => WriteFailureErrorKind::InputOutput,
        Some(number) if number == libc::EACCES || number == libc::EPERM => {
            WriteFailureErrorKind::PermissionDenied
        }
        _ => WriteFailureErrorKind::Other,
    };
}

/// What:
/// `mount_for_folder` reads the mountinfo entry that the folder currently lies on.
/// Why:
/// the mount gives the file system,
/// connection flags and device numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountForFolder(folder: string): MountEntry | undefined { ... }
/// ```
#[cfg(target_os = "linux")]
fn mount_for_folder(folder: &Path) -> Option<MountEntry> {
    // What:     `canonicalize` resolves symlinks and makes the path absolute.
    // Why:      mountinfo lists real mount points, so a symlinked folder must be resolved first.
    //
    // In TS you'd write (pseudocode):
    // let resolved: string;
    // try { resolved = fs.realpathSync(folder); } catch { return undefined; }
    let resolved = match std::fs::canonicalize(folder) {
        Ok(path) => path,
        Err(_) => return None,
    };
    // What:     Read the process's own mount table from `/proc/self/mountinfo`.
    // Why:      it lists the mounts this process sees with their options and device numbers.
    //
    // In TS you'd write (pseudocode):
    // const contents = fs.readFileSync("/proc/self/mountinfo", "utf8");
    let contents: String = match std::fs::read_to_string("/proc/self/mountinfo") {
        Ok(text) => text,
        Err(_) => return None,
    };
    // What:     Parse the mount table and select the deepest mount containing the resolved folder.
    // Why:      nested and stacked mounts must resolve to the one the folder is actually on.
    //
    // In TS you'd write (pseudocode):
    // const entries = parseMountinfo(contents);
    // const matched = selectMount(entries, resolved);
    let entries: Vec<MountEntry> = parse_mountinfo(&contents);
    // What:     `to_string_lossy()` lends the resolved path as display text without requiring UTF-8.
    // Why:      mountinfo parse results are strings, and a non-UTF-8 folder path must not panic.
    //
    // In TS you'd write (pseudocode):
    // const folderText = resolved;
    let folder_text: std::borrow::Cow<'_, str> = resolved.to_string_lossy();
    // What:     Clone the selected entry so it outlives the temporary mount list; `.cloned()` maps `Option<&T>` to `Option<T>`.
    // Why:      the caller needs an owned entry after the parsed vector drops.
    //
    // In TS you'd write (pseudocode):
    // return matched;
    return select_mount(&entries, &folder_text).cloned();
}

/// What:
/// `read_sysfs_text` reads and trims one small file under `/sys/dev/block/<major>:<minor>`.
/// Why:
/// the device flags live in those files and a missing file means the flag is unknown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readSysfsText(major: number, minor: number, name: string): string | undefined { ... }
/// ```
#[cfg(target_os = "linux")]
fn read_sysfs_text(
    major: u32,
    minor: u32,
    name: &str,
) -> Option<String> {
    // What:     Build the sysfs path from the device's major and minor numbers.
    // Why:      `/sys/dev/block` names every block device this way.
    //
    // In TS you'd write (pseudocode):
    // const sysfsPath = `/sys/dev/block/${major}:${minor}/${name}`;
    let sysfs_path: String = format!("/sys/dev/block/{major}:{minor}/{name}");
    // What:     Read the small flag file as text.
    // Why:      `/sys/dev/block` files hold a short number or word.
    //
    // In TS you'd write (pseudocode):
    // const text = fs.readFileSync(sysfsPath, "utf8");
    let text: String = match std::fs::read_to_string(&sysfs_path) {
        Ok(value) => value,
        Err(_) => return None,
    };
    // What:     `trim()` removes the trailing newline and spaces; `to_string()` makes an owned copy.
    // Why:      the flag is the trimmed text, not its line ending.
    //
    // In TS you'd write (pseudocode):
    // return text.trim();
    return Some(text.trim().to_string());
}

/// What:
/// `parse_sysfs_bool` reads the `0` or `1` device flag files.
/// Why:
/// a flag file with another content is unknown and must not be guessed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseSysfsBool(text: string | undefined): boolean | undefined { ... }
/// ```
#[cfg(target_os = "linux")]
fn parse_sysfs_bool(text: Option<String>) -> Option<bool> {
    // What:     Match the optional trimmed text against the two flag values.
    // Why:      `0` is false, `1` is true, and anything else stays unknown.
    //
    // In TS you'd write (pseudocode):
    // if (text === "1") return true; if (text === "0") return false; return undefined;
    return match text.as_deref() {
        Some("1") => Some(true),
        Some("0") => Some(false),
        _ => None,
    };
}

/// What:
/// `parse_sysfs_u32` reads a numeric sysfs device file such as the SCSI device type.
/// Why:
/// the disc drive sign is device type 5.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseSysfsU32(text: string | undefined): number | undefined { ... }
/// ```
#[cfg(target_os = "linux")]
fn parse_sysfs_u32(text: Option<String>) -> Option<u32> {
    // What:     `text?` unwraps a present string and returns `None` from the function when it is absent.
    // Why:      a missing sysfs file leaves the numeric flag unknown.
    // Gotcha:   `?` also returns early on the error-like `None`; it is the Option propagation operator, not a TS optional chain.
    //
    // In TS you'd write (pseudocode):
    // const parsed = text === undefined ? undefined : Number.parseInt(text, 10);
    // return Number.isNaN(parsed) ? undefined : parsed;
    let present: String = text?;
    // What:     `parse::<u32>()` returns a `Result`; `.ok()` turns it into `Some(number)` or `None`.
    // Why:      an unreadable sysfs file must not fail the gatherer.
    //
    // In TS you'd write (pseudocode):
    // const number = Number(present); return Number.isInteger(number) && number >= 0 ? number : undefined;
    return present.parse::<u32>().ok();
}

/// What:
/// `read_btrfs_subvolume_read_only` reads the btrfs subvolume read-only flag with an ioctl.
/// Why:
/// a read-only snapshot showed no other read-only flag in the Linux measurement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readBtrfsSubvolumeReadOnly(folder: string, fileSystem: string | undefined): boolean | undefined { ... }
/// ```
#[cfg(target_os = "linux")]
fn read_btrfs_subvolume_read_only(
    folder: &Path,
    file_system: Option<&str>,
) -> Option<bool> {
    // What:     Only a btrfs folder has a btrfs subvolume flag; every other file system gives `None`.
    // Why:      calling the btrfs ioctl on another file system only wastes a syscall.
    //
    // In TS you'd write (pseudocode):
    // if (fileSystem !== "btrfs") return undefined;
    if file_system != Some("btrfs") {
        return None;
    }
    // What:     Find the top folder of the subvolume; `?` answers `None` without one.
    // Why:      btrfs tells the flags only there.
    //
    // In TS you'd write (pseudocode):
    // const top = subvolumeRootOf(folder); if (top === undefined) return undefined;
    let top: std::path::PathBuf = subvolume_root_of(folder)?;
    // What:     Open that folder read-only to get a descriptor for the ioctl.
    // Why:      the ioctl takes a file descriptor, not a path.
    //
    // In TS you'd write (pseudocode):
    // let file;
    // try { file = fs.openSync(top, "r"); } catch { return undefined; }
    let file = match std::fs::File::open(&top) {
        Ok(handle) => handle,
        Err(_) => return None,
    };
    // What:     `0_u64` is the flags output buffer the ioctl fills; `mut` lets the syscall write it.
    // Why:      the ioctl writes the subvolume's flags into this 64-bit integer.
    //
    // In TS you'd write (pseudocode):
    // const flags = Buffer.alloc(8);
    let mut flags: u64 = 0;
    // What:     Call `ioctl` through the `unsafe` block with the descriptor, request number and flag pointer.
    // Why:      Rust's standard library exposes no btrfs subvolume flag call.
    // Gotcha:   `unsafe` means the compiler cannot check the pointer; `&mut flags` points to a live 64-bit integer the kernel writes.
    //
    // In TS you'd write (pseudocode):
    // const result = ioctl(fd, BTRFS_IOC_SUBVOL_GETFLAGS, flags);
    let result: i32 = unsafe {
        libc::ioctl(
            file.as_raw_fd(),
            BTRFS_IOC_SUBVOL_GETFLAGS,
            &mut flags as *mut u64,
        )
    };
    // What:     A nonzero ioctl result means the flag could not be read.
    // Why:      an error answer must leave the flag unknown, not guess a snapshot.
    //
    // In TS you'd write (pseudocode):
    // if (result !== 0) return undefined;
    if result != 0 {
        return None;
    }
    // What:     Test the read-only bit in the returned flags word.
    // Why:      bit 2 (`1 << 1`) is btrfs's read-only subvolume flag.
    //
    // In TS you'd write (pseudocode):
    // return (flags & BTRFS_SUBVOL_RDONLY) !== 0;
    return Some((flags & BTRFS_SUBVOL_RDONLY) != 0);
}

/// What:
/// `gather_folder_write_failure_facts` reads every sign about the folder and the failed write on Linux.
/// Why:
/// it writes nothing and never calls `access`,
/// because the design says only a real write decides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gatherFolderWriteFailureFacts(folder: string, error: Error, earlierWriteWorked: boolean): FolderWriteFailureFacts
/// ```
#[cfg(target_os = "linux")]
pub fn gather_folder_write_failure_facts(
    folder: &Path,
    error: &std::io::Error,
    earlier_write_worked: bool,
) -> FolderWriteFailureFacts {
    // What:     `classify_error` maps the write error's number into the decision's error class.
    // Why:      the system error is one of the signs the design uses.
    //
    // In TS you'd write (pseudocode):
    // const errorKind = classifyError(error);
    let error_kind: WriteFailureErrorKind = classify_error(error);
    // What:     `system_reason_text` gives the operating system's message without Rust's suffix.
    // Why:      the fallback text ends with the system's own reason.
    //
    // In TS you'd write (pseudocode):
    // const systemReason = systemReasonText(error);
    let system_reason: String = system_reason_text(error);
    // What:     Read the folder's metadata to compare its owner with the current effective account.
    // Why:      `EACCES` in another account's folder differs from one's own folder without write permission.
    //
    // In TS you'd write (pseudocode):
    // let ownerIsCurrentUser: boolean | undefined;
    // try { ownerIsCurrentUser = fs.statSync(folder).uid === process.geteuid(); } catch {}
    let owner_is_current_user: Option<bool> = match std::fs::metadata(folder) {
        Ok(metadata) => {
            // What:     `geteuid()` is an `unsafe` libc call returning the effective account id.
            // Why:      file permission checks use the effective account id, not the real one.
            // Gotcha:   `unsafe` marks an extern call; `geteuid` takes no arguments and only reads process state.
            //
            // In TS you'd write (pseudocode):
            // const currentUid = process.geteuid();
            let current_uid: libc::uid_t = unsafe { libc::geteuid() };
            // What:     Compare the folder's uid with the effective account id.
            // Why:      this is the owner sign the design's table records as `owner_is_me`.
            //
            // In TS you'd write (pseudocode):
            // ownerIsCurrentUser = metadata.uid === currentUid;
            Some(metadata.uid() == current_uid)
        }
        Err(_) => None,
    };
    // What:     Find the mount entry for the folder, or leave it unknown when the folder vanished.
    // Why:      mountinfo supplies the file system, connection flags and device number.
    //
    // In TS you'd write (pseudocode):
    // const mount = mountForFolder(folder);
    let mount_entry: Option<MountEntry> = mount_for_folder(folder);
    // What:     Pull the mount-derived signs out of the optional entry.
    // Why:      the fact record keeps every sign optional so a vanished folder settles nothing.
    //
    // In TS you'd write (pseudocode):
    // const fileSystem = mount?.fileSystem;
    let file_system: Option<String> = mount_entry
        .as_ref()
        // What:     `map` runs the closure on the present entry and leaves `None` alone.
        // Why:      the file system name outlives the temporary mount entry as an owned string.
        //
        // In TS you'd write (pseudocode):
        // const fileSystem = mount?.fileSystem;
        .map(|entry| return entry.file_system.clone());
    let mount_read_only: Option<bool> = match &mount_entry {
        Some(entry) => entry.mount_read_only,
        None => None,
    };
    let superblock_read_only: Option<bool> = match &mount_entry {
        Some(entry) => entry.superblock_read_only,
        None => None,
    };
    // What:     Read the device's `ro`, `removable` and SCSI type from sysfs when a mount matched.
    // Why:      these device flags distinguish a read-only connection from a read-only device.
    //
    // In TS you'd write (pseudocode):
    // let deviceReadOnly: boolean | undefined; let deviceRemovable: boolean | undefined; let deviceType: number | undefined;
    let device_read_only: Option<bool> = match &mount_entry {
        Some(entry) => {
            let text = read_sysfs_text(entry.device_major, entry.device_minor, "ro");
            parse_sysfs_bool(text)
        }
        None => None,
    };
    let device_removable: Option<bool> = match &mount_entry {
        Some(entry) => {
            let text = read_sysfs_text(entry.device_major, entry.device_minor, "removable");
            parse_sysfs_bool(text)
        }
        None => None,
    };
    let device_type: Option<u32> = match &mount_entry {
        Some(entry) => {
            let text = read_sysfs_text(entry.device_major, entry.device_minor, "device/type");
            parse_sysfs_u32(text)
        }
        None => None,
    };
    // What:     Read the btrfs subvolume flag only for a btrfs mount.
    // Why:      a read-only snapshot's own flag is the only sign of it on Linux.
    //
    // In TS you'd write (pseudocode):
    // const readOnlySubvolume = readBtrfsSubvolumeReadOnly(folder, fileSystem);
    let read_only_subvolume: Option<bool> =
        read_btrfs_subvolume_read_only(folder, file_system.as_deref());
    // What:     Return the complete fact record. Tail expression.
    // Why:      the pure decision reads only this record.
    //
    // In TS you'd write (pseudocode):
    // return { fileSystem, mountReadOnly, superblockReadOnly, deviceReadOnly, deviceRemovable, deviceType, readOnlySubvolume, ownerIsCurrentUser, errorKind, systemReason, earlierWriteWorked };
    return FolderWriteFailureFacts {
        file_system,
        mount_read_only,
        superblock_read_only,
        device_read_only,
        device_removable,
        device_type,
        read_only_subvolume,
        owner_is_current_user,
        error_kind,
        system_reason,
        earlier_write_worked,
    };
}

/// What:
/// `gather_folder_write_failure_facts` on macOS and Windows gathers only the error and the earlier-write flag.
/// Why:
/// those systems' situations are not built yet,
/// so every answer is the general text with the system's own reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gatherFolderWriteFailureFacts(folder: string, error: Error, earlierWriteWorked: boolean): FolderWriteFailureFacts
/// ```
#[cfg(not(target_os = "linux"))]
pub fn gather_folder_write_failure_facts(
    _folder: &Path,
    error: &std::io::Error,
    earlier_write_worked: bool,
) -> FolderWriteFailureFacts {
    // What:     `system_reason_text` keeps the system's message for the fallback text.
    // Why:      the general answer ends with the reason the system gave.
    //
    // In TS you'd write (pseudocode):
    // const systemReason = systemReasonText(error);
    let system_reason: String = system_reason_text(error);
    // What:     Return a record with every platform sign unknown. Tail expression.
    // Why:      the pure decision then falls back to anything else without guessing.
    //
    // In TS you'd write (pseudocode):
    // return { fileSystem: undefined, ..., errorKind: "other", systemReason, earlierWriteWorked };
    return FolderWriteFailureFacts {
        file_system: None,
        mount_read_only: None,
        superblock_read_only: None,
        device_read_only: None,
        device_removable: None,
        device_type: None,
        read_only_subvolume: None,
        owner_is_current_user: None,
        error_kind: WriteFailureErrorKind::Other,
        system_reason,
        earlier_write_worked,
    };
}
