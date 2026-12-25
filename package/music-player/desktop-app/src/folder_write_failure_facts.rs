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
/// `mod btrfs;` declares the sibling module `folder_write_failure_facts/btrfs.rs` that reads the btrfs subvolume flag.
/// Why:
/// that probe owns its ioctl constants and inode walk apart from the mount and sysfs signs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as btrfs from "./folder_write_failure_facts/btrfs";
/// ```
#[cfg(target_os = "linux")]
#[path = "folder_write_failure_facts/btrfs.rs"]
mod btrfs;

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
/// `use std::path::Path;
/// What:
/// `OsString` is an owned text as the system writes it, which need not be UTF-8; its sibling `String` must be.
/// Why:
/// mount options are handed over in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OsString = string;
/// ```
#[cfg(any(target_os = "linux", test))]
use std::ffi::OsString;
/// What:
/// the reading of a Linux mount table into volumes,
/// from the package `mounted-volumes`.
/// Why:
/// one reader of that table serves every program here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { volumesInTheMountTable } from 'mounted-volumes';
/// ```
#[cfg(any(target_os = "linux", test))]
use monochromatic_mounted_volumes::linux_mount_table::volumes_in_the_mount_table;
/// What:
/// the choice of the volume that holds a path,
/// from the same package.
/// Why:
/// it follows which mount lies on which,
/// not only which path is longest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { volumeHolding } from 'mounted-volumes';
/// ```
#[cfg(any(target_os = "linux", test))]
use monochromatic_mounted_volumes::volume_holding;
/// What:
/// the part of a volume that differs by system.
/// Why:
/// super options and device numbers are Linux details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SystemDetails } from 'mounted-volumes';
/// ```
#[cfg(any(target_os = "linux", test))]
use monochromatic_mounted_volumes::a_mounted_volume::SystemDetails;` imports a borrowed read-only path.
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
// Only Linux has a mount table to read; its tests read a written one on every system.
/// What:
/// `MountEntry` holds what the decision needs to know of the mount under a folder.
/// Why:
/// the facts below come from one mount,
/// chosen once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MountEntry = { fileSystem: string; mountReadOnly?: boolean; superblockReadOnly?: boolean; deviceMajor: number; deviceMinor: number };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg(any(target_os = "linux", test))]
pub(crate) struct MountEntry {
    /// The file system name,
    /// such as `ext4`.
    pub(crate) file_system: String,
    /// Whether this connection to the file system is read-only.
    pub(crate) mount_read_only: Option<bool>,
    /// Whether the file system itself is read-only.
    pub(crate) superblock_read_only: Option<bool>,
    /// The first half of the device's number;
    /// `u32` as the mount table's package holds it.
    pub(crate) device_major: u32,
    /// The second half of the device's number.
    pub(crate) device_minor: u32,
}

/// What:
/// `read_only_from_options` reads the first `ro` or `rw` of a mount's options.
/// `&[OsString]` is a borrowed list of the system's texts;
/// its sibling `&str` would need them joined and as UTF-8.
/// Why:
/// mount and superblock options say whether writing is allowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readOnlyFromOptions(options: string[]): boolean | undefined
/// ```
#[cfg(any(target_os = "linux", test))]
fn read_only_from_options(options: &[OsString]) -> Option<bool> {
    for option in options {
        // What: `Some(true)` is "there is an answer, and it is yes".
        if option == "ro" {
            return Some(true);
        }
        if option == "rw" {
            return Some(false);
        }
    }
    // Why: neither word, so the flag is not settled.
    return None;
}

/// `mount_of` picks,
/// from a mount table,
/// the mount that holds the folder.
/// The table is read and the mount is chosen by the package `mounted-volumes`,
/// which knows that a mount over a parent folder hides those below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountOf(table: Buffer, folder: string): MountEntry | undefined
/// ```
#[cfg(any(target_os = "linux", test))]
pub(crate) fn mount_of(table: &[u8], folder: &Path) -> Option<MountEntry> {
    // What: `.ok()?` leaves with "nothing" when the table cannot be understood.
    let volumes = volumes_in_the_mount_table(table).ok()?;
    let volume = volume_holding(&volumes, folder)?;
    // What: `let ... else` takes the Linux details out, or leaves.
    let SystemDetails::Linux(linux) = &volume.details else {
        return None;
    };
    return Some(MountEntry {
        // What: `as_ref()?` borrows the name when there is one; `to_string_lossy().into_owned()` makes our own text of it.
        file_system: volume.file_system.as_ref()?.to_string_lossy().into_owned(),
        mount_read_only: read_only_from_options(&volume.options),
        superblock_read_only: read_only_from_options(&linux.super_options),
        device_major: linux.device_major,
        device_minor: linux.device_minor,
    });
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
/// `classify_error` maps a write error into the classes the decision reads,
/// on each system,
/// by the standard library's `ErrorKind`,
/// its own name for what each system's error number means.
/// Why:
/// the design recognizes the full drive and the turned-read-only drive by their errors,
/// and a full drive is error 28 on Linux and macOS and error 112 on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function classifyError(error: Error): WriteFailureErrorKind { ... }
/// ```
fn classify_error(error: &std::io::Error) -> WriteFailureErrorKind {
    // What:     `match error.kind()` picks a branch by the kind; `::` names one kind, and `|` accepts either of two.
    // Why:      `StorageFull` is a full drive and `QuotaExceeded` a used-up quota, and both leave no room.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (error.code) { case "ENOSPC": case "EDQUOT": return "storageFull"; ... }
    // ```
    return match error.kind() {
        std::io::ErrorKind::StorageFull | std::io::ErrorKind::QuotaExceeded => {
            WriteFailureErrorKind::StorageFull
        }
        std::io::ErrorKind::ReadOnlyFilesystem => WriteFailureErrorKind::ReadOnlyFileSystem,
        std::io::ErrorKind::PermissionDenied => WriteFailureErrorKind::PermissionDenied,
        // What:     `_` takes every other kind. `raw_os_error()` gives the system's number as `Some(number)`, or
        //           `None` for an error no system call made.
        // Why:      The standard library has no stable kind for a failed input or output, so its number is compared.
        _ => {
            if error.raw_os_error() == Some(INPUT_OUTPUT_ERROR_NUMBER) {
                WriteFailureErrorKind::InputOutput
            } else {
                WriteFailureErrorKind::Other
            }
        }
    };
}

/// The number for a failed input or output:
/// `EIO` on Linux and macOS.
#[cfg(unix)]
const INPUT_OUTPUT_ERROR_NUMBER: i32 = libc::EIO;

/// The number for a failed input or output on Windows:
/// `ERROR_IO_DEVICE`.
#[cfg(windows)]
const INPUT_OUTPUT_ERROR_NUMBER: i32 = 1117;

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
    // What:     `what_is_mounted` gives the process's own mount table, `/proc/self/mountinfo`, as bytes (`Vec<u8>`).
    // Why:      it lists the mounts this process sees with their options and device numbers.
    //
    // In TS you'd write (pseudocode):
    // const contents = fs.readFileSync("/proc/self/mountinfo");
    let contents: Vec<u8> = match monochromatic_mounted_volumes::what_is_mounted() {
        Ok(text) => text,
        Err(_) => return None,
    };
    // Why:      nested and stacked mounts must resolve to the one the folder is actually on.
    return mount_of(&contents, &resolved);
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
/// `mount_file_system` copies the file system name out of one borrowed mount entry.
/// `&MountEntry` borrows the parsed entry read-only (siblings:
/// `MountEntry`,
/// which would take ownership,
/// and `&str`,
/// which only lends the text).
/// `String` is an owned copy that outlives the temporary entry (siblings:
/// `&str`,
/// a borrowed view).
/// Why:
/// `Option::map` runs this named function on the present entry,
/// so the gathered fact keeps the name after the mount list is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mountFileSystem(entry: MountEntry): string { return entry.fileSystem; }
/// ```
#[cfg(target_os = "linux")]
fn mount_file_system(entry: &MountEntry) -> String {
    // What:     `entry.file_system.clone()` duplicates the owned string inside the borrowed entry.
    // Why:      the fact record outlives the temporary mount entry that is dropped after gathering.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return entry.fileSystem;
    // ```
    return entry.file_system.clone();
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
        // What:     `map` runs the named function `mount_file_system` on the present entry and leaves `None` alone.
        // Why:      the file system name outlives the temporary mount entry as an owned string.
        //
        // In TS you'd write (pseudocode):
        // const fileSystem = mount?.fileSystem;
        .map(mount_file_system);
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
        btrfs::read_btrfs_subvolume_read_only(folder, file_system.as_deref());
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
/// the signs a mount table and a device give on Linux are not read there,
/// so only the error and the earlier write decide:
/// a full drive,
/// a drive that turned read-only,
/// a folder that could be written before,
/// and otherwise the general text with the system's own reason.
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
    // Why:      the pure decision then answers from the error and the earlier write without guessing.
    //
    // In TS you'd write (pseudocode):
    // return { fileSystem: undefined, ..., errorKind: classifyError(error), systemReason, earlierWriteWorked };
    return FolderWriteFailureFacts {
        file_system: None,
        mount_read_only: None,
        superblock_read_only: None,
        device_read_only: None,
        device_removable: None,
        device_type: None,
        read_only_subvolume: None,
        owner_is_current_user: None,
        error_kind: classify_error(error),
        system_reason,
        earlier_write_worked,
    };
}
