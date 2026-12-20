//! Records stored by the shared Search index and the normalized search form of a folder name.
//!
//! What:
//! `FolderRecord` is one top-level folder with its normalized search text.
//! `PathReplacement` is the new paths and folder table prepared for a display-path swap.
//! `folder_record` builds one folder record with Kotlin's trim and UTF-16 length.
//! Why:
//! the index stores these values and builds replacement tables from them,
//! so keeping their layout and normalization in one sibling file leaves the index's own file under the line limit
//! and gives appends and swaps one rule for folder records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type FolderRecord = { name: string; norm: string; nlen: number; nestedOrPrefixed: boolean };
//! type PathReplacement = { paths: TextArena; trackCount: number; folders: FolderRecord[]; /* ... */ };
//! ```

/// Imports the map type for folder names to table slots.
use std::collections::HashMap;

/// Imports the text arena that stores display paths.
use crate::search_index_text::TextArena;
/// Imports the normalization that makes a folder name comparable with a query.
use crate::search_matcher::normalize_for_search;
/// Imports Kotlin's whitespace trim that the matcher and folder names share.
use crate::search_matcher::trim_kotlin_whitespace;

/// What:
///      `pub(crate) struct FolderRecord`.
///  One top-level folder with its search form.
/// Why:
///       Folders are matched on every query,
/// so their normalized names are kept ready.
/// The `Clone` derive lets a snapshot of parts copy a part's new folder records into its merged folder table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderRecord = { name: string; norm: string; nlen: number; nestedOrPrefixed: boolean };
/// ```
#[derive(Clone, Debug)]
pub(crate) struct FolderRecord {
    /// Folder name as displayed.
    pub(crate) name: String,
    /// Trimmed normalized name.
    pub(crate) norm: String,
    /// UTF-16 length of `norm`.
    pub(crate) nlen: u32,
    /// Whether a track of this folder has a subfolder or a path that starts with `Unfiled/`.
    pub(crate) nested_or_prefixed: bool,
}

/// What:
///      `pub struct PathReplacement`.
///  The new display paths of every appended track and the folder table they imply.
/// Why:
///       A scan can shrink the prefix every path shares,
///  which changes the paths pages show and the top-level folders without changing any title;
///  building this off the write lock leaves the lock holding only reference swaps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathReplacement = {
///   paths: TextArena;
///   trackCount: number;
///   folders: FolderRecord[];
///   folderSlots: Map<string, number>;
///   hasRootTrack: boolean;
///   rootPrefixed: boolean;
/// };
/// ```
#[derive(Debug)]
pub struct PathReplacement {
    /// New display path of each track,
    /// in track order.
    pub(crate) paths: TextArena,
    /// Number of tracks the paths describe;
    /// `usize` matches `SearchIndex::track_count` (not the narrower `u32` or `u64`),
    /// so the count check needs no cast.
    pub(crate) track_count: usize,
    /// Folder table of the new paths.
    pub(crate) folders: Vec<FolderRecord>,
    /// Position of each folder name in `folders`.
    pub(crate) folder_slots: HashMap<String, usize>,
    /// Whether any new path is a root-level track.
    pub(crate) has_root_track: bool,
    /// Whether any new root-level path starts with `Unfiled/`.
    pub(crate) root_prefixed: bool,
}

/// What:
///      `pub(crate) fn folder_record(name: String, nested_or_prefixed: bool) -> FolderRecord`.
///  Builds one folder record with its normalized search form and length.
/// Why:
///       Appends and path replacements must normalize and measure a folder name by one rule,
///  so both build records through this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderRecord = (name: string, nestedOrPrefixed: boolean): FolderRecord => {
///   const norm = trimKotlinWhitespace(normalizeForSearch(name));
///   return { name, norm, nlen: utf16Length(norm), nestedOrPrefixed };
/// };
/// ```
pub(crate) fn folder_record(
    name: String,
    nested_or_prefixed: bool,
) -> FolderRecord {
    // Normalize the folder name and trim it with Kotlin's whitespace rule for both callers;
    // `.to_string()` copies the borrowed normalized slice into an owned `String`.
    let norm: String = trim_kotlin_whitespace(&normalize_for_search(&name)).to_string();
    // Store the UTF-16 length because result ordering compares it with Kotlin's string length.
    let nlen: u32 = u32::try_from(norm.encode_utf16().count()).expect("a folder name is short");
    return FolderRecord {
        name,
        norm,
        nlen,
        nested_or_prefixed,
    };
}

/// What:
///      `pub(crate) fn folder_table_heap_bytes(folders: &[FolderRecord], folder_slots: &HashMap<String, usize>) -> usize`.
///  Estimates the heap bytes of a folder table and its name-to-slot map.
/// Why:
///       The whole index,
///  a prepared path replacement and a snapshot of parts all hold a folder table,
///  and each measurement must count the record vector,
///  the owned names and normalized text and the slot map by one rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderTableHeapBytes = (folders: FolderRecord[], slots: Map<string, number>): number =>
///   folders.length * recordSize + sum(names) + slots.size * (keySize + valueSize);
/// ```
pub(crate) fn folder_table_heap_bytes(
    folders: &[FolderRecord],
    folder_slots: &HashMap<String, usize>,
) -> usize {
    // Count the record entries the table holds.
    let mut total: usize = folders.len() * std::mem::size_of::<FolderRecord>();
    // Count each record's owned name and normalized name buffers.
    for folder in folders {
        total += folder.name.capacity() + folder.norm.capacity();
    }
    // Count the slot map's table entries and each owned key string.
    total += folder_slots.capacity()
        * (std::mem::size_of::<String>() + std::mem::size_of::<usize>() + 1);
    for name in folder_slots.keys() {
        total += name.capacity();
    }
    return total;
}

/// Methods of `PathReplacement`.
impl PathReplacement {
    /// What:
    /// `heap_bytes` estimates the memory a prepared replacement holds:
    /// its new path arena and the folder table those paths imply.
    /// Why:
    /// a measurement of the swap while old and new paths coexist adds this to the old index's bytes.
    #[cfg(test)]
    pub(crate) fn heap_bytes(&self) -> usize {
        // Count the new path arena and the new folder table with its slot map.
        return self.paths.heap_bytes()
            + folder_table_heap_bytes(&self.folders, &self.folder_slots);
    }
}
