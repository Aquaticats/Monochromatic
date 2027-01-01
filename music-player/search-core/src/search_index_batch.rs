//! Batch preparation for the shared Search index:
//! everything about a group of new tracks that can be computed without touching the index.
//!
//! What:
//! `prepare_batch` normalizes each title,
//! counts its UTF-16 length,
//! collects the first-character and first-two-character keys of its word starts,
//! and notes which top-level folders it names.
//! Why:
//! D112 appends tracks under a write lock that holds only the push,
//! so every cost that grows with the text
//! (normalization,
//! key extraction,
//! sorting keys into runs) happens here,
//! on the caller's thread,
//! before the lock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const prepareBatch = (paths: string[]): PreparedBatch => ({ norm: paths.map(normalizeTitle), keys: wordStartKeys(...) });
//! ```

/// Imports the map type that collects the folders a batch mentions.
use std::collections::HashMap;

/// Imports the folder record and its builder that turn sorted sightings into a folder table.
use crate::search_index_records::{
    FolderRecord,
    folder_record,
};
/// Imports the text arena and the title normalization that fill it.
use crate::search_index_text::{
    TextArena,
    normalize_title_into,
};
/// Imports the shared rule for where a term may begin and the test for a word separator.
use crate::search_matcher_term_start::{
    is_word_separator,
    may_term_begin,
};
/// Imports the title that a track shows.
use crate::track_entries::track_title_for;

/// What:
///      `pub(crate) const UNFILED_PREFIX: &str = "Unfiled/"`.
///  The path prefix that marks a root-level track as filed under a folder named `Unfiled`.
/// Why:
///       The folder index treats the root-level group as a real folder only when one of its tracks starts with this
///  prefix,
/// so the batch records whether any track does.
pub(crate) const UNFILED_PREFIX: &str = "Unfiled/";

/// What:
///      `pub(crate) struct FolderSighting { name, nested_or_prefixed }`.
///  A top-level folder named by a batch.
/// Why:
///       The index lists each folder once;
/// the flag decides,
/// for a folder named `Unfiled`,
/// whether it is a real folder or the root-level group's namesake.
#[derive(Debug)]
pub(crate) struct FolderSighting {
    /// First path segment of at least one track with two or more segments.
    pub(crate) name: String,
    /// Whether a track of this folder has a subfolder or a path that starts with `Unfiled/`.
    pub(crate) nested_or_prefixed: bool,
}

/// What:
///      `pub(crate) struct PreparedBatch`.
///  A group of tracks,
/// ready to be appended with a push.
/// Why:
///       Holding the arenas,
/// lengths,
/// sorted key lists and folder notes lets the index append in time proportional to a copy,
/// not to normalization.
#[derive(Debug)]
pub struct PreparedBatch {
    /// Display paths of the batch tracks,
    /// in batch order.
    pub(crate) paths: TextArena,
    /// Trimmed normalized titles,
    /// in batch order.
    pub(crate) norm: TextArena,
    /// UTF-16 length of each normalized title.
    pub(crate) nlen: Vec<u32>,
    /// Word-start first characters with the batch-local track number,
    /// sorted by character then number.
    pub(crate) by_first: Vec<(char, u32)>,
    /// Word-start first character pairs with the batch-local track number,
    /// sorted by pair then number.
    pub(crate) by_pair: Vec<((char, char), u32)>,
    /// Top-level folders named by tracks with two or more segments.
    pub(crate) folders: Vec<FolderSighting>,
    /// Whether any track in the batch has fewer than two segments.
    pub(crate) has_root_track: bool,
    /// Whether a root-level track in the batch starts with `Unfiled/`.
    pub(crate) root_prefixed: bool,
}

/// What:
///      `fn word_start_keys(norm: &str, firsts: &mut Vec<char>, pairs: &mut Vec<(char, char)>)`.
///  Lists the distinct start keys of one normalized title.
/// Why:
///       A query term can match only where the shared start rule allows it,
/// so a track belongs in the bucket of each first character
///  and first character pair found at an allowed start.
/// A separator never starts a bucket key.
fn word_start_keys(
    norm: &str,
    firsts: &mut Vec<char>,
    pairs: &mut Vec<(char, char)>,
) {
    firsts.clear();
    pairs.clear();
    let mut earlier: Option<char> = None;
    let mut previous: Option<char> = None;
    let mut characters = norm.chars().peekable();
    while let Some(character) = characters.next() {
        // Ask the shared rule whether a term may begin at this character.
        let starts_word: bool = may_term_begin(earlier, previous, character);
        if starts_word && !is_word_separator(previous, character) {
            firsts.push(character);
            if let Some(next) = characters.peek()
                && !is_word_separator(Some(character), *next)
            {
                pairs.push((character, *next));
            }
        }
        // Step both characters back so the next iteration keeps its two-character context.
        earlier = previous;
        previous = Some(character);
    }
    firsts.sort_unstable();
    firsts.dedup();
    pairs.sort_unstable();
    pairs.dedup();
}

/// What:
///      `pub(crate) fn folder_of(display_path: &str) -> (Option<&str>, usize)`.
///  The top-level folder of a display path and the number of its non-empty segments,
/// counted up to three.
/// Why:
///       The folder index drops empty,
/// `.` and `..` segments before it decides where a track lives,
/// so the batch must drop them too to find the same folder.
pub(crate) fn folder_of(display_path: &str) -> (Option<&str>, usize) {
    let mut first: Option<&str> = None;
    let mut count: usize = 0;
    for segment in display_path.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            continue;
        }
        if first.is_none() {
            first = Some(segment);
        }
        count += 1;
        if count == 3 {
            break;
        }
    }
    return (first, count);
}

/// What:
///      `fn note_path_folder(path, folders, has_root_track, root_prefixed)`.
///  Records what one display path says about top-level folders and root-level tracks.
/// Why:
///       Batch preparation and a path replacement must count folders and root-level tracks by the same rule,
///  so both call this function instead of duplicating the match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function notePathFolder(path, folders, state) {
///   const { folder, segments } = folderOf(path);
///   if (folder && segments >= 2) folders.set(folder, (folders.get(folder) ?? false) || segments >= 3 || path.startsWith(UNFILED_PREFIX));
///   else { state.hasRootTrack = true; state.rootPrefixed ||= path.startsWith(UNFILED_PREFIX); }
/// }
/// ```
fn note_path_folder(
    path: &str,
    folders: &mut HashMap<String, bool>,
    has_root_track: &mut bool,
    root_prefixed: &mut bool,
) {
    // Find the top-level folder name and how many meaningful segments the path holds.
    let (folder, segments) = folder_of(path);
    // A path with at least two meaningful segments belongs to a real top-level folder.
    match folder {
        Some(name) if segments >= 2 => {
            // A deeper path or an `Unfiled/` path makes even a folder named `Unfiled` a real folder.
            let marker: bool = segments >= 3 || path.starts_with(UNFILED_PREFIX);
            // Keep a previous marker for this folder or insert the first sighting.
            match folders.get_mut(name) {
                Some(flag) => *flag |= marker,
                None => {
                    // `.to_string()` copies the borrowed segment into the map's owned key.
                    folders.insert(name.to_string(), marker);
                }
            }
        }
        // A root-level path marks the inventory root and whether it starts with `Unfiled/`.
        _ => {
            *has_root_track = true;
            *root_prefixed |= path.starts_with(UNFILED_PREFIX);
        }
    }
}

/// What:
/// `key_of` is the key of a `(key, track)` entry.
/// Why:
/// the entries of a batch are sorted by key,
/// and a sort key is a function of the entry alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keyOf = <K, V>(entry: [K, V]): K => entry[0];
/// ```
fn key_of<K: Copy, V>(entry: &(K, V)) -> K {
    return entry.0;
}

/// What:
/// `by_sighted_name` orders two folder sightings by name.
/// Why:
/// a batch lists its folders in name order,
/// and a sort comparison is a function of the two sightings alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bySightedName = (left: FolderSighting, right: FolderSighting): number => compare(left.name, right.name);
/// ```
fn by_sighted_name(
    left: &FolderSighting,
    right: &FolderSighting,
) -> std::cmp::Ordering {
    return left.name.cmp(&right.name);
}

/// What:
///      `pub(crate) fn prepare_batch<S: AsRef<str>>(display_paths: &[S]) -> PreparedBatch`.
///  Builds the appendable form of a list of display paths.
/// Why:
///       This is the only part of an append that costs time proportional to the text,
/// and it runs without any lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareBatch(displayPaths: string[]): PreparedBatch { /* normalize, key, sort */ }
/// ```
pub fn prepare_batch<S: AsRef<str>>(display_paths: &[S]) -> PreparedBatch {
    let mut paths: TextArena = TextArena::new();
    let mut norm: TextArena = TextArena::new();
    let mut nlen: Vec<u32> = Vec::with_capacity(display_paths.len());
    let mut by_first: Vec<(char, u32)> = Vec::new();
    let mut by_pair: Vec<((char, char), u32)> = Vec::new();
    let mut folders: HashMap<String, bool> = HashMap::new();
    let mut has_root_track: bool = false;
    let mut root_prefixed: bool = false;
    let mut firsts: Vec<char> = Vec::new();
    let mut pairs: Vec<(char, char)> = Vec::new();
    for (local, display_path) in display_paths.iter().enumerate() {
        let path: &str = display_path.as_ref();
        let local_id: u32 = u32::try_from(local).expect("a batch holds under four billion tracks");
        paths.push(path);
        let length: usize = normalize_title_into(norm.buffer_mut(), &track_title_for(path));
        norm.close_entry();
        nlen.push(u32::try_from(length).expect("a title is under four billion UTF-16 units"));
        word_start_keys(norm.get(local), &mut firsts, &mut pairs);
        for key in &firsts {
            // Count one prepared word-start posting in a test build.
            #[cfg(test)]
            crate::search_counted_work::note_postings_recorded();
            by_first.push((*key, local_id));
        }
        for key in &pairs {
            // Count one prepared two-character posting in a test build.
            #[cfg(test)]
            crate::search_counted_work::note_postings_recorded();
            by_pair.push((*key, local_id));
        }
        // Record this path's folder sighting and root-level flags in the shared folder map.
        note_path_folder(path, &mut folders, &mut has_root_track, &mut root_prefixed);
    }
    by_first.sort_by_key(key_of);
    by_pair.sort_by_key(key_of);
    let mut sightings: Vec<FolderSighting> = Vec::with_capacity(folders.len());
    for (name, nested_or_prefixed) in folders {
        sightings.push(FolderSighting {
            name,
            nested_or_prefixed,
        });
    }
    sightings.sort_by(by_sighted_name);
    return PreparedBatch {
        paths,
        norm,
        nlen,
        by_first,
        by_pair,
        folders: sightings,
        has_root_track,
        root_prefixed,
    };
}

/// What:
///      `pub(crate) fn folder_table_from_sightings(sightings: Vec<FolderSighting>) -> (Vec<FolderRecord>, HashMap<String, usize>)`.
///  Builds a folder table and its name-to-slot map from sorted folder sightings.
/// Why:
///       The whole index's path swap and a part's path swap must build and order folder records by one rule,
///  so both call this function instead of duplicating the loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderTableFromSightings(sightings: FolderSighting[]) {
///   const folders: FolderRecord[] = [];
///   const folderSlots = new Map<string, number>();
///   for (const sighting of sightings) {
///     folderSlots.set(sighting.name, folders.length);
///     folders.push(folderRecord(sighting.name, sighting.nestedOrPrefixed));
///   }
///   return [folders, folderSlots];
/// }
/// ```
pub(crate) fn folder_table_from_sightings(
    sightings: Vec<FolderSighting>
) -> (Vec<FolderRecord>, HashMap<String, usize>) {
    // Start with an empty folder record list and an empty slot map.
    let mut folders: Vec<FolderRecord> = Vec::with_capacity(sightings.len());
    let mut folder_slots: HashMap<String, usize> = HashMap::new();
    for sighting in sightings {
        // Record the slot before pushing so the table index matches the map value.
        folder_slots.insert(sighting.name.clone(), folders.len());
        // Build the normalized folder record exactly as an append would.
        folders.push(folder_record(sighting.name, sighting.nested_or_prefixed));
    }
    // Return the table and its slot map together.
    return (folders, folder_slots);
}

/// What:
///      `pub(crate) fn prepare_folders_only<S: AsRef<str>>(display_paths: &[S]) -> PreparedBatch`.
///  Builds the new path table and folder sightings of a path replacement without titles or buckets.
/// Why:
///       A path swap keeps every title and bucket,
///  so only the display paths and the folders they imply need to be computed before the swap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareFoldersOnly(paths: string[]): PreparedBatch { /* copy paths and collect folders */ }
/// ```
pub(crate) fn prepare_folders_only<S: AsRef<str>>(display_paths: &[S]) -> PreparedBatch {
    // Start with empty new-path storage and an empty folder map.
    let mut paths: TextArena = TextArena::new();
    let mut folders: HashMap<String, bool> = HashMap::new();
    // Track whether any new path is root-level and whether one starts with `Unfiled/`.
    let mut has_root_track: bool = false;
    let mut root_prefixed: bool = false;
    for display_path in display_paths {
        // Borrow each path as text; the generic parameter accepts owned or borrowed names.
        let path: &str = display_path.as_ref();
        // Copy the path into the new arena that the replacement will own.
        paths.push(path);
        // Note the path's top-level folder by the same rule as a fresh append.
        note_path_folder(path, &mut folders, &mut has_root_track, &mut root_prefixed);
    }
    // Turn the folder map into sorted sightings, matching a fresh append's folder order.
    let mut sightings: Vec<FolderSighting> = Vec::with_capacity(folders.len());
    for (name, nested_or_prefixed) in folders {
        sightings.push(FolderSighting {
            name,
            nested_or_prefixed,
        });
    }
    sightings.sort_by(by_sighted_name);
    // Return only the path and folder parts; titles and buckets stay in the index that swaps this in.
    return PreparedBatch {
        paths,
        norm: TextArena::new(),
        nlen: Vec::new(),
        by_first: Vec::new(),
        by_pair: Vec::new(),
        folders: sightings,
        has_root_track,
        root_prefixed,
    };
}
