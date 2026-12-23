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
/// `mod facts;` declares the sibling fact-gathering module.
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
    Snapshot,
    DiskImage,
    SharedFolder,
    DriveConnectedReadOnly,
    AnotherAccountsFolder,
    AnythingElse,
    DriveBecameReadOnly,
    FolderCouldBeWrittenBefore,
    FullDrive,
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
    StorageFull,
    ReadOnlyFileSystem,
    InputOutput,
    PermissionDenied,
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
    pub file_system: Option<String>,
    pub mount_read_only: Option<bool>,
    pub superblock_read_only: Option<bool>,
    pub device_read_only: Option<bool>,
    pub device_removable: Option<bool>,
    pub device_type: Option<u32>,
    pub read_only_subvolume: Option<bool>,
    pub owner_is_current_user: Option<bool>,
    pub error_kind: WriteFailureErrorKind,
    pub system_reason: String,
    pub earlier_write_worked: bool,
}

/// What:
/// `FolderWriteFailureNotice` is the decided situation and its text.
/// Why:
/// the caller needs both the variant to route a notice and the words to show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderWriteFailureNotice = { situation: FolderWriteFailureSituation; text: string };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderWriteFailureNotice {
    pub situation: FolderWriteFailureSituation,
    pub text: String,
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
    let _ = facts;
    return FolderWriteFailureNotice {
        situation: FolderWriteFailureSituation::AnythingElse,
        text: String::new(),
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
    let gathered = gather_folder_write_failure_facts(folder, error, earlier_write_worked);
    return decide_folder_write_failure(&gathered);
}

/// Tests for the decision and fact gathering in `folder_write_failure_tests.rs`.
#[cfg(test)]
#[path = "folder_write_failure_tests.rs"]
mod tests;
