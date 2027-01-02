//! What:
//!  The plain facts two plan readers check before they trust a folder or its record:
//!  the account that owns a folder,
//!  where a folder stands against that account's private mode,
//!  and where an open record's metadata stands against the folder's account.
//! Why:
//!  The add's plan reader and the removal's plan reader refuse the same wrong folder and record,
//!  and each keeps its own refusal type and sentence,
//!  so the checks that read the operating system's facts live here
//!  where both sides may use them without one side linking to the other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const owner = accountOwningFolder(common); const standing = folderStanding(planFolder, owner); const record = recordStanding(metadata, owner);
//! ```

/// A borrowed filesystem path:
/// the folder whose metadata is read.
use std::path::Path;

/// What:
///  Where a folder stands against the private `0700` folder its owning account should have.
/// Why:
///  The add and the removal refuse the same folder shapes,
///  and each turns the fact into its own refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderStanding = 'private' | 'not-a-directory' | { mode: number } | { ownedBy: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FolderStanding {
    /// A directory owned by the expected account with mode `0700`.
    Private,
    /// A path that is not a directory.
    NotADirectory,
    /// A directory whose mode is not `0700`.
    Mode(/** The permission bits that are not `0700`. */ u32),
    /// A directory owned by another account than the expected one.
    OwnedBy(/** The user number that owns the directory. */ u32),
}

/// What:
///  The account that owns a folder,
///  read from the folder's metadata.
/// Why:
///  The plan readers compare the plan folder and its records with the account that owns the common Git directory.
///
/// # Errors
/// The folder's metadata could not be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const owner = statSync(folder).uid; // 0 where the platform has no Unix accounts
/// ```
pub fn account_owning_folder(folder: &Path) -> std::io::Result<u32> {
    let metadata: std::fs::Metadata = std::fs::metadata(folder)?;
    #[cfg(unix)]
    {
        /// Adds the owner number to file metadata.
        use std::os::unix::fs::MetadataExt;
        return Ok(metadata.uid());
    }
    #[cfg(not(unix))]
    {
        drop(metadata);
        return Ok(0);
    }
}

/// What:
///  Where a folder stands against the account that should own its private `0700` mode.
/// Why:
///  The checks on its kind,
///  mode and owner run once here,
///  and each reader builds its own sentence from the plain fact.
///
/// # Errors
/// The folder's metadata could not be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standing = folderStanding(folder, owner);
/// ```
pub fn folder_standing(
    folder: &Path,
    owner: u32,
) -> std::io::Result<FolderStanding> {
    let metadata: std::fs::Metadata = std::fs::metadata(folder)?;
    if !metadata.is_dir() {
        return Ok(FolderStanding::NotADirectory);
    }
    #[cfg(unix)]
    {
        /// Adds the permission mode and owner number to file metadata.
        use std::os::unix::fs::MetadataExt;
        let mode: u32 = metadata.mode() & 0o777;
        if mode != 0o700 {
            return Ok(FolderStanding::Mode(mode));
        }
        if metadata.uid() != owner {
            return Ok(FolderStanding::OwnedBy(metadata.uid()));
        }
    }
    #[cfg(not(unix))]
    {
        let _ = (metadata, owner);
    }
    return Ok(FolderStanding::Private);
}

/// What:
///  Where an open record belongs to the account that owns its folder.
/// Why:
///  The add and the removal both compare the record's metadata owner with the folder's account,
///  and each turns the fact into its own refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordStanding = 'owned-by-the-folder-account' | { ownedBy: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecordStanding {
    /// The record's owner is the expected account.
    OwnedByTheFolder,
    /// The record is owned by another account.
    OwnedBy(/** The user number that owns the record. */ u32),
}

/// What:
///  Where an open record's metadata stands against the folder's account.
/// Why:
///  The add takes the metadata from the open file it read,
///  and the removal takes it before its own open,
///  so both hand their metadata here and each turns the fact into its own refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standing = recordStanding(metadata, folderOwner);
/// ```
pub fn record_standing(
    metadata: &std::fs::Metadata,
    owner: u32,
) -> RecordStanding {
    #[cfg(unix)]
    {
        /// Adds the owner number to file metadata.
        use std::os::unix::fs::MetadataExt;
        if metadata.uid() != owner {
            return RecordStanding::OwnedBy(metadata.uid());
        }
        return RecordStanding::OwnedByTheFolder;
    }
    #[cfg(not(unix))]
    {
        let _ = (metadata, owner);
        return RecordStanding::OwnedByTheFolder;
    }
}
