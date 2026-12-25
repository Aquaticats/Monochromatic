//! What one folder holds,
//! as the restore walk keeps it.

/// Import the source of the walk's listings,
/// from this crate's `folders_read_ahead.rs`.
use crate::folders_read_ahead::FoldersReadAhead;
/// Import what waiting for a folder can end with.
/// What:
///     `Waited` is this project's type from `folders_read_ahead.rs`:
///     the folder's answer,
/// word that the folder was closed,
///     or word that held songs are now to be reported.
/// Why:
///     The walk acts on each of the three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Waited } from './folders_read_ahead';
/// ```
use crate::folders_read_ahead::Waited;
/// Import what one reading of a folder says.
/// What:
///     `FolderRead` is this project's type from `folder_listing.rs`:
///     the folder's content,
/// if it could be opened,
///     and the paths that gave no answer or refused.
/// Why:
///     The walk turns a reading into its own `FolderListing`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderRead } from './folder_listing';
/// ```
use crate::folder_listing::FolderRead;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the folder entry type shared with the live scan.
use crate::scan_stream::FolderEntry;

/// Entries of one folder sorted into walk order.
pub(super) struct FolderListing {
    /// Audio files in this folder in natural name order.
    pub(super) files: Vec<PathBuf>,
    /// Listing metadata for the files whose size and times could be read.
    pub(super) entries: Vec<FolderEntry>,
    /// Subfolders in natural name order.
    pub(super) subdirs: Vec<PathBuf>,
    /// The paths nothing is known below,
    /// because they gave no answer.
    pub(super) unanswered: Vec<PathBuf>,
    /// Those of them that the system does not let the player read.
    pub(super) denied: Vec<PathBuf>,
}

/// Lists one folder into its audio files,
/// listing metadata and subfolders in natural order.
pub(super) fn read_folder(
    folders: &mut FoldersReadAhead,
    dir: &Path,
) -> FolderListing {
    // No songs are held while this is called, so no time to report them is given.
    // `Closed` comes only for a walk that was told to end,
    // which this one never is;
    // `match` then reads the folder here, as it would for `SongsDue`, which cannot come without a time.
    let read: FolderRead = match folders.get(dir, None) {
        Waited::Answered(read) => read,
        Waited::Closed | Waited::SongsDue => crate::folder_listing::read_folder_listing(dir, dir),
    };
    return listing_of(read);
}

/// What:
///      `fn listing_of(read: FolderRead) -> FolderListing` sorts one reading into the walk's own record.
///  It takes `read` itself,
///      not a loan of it,
///      so the lists in it move over without being copied.
/// Why:
///       Both ways of reading a folder here end in the same record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listingOf(read: FolderRead): FolderListing;
/// ```
pub(super) fn listing_of(read: FolderRead) -> FolderListing {
    let Some(scanned) = read.folder else {
        return FolderListing {
            files: Vec::new(),
            entries: Vec::new(),
            subdirs: Vec::new(),
            unanswered: read.unanswered,
            denied: read.denied,
        };
    };
    return FolderListing {
        files: scanned.paths,
        entries: scanned.entries,
        subdirs: scanned.subdirs,
        unanswered: read.unanswered,
        denied: read.denied,
    };
}
