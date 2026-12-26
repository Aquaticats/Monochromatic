//! Tells why a folder cannot be written and gives the design's notice text.
//!
//! What:
//! `FolderWriteFailureFacts` holds the signs gathered after a real write failed,
//! `decide_folder_write_failure` turns them into a situation without guessing,
//! and `folder_write_failure_notice` is the one call a caller needs.
//! Why:
//! [the design](../../../../doc/planning/music-player-cache-in-the-music-folder.md)
//! says only what the system's error,
//! the file system,
//! the connection and the device settle,
//! and falls back to the system's own reason otherwise.

/// What:
/// `use std::path::Path;` imports a borrowed read-only view of a filesystem path.
/// Why:
/// the public functions ask about a folder without taking ownership of its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // paths are strings in TypeScript
/// ```
use std::path::Path;

/// What:
/// `mod facts;` declares the sibling fact-gathering module (`src/folder_write_failure_facts.rs`).
/// Why:
/// gathering mountinfo,
/// device flags and the btrfs subvolume flag lives apart from the pure decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as facts from "./folder_write_failure_facts";
/// ```
#[path = "folder_write_failure_facts.rs"]
mod facts;

/// What:
/// `pub use facts::gather_folder_write_failure_facts;` re-exports the gathering function.
/// Why:
/// callers reach it at the module root beside the pure decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { gatherFolderWriteFailureFacts } from "./folder_write_failure_facts";
/// ```
pub use facts::gather_folder_write_failure_facts;

/// What:
/// `SNAPSHOT_TEXT` is the design's text for a read-only btrfs subvolume.
/// Why:
/// the notice gets the design's words unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SNAPSHOT_TEXT = "This is a snapshot, ...";
/// ```
const SNAPSHOT_TEXT: &str = "This is a snapshot, so nothing in it can change.\nTrack levels and your place stay in this app, on this computer.";

/// What:
/// `DISK_IMAGE_TEXT` is the design's text for an ISO 9660 or SquashFS image.
/// Why:
/// the first words say "disk image" as the design asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DISK_IMAGE_TEXT = "This is a disk image, ...";
/// ```
const DISK_IMAGE_TEXT: &str = "This is a disk image, so nothing in it can change.\nTrack levels and your place stay in this app, on this computer.";

/// What:
/// `SHARED_FOLDER_TEXT` is the design's text for a network file system refusing a write.
/// Why:
/// a shared folder has its own words whatever error the server answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHARED_FOLDER_TEXT = "This shared folder is read-only for you. ...";
/// ```
const SHARED_FOLDER_TEXT: &str = "This shared folder is read-only for you.\nTrack levels and your place stay in this app, on this computer. If whoever shares it lets you add files, the levels are kept with the music, for everyone who plays from it.";

/// What:
/// `DRIVE_CONNECTED_READ_ONLY_TEXT` is the design's text for a read-only connection to a writable device.
/// Why:
/// the reader learns to connect the drive with write access.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DRIVE_CONNECTED_READ_ONLY_TEXT = "This drive is connected read-only. ...";
/// ```
const DRIVE_CONNECTED_READ_ONLY_TEXT: &str = "This drive is connected read-only.\nTrack levels and your place stay in this app, on this computer. Once it is connected with write access, they are kept with your music.";

/// What:
/// `ANOTHER_ACCOUNTS_FOLDER_TEXT` is the design's text for a folder owned by another account.
/// Why:
/// a permission refusal alone does not say that,
/// so only the owner check produces this text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANOTHER_ACCOUNTS_FOLDER_TEXT = "This folder belongs to another account. ...";
/// ```
const ANOTHER_ACCOUNTS_FOLDER_TEXT: &str = "This folder belongs to another account.\nTrack levels and your place stay in this app, in your account.";

/// What:
/// `DRIVE_BECAME_READ_ONLY_TEXT` is the design's text for a drive that turned read-only after writes worked.
/// Why:
/// the reader learns to check the drive and their backup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DRIVE_BECAME_READ_ONLY_TEXT = "This drive has just become read-only. ...";
/// ```
const DRIVE_BECAME_READ_ONLY_TEXT: &str = "This drive has just become read-only.\nYour music keeps playing, and new track levels stay in this app for now. Systems can do this when a drive reports errors, so it is worth checking the drive and your backup.";

/// What:
/// `FOLDER_COULD_BE_WRITTEN_BEFORE_TEXT` is the design's text for a folder that took writes before.
/// Why:
/// the cache file still supplies levels while new ones wait in the app.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOLDER_COULD_BE_WRITTEN_BEFORE_TEXT = "The app can no longer add files to this folder. ...";
/// ```
const FOLDER_COULD_BE_WRITTEN_BEFORE_TEXT: &str = "The app can no longer add files to this folder.\nIt still uses the track levels that are there. New ones, and your place, stay in this app until it can.";

/// What:
/// `FULL_DRIVE_TEXT` is the design's text for a full drive or exceeded quota.
/// Why:
/// only the system's storage-full error produces this text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FULL_DRIVE_TEXT = "This drive is full. ...";
/// ```
const FULL_DRIVE_TEXT: &str =
    "This drive is full.\nNew track levels and your place stay in this app until there is room.";

/// What:
/// `ANYTHING_ELSE_PREFIX` is the design's text before the system's own reason.
/// Why:
/// the fallback names no guessed cause and ends with the reason the system gave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANYTHING_ELSE_PREFIX = "The app can't add files to this folder. ... The system's reason: ";
/// ```
const ANYTHING_ELSE_PREFIX: &str = "The app can't add files to this folder.\nTrack levels and your place stay in this app, on this device. The system's reason: ";

/// What:
/// `FolderWriteFailureSituation` names the situations that have a text built from a real system.
/// Why:
/// the caller shows a different text for each,
/// and a situation without a produced text is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderWriteFailureSituation = "snapshot" | "diskImage" | ...;
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FolderWriteFailureSituation {
    /// A read-only btrfs subvolume;
    /// its own flag is the only sign.
    Snapshot,
    /// An ISO 9660 or SquashFS image on something that is no disc drive.
    DiskImage,
    /// A network file system refusing the write.
    SharedFolder,
    /// A read-only connection whose device is not read-only.
    DriveConnectedReadOnly,
    /// A permission refusal in a folder another account owns.
    AnotherAccountsFolder,
    /// No signs settled another situation,
    /// so the system's reason stands.
    AnythingElse,
    /// A read-only or input/output error after an earlier write worked.
    DriveBecameReadOnly,
    /// A refused write where this installation had written before.
    FolderCouldBeWrittenBefore,
    /// The system's error for no space or an exceeded quota.
    FullDrive,
}

/// What:
/// `impl FolderWriteFailureSituation` holds the `text` method that turns one situation into the notice's words.
/// Why:
/// the design's word-for-word texts live in one match beside the variants they answer for,
/// so a new situation and its text are added in this one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FolderWriteFailureSituation { text(systemReason: string): string { ... } }
/// ```
impl FolderWriteFailureSituation {
    /// What:
    /// `text` returns the design's words for this situation with the system reason filled in where named.
    /// Why:
    /// every caller shows the same wording,
    /// and the word-for-word design text lives in one match.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// text(systemReason: string): string { switch (this) { ... } }
    /// ```
    pub fn text(
        &self,
        system_reason: &str,
    ) -> String {
        // What:     `match self` picks one arm per situation; `self` is the borrowed enum value.
        // Why:      each situation has its own design text and the fallback fills in the reason.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (this) { ... }
        // ```
        return match self {
            // What:     `String::from(...)` allocates an owned `String` copied from the static text.
            // Why:      the notice owns one growable string for the caller to show.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return SNAPSHOT_TEXT;
            // ```
            FolderWriteFailureSituation::Snapshot => String::from(SNAPSHOT_TEXT),
            // One more owned string from the static design text.
            FolderWriteFailureSituation::DiskImage => String::from(DISK_IMAGE_TEXT),
            // One more owned string from the static design text.
            FolderWriteFailureSituation::SharedFolder => String::from(SHARED_FOLDER_TEXT),
            // One more owned string from the static design text.
            FolderWriteFailureSituation::DriveConnectedReadOnly => {
                String::from(DRIVE_CONNECTED_READ_ONLY_TEXT)
            }
            // One more owned string from the static design text.
            FolderWriteFailureSituation::AnotherAccountsFolder => {
                String::from(ANOTHER_ACCOUNTS_FOLDER_TEXT)
            }
            // One more owned string from the static design text.
            FolderWriteFailureSituation::DriveBecameReadOnly => {
                String::from(DRIVE_BECAME_READ_ONLY_TEXT)
            }
            // One more owned string from the static design text.
            FolderWriteFailureSituation::FolderCouldBeWrittenBefore => {
                String::from(FOLDER_COULD_BE_WRITTEN_BEFORE_TEXT)
            }
            // One more owned string from the static design text.
            FolderWriteFailureSituation::FullDrive => String::from(FULL_DRIVE_TEXT),
            // What:     This arm builds the fallback with the system's reason at its end.
            // Why:      the design shows the reason as a sentence ending with a period.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return ANYTHING_ELSE_PREFIX + systemReason + (systemReason.endsWith(".") ? "" : ".");
            // ```
            FolderWriteFailureSituation::AnythingElse => {
                // What:     `ends_with('.')` checks whether the system text already ends a sentence.
                // Why:      the design's example ends the reason with one period, never two.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (systemReason.endsWith(".")) return ANYTHING_ELSE_PREFIX + systemReason;
                // ```
                if system_reason.ends_with('.') {
                    return format!("{ANYTHING_ELSE_PREFIX}{system_reason}");
                }
                return format!("{ANYTHING_ELSE_PREFIX}{system_reason}.");
            }
        };
    }
}

/// What:
/// `WriteFailureErrorKind` groups the write errors the decision needs.
/// Why:
/// the pure decision takes no OS error object,
/// so every measurement row is testable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WriteFailureErrorKind = "storageFull" | "readOnlyFileSystem" | "inputOutput" | "permissionDenied" | "other";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteFailureErrorKind {
    /// ENOSPC or EDQUOT from the first bytes of a write.
    StorageFull,
    /// EROFS,
    /// the read-only file system error.
    ReadOnlyFileSystem,
    /// EIO,
    /// which a drive in an error state answered on Linux.
    InputOutput,
    /// EACCES or EPERM from a refused write.
    PermissionDenied,
    /// Any other write error,
    /// which settles no situation by itself.
    Other,
}

/// What:
/// `FolderWriteFailureFacts` holds every sign the decision reads.
/// Why:
/// gathering these once lets the pure decision stay independent of the filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderWriteFailureFacts = { fileSystem?: string; ...; errorKind: WriteFailureErrorKind; systemReason: string; earlierWriteWorked: boolean };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderWriteFailureFacts {
    /// The file system name from mountinfo,
    /// such as `ext4`,
    /// `nfs4` or `squashfs`.
    pub file_system: Option<String>,
    /// Whether the mount options say `ro`;
    /// `Some(false)` says `rw`.
    pub mount_read_only: Option<bool>,
    /// Whether the superblock options say `ro`;
    /// `Some(false)` says `rw`.
    pub superblock_read_only: Option<bool>,
    /// Whether `/sys/dev/block/<major>:<minor>/ro` says the device is read-only.
    pub device_read_only: Option<bool>,
    /// Whether the device's removable flag is set.
    pub device_removable: Option<bool>,
    /// The device's SCSI type when the kernel reports one,
    /// where 5 is a disc drive.
    pub device_type: Option<u32>,
    /// Whether the btrfs subvolume's read-only flag is set;
    /// `None` when it could not be read.
    pub read_only_subvolume: Option<bool>,
    /// Whether the folder's owner is the current effective account.
    pub owner_is_current_user: Option<bool>,
    /// The write error grouped into the classes the decision reads.
    pub error_kind: WriteFailureErrorKind,
    /// The system's own message for the failed write,
    /// without Rust's numeric suffix.
    pub system_reason: String,
    /// Whether an earlier write to this folder worked;
    /// the caller supplies this.
    pub earlier_write_worked: bool,
}

/// What:
/// `FolderWriteFailureNotice` is the decided situation and its text.
/// The text's first line says what is the case and is shown bold;
/// the rest is one paragraph.
/// Why:
/// the caller needs both the variant to route a notice and the words to show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderWriteFailureNotice = { situation: FolderWriteFailureSituation; text: string };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderWriteFailureNotice {
    /// Which produced situation the signs settled.
    pub situation: FolderWriteFailureSituation,
    /// The design's text for that situation,
    /// with the system reason filled in where named.
    pub text: String,
}

/// What:
/// `is_network_file_system` says whether the file system name is a network share.
/// Why:
/// a network file system refusing a write is a shared folder whatever error it gave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isNetworkFileSystem(fileSystem?: string): boolean { ... }
/// ```
fn is_network_file_system(file_system: Option<&str>) -> bool {
    // What:     `matches!` is a Rust macro that turns a pattern test into a boolean.
    // Why:      it names the accepted network file systems once without a match arm for false.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ["nfs", "nfs4", "cifs", ...].includes(fileSystem ?? "");
    // ```
    return matches!(
        file_system,
        Some(
            "nfs"
                | "nfs4"
                | "cifs"
                | "smbfs"
                | "smb3"
                | "ceph"
                | "glusterfs"
                | "9p"
                | "afs"
                | "fuse.sshfs"
                | "davfs"
        )
    );
}

/// What:
/// `is_image_file_system` says whether the file system name belongs to disk images.
/// Why:
/// ISO 9660 and SquashFS are the image formats the design names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isImageFileSystem(fileSystem?: string): boolean { ... }
/// ```
fn is_image_file_system(file_system: Option<&str>) -> bool {
    // What:     `matches!` tests the optional name against the two image formats and gives a boolean.
    // Why:      another format must fall through to the other situations or the fallback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return fileSystem === "iso9660" || fileSystem === "squashfs";
    // ```
    return matches!(file_system, Some("iso9660" | "squashfs"));
}

/// What:
/// `connection_is_read_only` says whether the mount or its superblock is read-only.
/// Why:
/// a read-only connection with a writable device is a drive connected read-only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectionIsReadOnly(facts: FolderWriteFailureFacts): boolean { ... }
/// ```
fn connection_is_read_only(facts: &FolderWriteFailureFacts) -> bool {
    // What:     Either read-only flag must be exactly `Some(true)`.
    // Why:      `None` means the sign was not observed and must not settle the situation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return facts.mountReadOnly === true || facts.superblockReadOnly === true;
    // ```
    return facts.mount_read_only == Some(true) || facts.superblock_read_only == Some(true);
}

/// What:
/// `decide_situation` picks the situation from the facts alone.
/// Why:
/// one ordered list of the design's recognition signs keeps the decision readably in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decideSituation(facts: FolderWriteFailureFacts): FolderWriteFailureSituation
/// ```
fn decide_situation(facts: &FolderWriteFailureFacts) -> FolderWriteFailureSituation {
    // What:     No-space or quota error settles a full drive before every other sign.
    // Why:      the design recognizes it by the system error alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (facts.errorKind === "storageFull") return "fullDrive";
    // ```
    if facts.error_kind == WriteFailureErrorKind::StorageFull {
        return FolderWriteFailureSituation::FullDrive;
    }
    // What:     A set btrfs subvolume read-only flag settles a snapshot.
    // Why:      the measurement showed no other flag changes for a snapshot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (facts.readOnlySubvolume === true) return "snapshot";
    // ```
    if facts.read_only_subvolume == Some(true) {
        return FolderWriteFailureSituation::Snapshot;
    }
    // What:     An image file system on anything but a disc drive settles a disk image.
    // Why:      a disc has no text because a real disc was not produced on Linux.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isImageFileSystem(filesystem) && facts.deviceType !== 5) return "diskImage";
    // ```
    if is_image_file_system(facts.file_system.as_deref()) && facts.device_type != Some(5) {
        return FolderWriteFailureSituation::DiskImage;
    }
    // What:     A network file system refusing the write settles a shared folder.
    // Why:      the design says whatever the error is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isNetworkFileSystem(filesystem)) return "sharedFolder";
    // ```
    if is_network_file_system(facts.file_system.as_deref()) {
        return FolderWriteFailureSituation::SharedFolder;
    }
    // What:     A read-only or input/output error after an earlier write worked settles the turned-read-only drive.
    // Why:      the measurement's ext4 error state answered EIO after writes had worked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (facts.earlierWriteWorked && (kind === "readOnlyFileSystem" || kind === "inputOutput")) return "driveBecameReadOnly";
    // ```
    if facts.earlier_write_worked
        && (facts.error_kind == WriteFailureErrorKind::ReadOnlyFileSystem
            || facts.error_kind == WriteFailureErrorKind::InputOutput)
    {
        return FolderWriteFailureSituation::DriveBecameReadOnly;
    }
    // What:     Any other refused write after an earlier write worked settles a folder that could be written before.
    // Why:      the caller's earlier-write flag is the installation's cache file being there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (facts.earlierWriteWorked) return "folderCouldBeWrittenBefore";
    // ```
    if facts.earlier_write_worked {
        return FolderWriteFailureSituation::FolderCouldBeWrittenBefore;
    }
    // What:     A read-only connection to a device that is not read-only settles the connected-read-only drive.
    // Why:      the measurement's writable device had `ro=0` while its mount was read-only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (connectionIsReadOnly(facts) && facts.deviceReadOnly === false) return "driveConnectedReadOnly";
    // ```
    if connection_is_read_only(facts) && facts.device_read_only == Some(false) {
        return FolderWriteFailureSituation::DriveConnectedReadOnly;
    }
    // What:     A permission refusal in a folder owned by another account settles that situation.
    // Why:      the owner check tells it apart from one's own folder without write permission.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (facts.errorKind === "permissionDenied" && facts.ownerIsCurrentUser === false) return "anotherAccountsFolder";
    // ```
    if facts.error_kind == WriteFailureErrorKind::PermissionDenied
        && facts.owner_is_current_user == Some(false)
    {
        return FolderWriteFailureSituation::AnotherAccountsFolder;
    }
    // What:     No signs settled another situation, so the fallback names the system's reason. Tail expression.
    // Why:      the design's last text is used whenever the signs do not settle a cause.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return "anythingElse";
    // ```
    return FolderWriteFailureSituation::AnythingElse;
}

/// What:
/// `decide_folder_write_failure` decides from the facts alone.
/// Why:
/// every row of the measurement can be a test of this pure function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decideFolderWriteFailure(facts: FolderWriteFailureFacts): FolderWriteFailureNotice
/// ```
pub fn decide_folder_write_failure(facts: &FolderWriteFailureFacts) -> FolderWriteFailureNotice {
    // What:     `decide_situation` returns the variant from the signs; `&facts` lends the facts read-only.
    // Why:      the text then comes from the same variant and the system reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const situation = decideSituation(facts);
    // ```
    let situation: FolderWriteFailureSituation = decide_situation(facts);
    // What:     `situation.text` builds the design's words for that variant.
    // Why:      the notice owns both the variant and its text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { situation, text: situation.text(facts.systemReason) };
    // ```
    let text: String = situation.text(&facts.system_reason);
    return FolderWriteFailureNotice {
        situation,
        text,
    };
}

/// What:
/// `folder_write_failure_notice` gathers the folder's facts and decides the notice.
/// Why:
/// the future notice caller gives one folder,
/// one failed write's error and the earlier-write flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderWriteFailureNotice(folder: string, error: Error, earlierWriteWorked: boolean): FolderWriteFailureNotice
/// ```
pub fn folder_write_failure_notice(
    folder: &Path,
    error: &std::io::Error,
    earlier_write_worked: bool,
) -> FolderWriteFailureNotice {
    // What:     `gather_folder_write_failure_facts` reads the signs without writing to the folder.
    // Why:      only a real write decides whether a folder can be written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gathered = gatherFolderWriteFailureFacts(folder, error, earlierWriteWorked);
    // ```
    let gathered: FolderWriteFailureFacts =
        gather_folder_write_failure_facts(folder, error, earlier_write_worked);
    // What:     `decide_folder_write_failure` turns those facts into the notice. Tail expression.
    // Why:      the caller gets the situation and its text in one value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return decideFolderWriteFailure(gathered);
    // ```
    return decide_folder_write_failure(&gathered);
}

/// Tests for the decision and fact gathering in `folder_write_failure_tests.rs`.
#[cfg(test)]
#[path = "folder_write_failure_tests.rs"]
mod tests;
