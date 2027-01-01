//! Tests for `folder_write_failure` and its Linux fact gathering.
//!
//! What:
//! each row of the Linux measurement in
//! [`doc/audit/music-player-how-linux-tells-folders-that-cannot-be-written-apart-2026-12-23.md`](../../../doc/audit/music-player-how-linux-tells-folders-that-cannot-be-written-apart-2026-12-23.md)
//! is rebuilt as `FolderWriteFailureFacts`,
//! so the pure decision is checked row by row without mounting anything.
//! Why:
//! the measurement produced each situation on a real system;
//! these tests keep the decision and its wording aligned with those signs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // vitest suite over pure facts and the choice of a mount
//! ```

/// Imports everything from the parent module under test.
use super::*;

/// Imports the mount entry type and its choice from a table,
/// as the fact gathering uses them.
use super::facts::{
    MountEntry,
    mount_of,
};

/// What:
/// `facts_with` builds a fact set with every sign unknown except the write error and the earlier-write flag.
/// Why:
/// each measurement row then sets only the signs that row recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function factsWith(kind: WriteFailureErrorKind, earlier: boolean): FolderWriteFailureFacts { ... }
/// ```
fn facts_with(
    kind: WriteFailureErrorKind,
    earlier_write_worked: bool,
) -> FolderWriteFailureFacts {
    // What:     A struct literal with every optional sign set to `None`. Tail expression.
    // Why:      `None` means the sign was not observed or is not true, so it cannot settle a situation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { fileSystem: undefined, mountReadOnly: undefined, ..., errorKind: kind, earlierWriteWorked: earlier };
    // ```
    return FolderWriteFailureFacts {
        file_system: None,
        mount_read_only: None,
        superblock_read_only: None,
        device_read_only: None,
        device_removable: None,
        device_type: None,
        read_only_subvolume: None,
        owner_is_current_user: None,
        error_kind: kind,
        system_reason: String::from("Permission denied"),
        earlier_write_worked,
    };
}

/// What:
/// `assert_notice` checks the decided situation and that the text still matches the design.
/// Why:
/// one helper keeps every measurement test naming both the situation and its words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertNotice(facts: FolderWriteFailureFacts, situation: FolderWriteFailureSituation, text: string): void { ... }
/// ```
fn assert_notice(
    facts: &FolderWriteFailureFacts,
    situation: FolderWriteFailureSituation,
    text: &str,
) {
    // What:     `decide_folder_write_failure` returns the notice for these facts; `&facts` lends it read-only.
    // Why:      the pure decision must answer the row's situation and the design's text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notice = decideFolderWriteFailure(facts);
    // ```
    let notice: FolderWriteFailureNotice = decide_folder_write_failure(facts);
    assert_eq!(notice.situation, situation);
    assert_eq!(notice.text, text);
}

/// What:
/// `SNAPSHOT_TEXT` is the design's text for a read-only btrfs snapshot.
/// Why:
/// the test compares word for word with the notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SNAPSHOT_TEXT = "This is a snapshot, ...";
/// ```
const SNAPSHOT_TEXT: &str = "This is a snapshot, so nothing in it can change.\nTrack levels and your place stay in this app, on this computer.";

/// The design's text for a disk image,
/// with "disk image" in the first words.
const DISK_IMAGE_TEXT: &str = "This is a disk image, so nothing in it can change.\nTrack levels and your place stay in this app, on this computer.";

/// The design's text for a shared folder.
const SHARED_FOLDER_TEXT: &str = "This shared folder is read-only for you.\nTrack levels and your place stay in this app, on this computer. If whoever shares it lets you add files, the levels are kept with the music, for everyone who plays from it.";

/// The design's text for a drive connected read-only.
const DRIVE_CONNECTED_READ_ONLY_TEXT: &str = "This drive is connected read-only.\nTrack levels and your place stay in this app, on this computer. Once it is connected with write access, they are kept with your music.";

/// The design's text for another account's folder.
const ANOTHER_ACCOUNTS_FOLDER_TEXT: &str = "This folder belongs to another account.\nTrack levels and your place stay in this app, in your account.";

/// The design's text for a drive that turned read-only while in use.
const DRIVE_BECAME_READ_ONLY_TEXT: &str = "This drive has just become read-only.\nYour music keeps playing, and new track levels stay in this app for now. Systems can do this when a drive reports errors, so it is worth checking the drive and your backup.";

/// The design's text for a folder that could be written before.
const FOLDER_COULD_BE_WRITTEN_BEFORE_TEXT: &str = "The app can no longer add files to this folder.\nIt still uses the track levels that are there. New ones, and your place, stay in this app until it can.";

/// The design's text for a full drive.
const FULL_DRIVE_TEXT: &str =
    "This drive is full.\nNew track levels and your place stay in this app until there is room.";

/// The design's text for anything else,
/// with the system's own reason filled in.
const ANYTHING_ELSE_PERMISSION_DENIED_TEXT: &str = "The app can't add files to this folder.\nTrack levels and your place stay in this app, on this device. The system's reason: Permission denied.";

/// An ISO 9660 loop image refuses creation with EROFS and has no disc drive.
#[test]
fn an_iso_image_is_a_disk_image() {
    let mut facts = facts_with(WriteFailureErrorKind::ReadOnlyFileSystem, false);
    facts.file_system = Some(String::from("iso9660"));
    facts.mount_read_only = Some(true);
    facts.superblock_read_only = Some(true);
    facts.owner_is_current_user = Some(false);
    facts.device_read_only = Some(true);
    facts.device_removable = Some(false);
    assert_notice(
        &facts,
        FolderWriteFailureSituation::DiskImage,
        DISK_IMAGE_TEXT,
    );
}

/// A SquashFS image mounted read-write refuses creation with EROFS and has a read-only superblock.
#[test]
fn a_squashfs_image_is_a_disk_image() {
    let mut facts = facts_with(WriteFailureErrorKind::ReadOnlyFileSystem, false);
    facts.file_system = Some(String::from("squashfs"));
    facts.mount_read_only = Some(false);
    facts.superblock_read_only = Some(true);
    facts.owner_is_current_user = Some(false);
    facts.device_read_only = Some(false);
    facts.device_removable = Some(false);
    assert_notice(
        &facts,
        FolderWriteFailureSituation::DiskImage,
        DISK_IMAGE_TEXT,
    );
}

/// A read-only btrfs subvolume shows none of the mount or device flags;
/// only its own flag says snapshot.
#[test]
fn a_read_only_btrfs_subvolume_is_a_snapshot() {
    let mut facts = facts_with(WriteFailureErrorKind::ReadOnlyFileSystem, false);
    facts.file_system = Some(String::from("btrfs"));
    facts.mount_read_only = Some(false);
    facts.superblock_read_only = Some(false);
    facts.read_only_subvolume = Some(true);
    facts.owner_is_current_user = Some(true);
    facts.device_read_only = Some(false);
    facts.device_removable = Some(false);
    assert_notice(&facts, FolderWriteFailureSituation::Snapshot, SNAPSHOT_TEXT);
}

/// An ext4 drive mounted read-only has a read-only connection and a writable device.
#[test]
fn a_read_only_mount_of_a_writable_device_is_a_drive_connected_read_only() {
    let mut facts = facts_with(WriteFailureErrorKind::ReadOnlyFileSystem, false);
    facts.file_system = Some(String::from("ext4"));
    facts.mount_read_only = Some(true);
    facts.superblock_read_only = Some(true);
    facts.owner_is_current_user = Some(true);
    facts.device_read_only = Some(false);
    facts.device_removable = Some(false);
    assert_notice(
        &facts,
        FolderWriteFailureSituation::DriveConnectedReadOnly,
        DRIVE_CONNECTED_READ_ONLY_TEXT,
    );
}

/// A read-only bind mount has a read-only mount but a read-write superblock and device.
#[test]
fn a_read_only_bind_mount_is_a_drive_connected_read_only() {
    let mut facts = facts_with(WriteFailureErrorKind::ReadOnlyFileSystem, false);
    facts.file_system = Some(String::from("ext4"));
    facts.mount_read_only = Some(true);
    facts.superblock_read_only = Some(false);
    facts.owner_is_current_user = Some(true);
    facts.device_read_only = Some(false);
    facts.device_removable = Some(false);
    assert_notice(
        &facts,
        FolderWriteFailureSituation::DriveConnectedReadOnly,
        DRIVE_CONNECTED_READ_ONLY_TEXT,
    );
}

/// A write-protected device that is not removable fits no text built from a real system and falls back.
#[test]
fn a_write_protected_non_removable_device_is_anything_else() {
    let mut facts = facts_with(WriteFailureErrorKind::ReadOnlyFileSystem, false);
    facts.file_system = Some(String::from("ext4"));
    facts.mount_read_only = Some(true);
    facts.superblock_read_only = Some(true);
    facts.owner_is_current_user = Some(true);
    facts.device_read_only = Some(true);
    facts.device_removable = Some(false);
    assert_notice(
        &facts,
        FolderWriteFailureSituation::AnythingElse,
        ANYTHING_ELSE_PERMISSION_DENIED_TEXT,
    );
}

/// An ext4 drive that answered EIO after an earlier write worked has just turned read-only.
#[test]
fn an_input_output_error_after_an_earlier_write_is_a_drive_that_turned_read_only() {
    let mut facts = facts_with(WriteFailureErrorKind::InputOutput, true);
    facts.file_system = Some(String::from("ext4"));
    facts.mount_read_only = Some(false);
    facts.superblock_read_only = Some(false);
    facts.owner_is_current_user = Some(true);
    facts.device_read_only = Some(false);
    facts.device_removable = Some(false);
    assert_notice(
        &facts,
        FolderWriteFailureSituation::DriveBecameReadOnly,
        DRIVE_BECAME_READ_ONLY_TEXT,
    );
}

/// An input/output error with no earlier successful write does not settle a cause.
#[test]
fn an_input_output_error_without_an_earlier_write_is_anything_else() {
    let mut facts = facts_with(WriteFailureErrorKind::InputOutput, false);
    facts.file_system = Some(String::from("ext4"));
    facts.mount_read_only = Some(false);
    facts.superblock_read_only = Some(false);
    facts.owner_is_current_user = Some(true);
    facts.device_read_only = Some(false);
    facts.device_removable = Some(false);
    facts.system_reason = String::from("Input/output error");
    assert_notice(
        &facts,
        FolderWriteFailureSituation::AnythingElse,
        "The app can't add files to this folder.\nTrack levels and your place stay in this app, on this device. The system's reason: Input/output error.",
    );
}

/// A read-only NTFS mount on this system fits no produced situation and falls back.
#[test]
fn a_read_only_ntfs_mount_is_anything_else() {
    let mut facts = facts_with(WriteFailureErrorKind::ReadOnlyFileSystem, false);
    facts.file_system = Some(String::from("ntfs3"));
    facts.mount_read_only = Some(true);
    facts.superblock_read_only = Some(true);
    facts.owner_is_current_user = Some(false);
    facts.device_read_only = Some(true);
    facts.device_removable = Some(false);
    assert_notice(
        &facts,
        FolderWriteFailureSituation::AnythingElse,
        ANYTHING_ELSE_PERMISSION_DENIED_TEXT,
    );
}

/// A folder owned by another account whose write answers EACCES belongs to another account.
#[test]
fn another_accounts_folder_is_named_as_another_accounts_folder() {
    let mut facts = facts_with(WriteFailureErrorKind::PermissionDenied, false);
    facts.file_system = Some(String::from("ext4"));
    facts.mount_read_only = Some(false);
    facts.superblock_read_only = Some(false);
    facts.owner_is_current_user = Some(false);
    facts.device_read_only = Some(false);
    facts.device_removable = Some(false);
    assert_notice(
        &facts,
        FolderWriteFailureSituation::AnotherAccountsFolder,
        ANOTHER_ACCOUNTS_FOLDER_TEXT,
    );
}

/// One's own folder without write permission is not another account's folder.
#[test]
fn an_own_folder_without_write_permission_is_anything_else() {
    let mut facts = facts_with(WriteFailureErrorKind::PermissionDenied, false);
    facts.file_system = Some(String::from("ext4"));
    facts.mount_read_only = Some(false);
    facts.superblock_read_only = Some(false);
    facts.owner_is_current_user = Some(true);
    facts.device_read_only = Some(false);
    facts.device_removable = Some(false);
    assert_notice(
        &facts,
        FolderWriteFailureSituation::AnythingElse,
        ANYTHING_ELSE_PERMISSION_DENIED_TEXT,
    );
}

/// A full tmpfs refuses the first bytes with ENOSPC after the file is made.
#[test]
fn a_full_tmpfs_is_a_full_drive() {
    let mut facts = facts_with(WriteFailureErrorKind::StorageFull, false);
    facts.file_system = Some(String::from("tmpfs"));
    facts.owner_is_current_user = Some(false);
    facts.system_reason = String::from("No space left on device");
    assert_notice(
        &facts,
        FolderWriteFailureSituation::FullDrive,
        FULL_DRIVE_TEXT,
    );
}

/// A full ext4 drive refuses the first bytes with ENOSPC after the file is made.
#[test]
fn a_full_ext4_drive_is_a_full_drive() {
    let mut facts = facts_with(WriteFailureErrorKind::StorageFull, false);
    facts.file_system = Some(String::from("ext4"));
    facts.mount_read_only = Some(false);
    facts.superblock_read_only = Some(false);
    facts.owner_is_current_user = Some(false);
    facts.device_read_only = Some(false);
    facts.device_removable = Some(false);
    facts.system_reason = String::from("No space left on device");
    assert_notice(
        &facts,
        FolderWriteFailureSituation::FullDrive,
        FULL_DRIVE_TEXT,
    );
}

/// A read-only NFS export answers EROFS on a mount that has no read-only flag.
#[test]
fn a_read_only_nfs_export_is_a_shared_folder() {
    let mut facts = facts_with(WriteFailureErrorKind::ReadOnlyFileSystem, false);
    facts.file_system = Some(String::from("nfs4"));
    facts.mount_read_only = Some(false);
    facts.superblock_read_only = Some(false);
    facts.owner_is_current_user = Some(false);
    assert_notice(
        &facts,
        FolderWriteFailureSituation::SharedFolder,
        SHARED_FOLDER_TEXT,
    );
}

/// A read-only NFS export owned by the current account is still a shared folder.
#[test]
fn a_read_only_nfs_export_owned_by_the_user_is_a_shared_folder() {
    let mut facts = facts_with(WriteFailureErrorKind::ReadOnlyFileSystem, false);
    facts.file_system = Some(String::from("nfs4"));
    facts.mount_read_only = Some(false);
    facts.superblock_read_only = Some(false);
    facts.owner_is_current_user = Some(true);
    assert_notice(
        &facts,
        FolderWriteFailureSituation::SharedFolder,
        SHARED_FOLDER_TEXT,
    );
}

/// A read-only SMB share answers EACCES on a writable mount and is still a shared folder.
#[test]
fn a_read_only_smb_share_is_a_shared_folder() {
    let mut facts = facts_with(WriteFailureErrorKind::PermissionDenied, false);
    facts.file_system = Some(String::from("cifs"));
    facts.mount_read_only = Some(false);
    facts.superblock_read_only = Some(false);
    facts.owner_is_current_user = Some(true);
    assert_notice(
        &facts,
        FolderWriteFailureSituation::SharedFolder,
        SHARED_FOLDER_TEXT,
    );
}

/// A refused write after an earlier one worked is a folder that could be written before.
#[test]
fn a_refused_write_after_an_earlier_write_is_a_folder_that_could_be_written_before() {
    let mut facts = facts_with(WriteFailureErrorKind::PermissionDenied, true);
    facts.file_system = Some(String::from("ext4"));
    facts.mount_read_only = Some(false);
    facts.superblock_read_only = Some(false);
    facts.owner_is_current_user = Some(true);
    facts.device_read_only = Some(false);
    facts.device_removable = Some(false);
    assert_notice(
        &facts,
        FolderWriteFailureSituation::FolderCouldBeWrittenBefore,
        FOLDER_COULD_BE_WRITTEN_BEFORE_TEXT,
    );
}

/// A disc image on a disc drive is not called a disk image without a disc text to give it.
#[test]
fn a_disc_image_on_a_disc_drive_is_not_a_disk_image() {
    let mut facts = facts_with(WriteFailureErrorKind::ReadOnlyFileSystem, false);
    facts.file_system = Some(String::from("iso9660"));
    facts.mount_read_only = Some(true);
    facts.superblock_read_only = Some(true);
    facts.device_read_only = Some(true);
    facts.device_removable = Some(false);
    facts.device_type = Some(5);
    assert_notice(
        &facts,
        FolderWriteFailureSituation::AnythingElse,
        ANYTHING_ELSE_PERMISSION_DENIED_TEXT,
    );
}

/// The anything-else text puts the system's own reason at its end.
#[test]
fn anything_else_puts_the_systems_own_reason_at_its_end() {
    let mut facts = facts_with(WriteFailureErrorKind::Other, false);
    facts.system_reason = String::from("Operation not permitted");
    assert_notice(
        &facts,
        FolderWriteFailureSituation::AnythingElse,
        "The app can't add files to this folder.\nTrack levels and your place stay in this app, on this device. The system's reason: Operation not permitted.",
    );
}

/// A btrfs snapshot whose flag could not be read is not guessed;
/// its mount flags are rw.
#[test]
fn an_unreadable_subvolume_flag_does_not_guess_a_snapshot() {
    let mut facts = facts_with(WriteFailureErrorKind::ReadOnlyFileSystem, false);
    facts.file_system = Some(String::from("btrfs"));
    facts.mount_read_only = Some(false);
    facts.superblock_read_only = Some(false);
    facts.owner_is_current_user = Some(true);
    facts.device_read_only = Some(false);
    facts.device_removable = Some(false);
    assert_notice(
        &facts,
        FolderWriteFailureSituation::AnythingElse,
        ANYTHING_ELSE_PERMISSION_DENIED_TEXT,
    );
}

/// A system reason that already ends a sentence receives no second period.
#[test]
fn a_system_reason_that_already_ends_a_sentence_gets_no_second_period() {
    let mut facts = facts_with(WriteFailureErrorKind::Other, false);
    facts.system_reason = String::from("Denied.");
    assert_notice(
        &facts,
        FolderWriteFailureSituation::AnythingElse,
        "The app can't add files to this folder.\nTrack levels and your place stay in this app, on this device. The system's reason: Denied.",
    );
}

/// The one-call function gathers a vanished folder's facts and returns the fallback with the system reason.
#[test]
fn the_one_call_function_gathers_and_decides() {
    // What:     A disposable path under the test build directory that no test creates.
    // Why:      the call must not touch the real home folder or a real library.
    //
    // In TS you'd write (pseudocode):
    // const folder = path.join(scratchRoot(), "one-call-folder-that-vanished");
    let folder = crate::test_scratch::scratch_root().join("one-call-folder-that-vanished");
    // What:     A real permission-denied OS error.
    // Why:      the fallback text must fill in the system's own reason.
    //
    // In TS you'd write (pseudocode):
    // const error = Object.assign(new Error("Permission denied"), { errno: 13 });
    let error = std::io::Error::from_raw_os_error(codes::REFUSED);
    // What:     `folder_write_failure_notice` gathers and decides in one call.
    // Why:      this is the entry point the future notice caller will use.
    //
    // In TS you'd write (pseudocode):
    // const notice = folderWriteFailureNotice(folder, error, false);
    let notice = folder_write_failure_notice(&folder, &error, false);
    assert_eq!(notice.situation, FolderWriteFailureSituation::AnythingElse);
    assert!(
        notice.text.ends_with(codes::REFUSED_TEXT),
        "the notice ends with the system reason; got {:?}",
        notice.text
    );
}

/// Each sign of the mount under a folder comes from that mount's line.
#[test]
fn the_mount_of_a_folder_is_the_deepest_one_and_the_one_on_top() {
    // What:     A stand-in in the documented `/proc/self/mountinfo` format: a space written as `\040`,
    //           a mount inside another, a folder whose name only starts like a mount's,
    //           and two mounts on one point.
    // Why:      each is a case the choice must get right.
    let table: &[u8] = b"36 1 8:1 / / rw - ext4 /dev/sda1 rw\n37 36 8:2 / /mnt/with\\040space rw - vfat /dev/sdb1 rw\n38 37 8:3 / /mnt/with\\040space/nested ro - xfs /dev/sdc1 rw\n39 36 8:4 / /music rw - btrfs /dev/sdd1 ro\n40 39 8:5 / /music relatime - f2fs /dev/sde1 size=1";
    // What:     `of` is a small named function inside the test: the mount of one folder.
    let of = |folder: &str| return mount_of(table, std::path::Path::new(folder)).expect("a mount");
    let nested: MountEntry = of("/mnt/with space/nested/music");
    assert_eq!(
        (nested.file_system.as_str(), nested.mount_read_only),
        ("xfs", Some(true))
    );
    assert_eq!((nested.device_major, nested.device_minor), (8, 3));
    assert_eq!(of("/music2/album").file_system, "ext4");
    let stacked: MountEntry = of("/music/album");
    assert_eq!(stacked.file_system, "f2fs");
    // Why:      an option list with neither word leaves the flag unknown.
    assert_eq!(
        (stacked.mount_read_only, stacked.superblock_read_only),
        (None, None)
    );
}

/// A mount over a parent folder hides the mounts that were below it.
#[test]
fn a_mount_over_a_parent_hides_the_deeper_mount_below_it() {
    // What:     A stand-in table: a drive at `/media/x/music`, then another mounted over `/media/x`.
    // Why:      the folder is on the drive mounted later, although the hidden mount point is longer.
    //
    // In TS you'd write (pseudocode):
    // const table = [root, hidden, over].join("\n");
    let table: &[u8] = b"36 1 8:1 / / rw - ext4 /dev/sda1 rw\n37 36 8:2 / /media/x/music rw - vfat /dev/sdb1 rw\n38 36 8:3 / /media/x ro - xfs /dev/sdc1 rw";
    let chosen: Option<MountEntry> = mount_of(table, std::path::Path::new("/media/x/music/album"));
    assert_eq!(
        chosen.map(|entry| return entry.file_system),
        Some(String::from("xfs"))
    );
}

/// A folder that vanished before it could be asked gives only the system reason,
/// not a guessed cause.
#[test]
fn a_missing_folder_does_not_guess_a_cause() {
    // What:     `scratch_root()` is the test build directory; a child path there does not exist.
    // Why:      the gather function must survive a vanished folder without touching the real home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = path.join(scratchRoot(), "folder-that-vanished");
    // ```
    let folder = crate::test_scratch::scratch_root().join("folder-that-vanished");
    // What:     A real `std::io::Error` carrying the permission-denied OS error and a message.
    // Why:      the notice still shows the system's own reason when no sign about the folder can be read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error = new Error("Permission denied");
    // ```
    let error = std::io::Error::from_raw_os_error(codes::REFUSED);
    // What:     `gather_folder_write_failure_facts` reads what it can without writing or using access().
    // Why:      the pure decision then has only the error and the caller's earlier-write flag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const facts = gatherFolderWriteFailureFacts(folder, error, false);
    // ```
    let gathered = gather_folder_write_failure_facts(&folder, &error, false);
    assert_eq!(gathered.file_system, None);
    assert_eq!(gathered.owner_is_current_user, None);
    assert!(!gathered.earlier_write_worked);
    // What:     `decide_folder_write_failure` turns the gathered facts into the notice.
    // Why:      with no folder facts the answer is anything else, naming the system reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notice = decideFolderWriteFailure(gathered);
    // ```
    let notice = decide_folder_write_failure(&gathered);
    assert_eq!(notice.situation, FolderWriteFailureSituation::AnythingElse);
    assert!(
        notice.text.ends_with(codes::REFUSED_TEXT),
        "the notice ends with the system reason; got {:?}",
        notice.text
    );
}

/// The numbers the running system gives for the write errors the player names.
#[cfg(unix)]
mod codes {
    /// `ENOSPC`,
    /// no space left on the device.
    pub(super) const FULL: i32 = libc::ENOSPC;
    /// `EDQUOT`,
    /// the account's quota is used up.
    pub(super) const QUOTA: i32 = libc::EDQUOT;
    /// `EROFS`,
    /// a read-only file system.
    pub(super) const READ_ONLY: i32 = libc::EROFS;
    /// `EIO`,
    /// the drive failed to carry the write out.
    pub(super) const BROKEN: i32 = libc::EIO;
    /// `EACCES`,
    /// the account may not write there.
    pub(super) const REFUSED: i32 = libc::EACCES;
    /// How the general notice ends for a refused write.
    pub(super) const REFUSED_TEXT: &str = "The system's reason: Permission denied.";
}

/// The same errors as Windows numbers them.
#[cfg(windows)]
mod codes {
    /// `ERROR_DISK_FULL`.
    pub(super) const FULL: i32 = 112;
    /// `ERROR_DISK_QUOTA_EXCEEDED`.
    pub(super) const QUOTA: i32 = 1295;
    /// `ERROR_WRITE_PROTECT`.
    pub(super) const READ_ONLY: i32 = 19;
    /// `ERROR_IO_DEVICE`.
    pub(super) const BROKEN: i32 = 1117;
    /// `ERROR_ACCESS_DENIED`.
    pub(super) const REFUSED: i32 = 5;
    /// How the general notice ends for a refused write:
    /// Windows says `Access is denied.` and Wine `Access denied.`.
    pub(super) const REFUSED_TEXT: &str = "denied.";
}

/// What:
/// `situation_of` gathers and decides for one system error number on a folder that does not exist,
/// so no sign of a mount or an owner can be read.
/// Why:
/// what is left is what the error alone tells on each system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const situationOf = (code: number, earlier: boolean) => notice(path, errorFrom(code), earlier).situation;
/// ```
fn situation_of(
    code: i32,
    earlier_write_worked: bool,
) -> FolderWriteFailureSituation {
    let folder = crate::test_scratch::scratch_root().join("folder-that-vanished");
    let error = std::io::Error::from_raw_os_error(code);
    return folder_write_failure_notice(&folder, &error, earlier_write_worked).situation;
}

#[test]
fn a_write_with_no_room_left_is_a_full_drive_on_each_system() {
    assert_eq!(
        situation_of(codes::FULL, false),
        FolderWriteFailureSituation::FullDrive
    );
    assert_eq!(
        situation_of(codes::QUOTA, true),
        FolderWriteFailureSituation::FullDrive
    );
}

#[test]
fn a_drive_that_turns_read_only_or_fails_is_named_on_each_system() {
    assert_eq!(
        situation_of(codes::READ_ONLY, true),
        FolderWriteFailureSituation::DriveBecameReadOnly
    );
    assert_eq!(
        situation_of(codes::BROKEN, true),
        FolderWriteFailureSituation::DriveBecameReadOnly
    );
    assert_eq!(
        situation_of(codes::REFUSED, true),
        FolderWriteFailureSituation::FolderCouldBeWrittenBefore
    );
    assert_eq!(
        situation_of(codes::READ_ONLY, false),
        FolderWriteFailureSituation::AnythingElse
    );
}
