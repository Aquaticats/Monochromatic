//! The folders whose changes the watcher of the Source Root never tells.
//!
//! What:
//! the watcher (`package/debounced-folder-watch/core-rust`) knows nothing of this player,
//! so it is told the two kinds of folder to leave out:
//! the player's own hidden cache folder,
//! and a drive's trash.
//! Why:
//! writing the cache must never wake a refresh or a rescan,
//! and nothing in a trash is a track.

/// Import the type of one file or folder name.
/// What:
///     `OsStr` is a borrowed name as the operating system holds it;
/// its sibling `str` must be valid UTF-8.
/// Why:
///     The watcher asks about each name,
/// which need not be valid UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Names are strings, so there is nothing to import.
/// ```
use std::ffi::OsStr;

/// Import the record of the two questions the watcher asks.
/// What:
///     `IgnoredFolders` holds one question for names anywhere in a path and one for names below the watched folder.
/// Why:
///     This file fills it in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type IgnoredFolders } from "monochromatic-debounced-folder-watch";
/// ```
use monochromatic_debounced_folder_watch::IgnoredFolders;

/// What:
///     `fn is_the_cache_folder(name: &OsStr) -> bool` says whether a name is that of the hidden cache folder.
/// Why:
///     Every app writes into that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTheCacheFolder = (name: string): boolean => name === CACHE_FOLDER_NAME;
/// ```
fn is_the_cache_folder(name: &OsStr) -> bool {
    return name == crate::music_folder_cache::CACHE_FOLDER_NAME;
}

/// What:
///     `pub(crate) const IGNORED_BY_THE_WATCHER: IgnoredFolders` is the filled-in record;
///     `pub(crate)` shows it to this crate only.
/// Why:
///     The running app and the watcher's tests watch with the same rules.
///     The cache folder counts anywhere in a path;
///     a trash counts only below the opened folder,
///     so a folder opened on purpose inside a trash is watched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const IGNORED_BY_THE_WATCHER = { anywhere: isTheCacheFolder, belowTheWatchedFolder: isTrashFolderName };
/// ```
pub(crate) const IGNORED_BY_THE_WATCHER: IgnoredFolders = IgnoredFolders {
    anywhere: is_the_cache_folder,
    below_the_watched_folder: crate::trash_folders::is_trash_folder_name,
};
