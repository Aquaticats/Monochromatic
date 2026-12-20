//! In-memory Search index (D112) shared by the music players:
//! normalized names with first-character and two-character buckets.
//!
//! What:
//! `SearchIndex` holds,
//! for every track,
//! its display path,
//! its trimmed normalized title and that title's UTF-16 length,
//! plus buckets that list the tracks having a word that starts with a given character or character pair,
//! and a small table of top-level folders.
//! Tracks are only ever appended,
//! so a track's position never changes.
//! Why:
//! the matcher that this index replaces rebuilt the folder index and normalized every name on every keystroke,
//! which cost seconds at one million tracks.
//! Here a keystroke reads one bucket,
//! tests only its members,
//! and keeps the best five hundred.
//! Because the index only grows,
//! a cached answer plus the tracks appended since is exact.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class SearchIndex { paths: string[]; norm: string[]; byFirst = new Map<string, number[]>(); append(batch) {} search(q) {} }
//! ```

/// Imports the map type of the first-character and two-character buckets.
use std::collections::HashMap;

/// Imports the prepared batch that the index appends.
use crate::search_index_batch::PreparedBatch;
/// Imports the text arena that stores every normalized name.
use crate::search_index_text::TextArena;
/// Imports the cache of the best answer per first character.
use crate::search_index_top::TopCache;
/// What:
/// `pub use crate::search_index_records::PathReplacement;` exposes the prepared path-swap record here.
/// Why:
/// `prepare_replacement` returns this type and `apply_replacement` takes it,
/// so callers reach it beside the index methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { PathReplacement } from "./search_index_records";
/// ```
pub use crate::search_index_records::PathReplacement;
/// What:
/// `pub(crate) use crate::search_index_records::FolderRecord;` imports the folder record for the index's table.
/// Why:
/// the index stores folder records built by the shared record helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FolderRecord } from "./search_index_records";
/// ```
pub(crate) use crate::search_index_records::FolderRecord;
/// What:
/// `pub(crate) use crate::search_index_records::folder_record;` imports the builder for one folder record.
/// Why:
/// appends add folder records with the same normalization a path replacement uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { folderRecord } from "./search_index_records";
/// ```
pub(crate) use crate::search_index_records::folder_record;

/// What:
///      `pub(crate) const FOLDER_BIT: u32 = 1 << 31`.
///  Marks a ranked candidate as a folder.
/// Why:
///       A candidate is one `u32`;
/// tracks use the low bits for their position and folders set this bit.
pub(crate) const FOLDER_BIT: u32 = 1 << 31;

/// What:
///      `pub(crate) const ROOT_FOLDER_SLOT: u32 = FOLDER_BIT - 1`.
///  The folder number of the root-level group when it is listed as a folder.
/// Why:
///       The group is not a key of the folder table,
/// so it needs a number that no table slot reaches.
pub(crate) const ROOT_FOLDER_SLOT: u32 = FOLDER_BIT - 1;

/// What:
///      `pub(crate) const UNFILED: &str = "Unfiled"`.
///  The name of the root-level group,
/// and of any real folder called the same.
/// Why:
///       The folder index uses this name for tracks without a top-level folder,
/// and the Search folder rules single it out.
pub(crate) const UNFILED: &str = "Unfiled";

/// What:
///      `pub struct SearchIndex`.
///  The searchable form of the library.
/// Why:
///       See the module description:
/// it is the structure a keystroke reads instead of the whole library.
#[derive(Debug)]
pub struct SearchIndex {
    /// Number of the library this index describes;
    /// a new library starts a new generation.
    generation: u64,
    /// Display path of each track,
    /// by track position.
    paths: TextArena,
    /// Trimmed normalized title of each track.
    norm: TextArena,
    /// UTF-16 length of each normalized title.
    nlen: Vec<u32>,
    /// Tracks having a word that starts with the character,
    /// in track order.
    by_first: HashMap<char, Vec<u32>>,
    /// Tracks having a word that starts with the character pair,
    /// in track order.
    by_pair: HashMap<(char, char), Vec<u32>>,
    /// Top-level folders in first-seen order.
    folders: Vec<FolderRecord>,
    /// Position of each folder name in `folders`.
    folder_slots: HashMap<String, usize>,
    /// Whether some track has fewer than two path segments.
    has_root_track: bool,
    /// Whether a root-level track starts with `Unfiled/`.
    root_prefixed: bool,
    /// The best-five-hundred answer of each single-character query.
    top: TopCache,
}

/// What:
/// `FirstCharacters` is the iterator over the first characters that have a bucket,
/// each with the size of its bucket.
/// Why:
/// the warm-up thread walks them to find the characters whose cached answer is behind,
/// and a named iterator avoids a closure over the buckets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FirstCharacters = Iterator<[string, number]>;
/// ```
pub(crate) struct FirstCharacters<'index> {
    /// The buckets still to visit.
    buckets: std::collections::hash_map::Iter<'index, char, Vec<u32>>,
}

/// Iteration of the first-character buckets.
impl Iterator for FirstCharacters<'_> {
    /// Each step yields a character and the number of tracks in its bucket.
    type Item = (char, usize);

    /// What:
    /// `next` gives the next bucket's character and size.
    /// Why:
    /// callers need the sizes without borrowing the lists.
    fn next(&mut self) -> Option<(char, usize)> {
        let (character, list) = self.buckets.next()?;
        return Some((*character, list.len()));
    }
}

/// What:
/// `ListedFolders` is the iterator over the slots of the folders that Search lists.
/// Why:
/// a folder named like the unfiled bucket is listed only when a nested or prefixed track made it,
/// and a named iterator avoids a closure over the folder records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListedFolders = Iterator<number>;
/// ```
pub(crate) struct ListedFolders<'index> {
    /// The folder records still to visit,
    /// each with its slot.
    records: std::iter::Enumerate<std::slice::Iter<'index, FolderRecord>>,
}

/// Iteration of the listed folder slots.
impl Iterator for ListedFolders<'_> {
    /// Each step yields the slot of one listed folder.
    type Item = usize;

    /// What:
    /// `next` gives the slot of the next listed folder.
    /// Why:
    /// the unfiled bucket is skipped unless it holds a nested or prefixed folder.
    fn next(&mut self) -> Option<usize> {
        loop {
            match self.records.next() {
                Some((slot, record)) => {
                    if record.name != UNFILED || record.nested_or_prefixed {
                        return Some(slot);
                    }
                }
                None => return None,
            }
        }
    }
}

/// Methods of `SearchIndex`.
impl SearchIndex {
    /// What:
    /// `new` makes an empty index for library `generation`.
    /// Why:
    /// a rescan that cannot be expressed as an append starts over with a fresh generation.
    #[must_use]
    pub fn new(generation: u64) -> SearchIndex {
        return SearchIndex {
            generation,
            paths: TextArena::new(),
            norm: TextArena::new(),
            nlen: Vec::new(),
            by_first: HashMap::new(),
            by_pair: HashMap::new(),
            folders: Vec::new(),
            folder_slots: HashMap::new(),
            has_root_track: false,
            root_prefixed: false,
            top: TopCache::new(),
        };
    }

    /// What:
    /// `generation` is the library number given at creation.
    /// Why:
    /// callers that cache an answer compare it to know the library was replaced.
    #[must_use]
    pub fn generation(&self) -> u64 {
        return self.generation;
    }

    /// What:
    /// `set_generation` renumbers the library.
    /// Why:
    /// an index built on the side is numbered when it is installed.
    pub fn set_generation(
        &mut self,
        generation: u64,
    ) {
        self.generation = generation;
    }

    /// What:
    /// `track_count` is the number of tracks appended so far.
    /// Why:
    /// a track's position is its index in the library,
    /// and the count is the next position.
    #[must_use]
    pub fn track_count(&self) -> usize {
        return self.nlen.len();
    }

    /// What:
    /// `reserve` makes room for tracks and text that are about to be appended.
    /// Why:
    /// growing a buffer copies it,
    /// and a copy of a hundred megabytes under the write lock would stall a keystroke.
    pub fn reserve(
        &mut self,
        tracks: usize,
        path_bytes: usize,
        norm_bytes: usize,
    ) {
        self.paths.reserve(tracks, path_bytes);
        self.norm.reserve(tracks, norm_bytes);
        self.nlen.reserve(tracks);
    }

    /// What:
    /// `path` is the display path of track `position`,
    /// or an empty text past the end.
    /// Why:
    /// results show the title and the folder path of a track,
    /// which derive from this path.
    pub fn path(
        &self,
        position: usize,
    ) -> &str {
        return self.paths.get(position);
    }

    /// What:
    /// `norm` is the trimmed normalized title of track `position`.
    /// Why:
    /// matching tests this text.
    pub(crate) fn norm(
        &self,
        position: usize,
    ) -> &str {
        return self.norm.get(position);
    }

    /// What:
    /// `nlen` is the UTF-16 length of track `position`'s normalized title.
    /// Why:
    /// it is the second key of the result order.
    pub(crate) fn nlen(
        &self,
        position: usize,
    ) -> u32 {
        return self.nlen.get(position).copied().unwrap_or(0);
    }

    /// What:
    /// `bucket_first` lists the tracks having a word that starts with `character`.
    /// Why:
    /// a one-character term can match only these tracks.
    pub(crate) fn bucket_first(
        &self,
        character: char,
    ) -> &[u32] {
        return self.by_first.get(&character).map_or(&[], Vec::as_slice);
    }

    /// What:
    /// `bucket_pair` lists the tracks having a word that starts with the two characters.
    /// Why:
    /// a term of two or more characters can match only these tracks.
    pub(crate) fn bucket_pair(
        &self,
        pair: (char, char),
    ) -> &[u32] {
        return self.by_pair.get(&pair).map_or(&[], Vec::as_slice);
    }

    /// What:
    /// `top` is the cache of single-character answers.
    /// Why:
    /// the query path reads and refreshes it.
    pub(crate) fn top(&self) -> &TopCache {
        return &self.top;
    }

    /// What:
    /// `first_characters` lists each first character that has a bucket,
    /// with the bucket's size.
    /// Why:
    /// the warm-up pass starts with the largest buckets.
    pub(crate) fn first_characters(&self) -> FirstCharacters<'_> {
        return FirstCharacters {
            buckets: self.by_first.iter(),
        };
    }

    /// What:
    /// `folder` is the record of folder `slot`,
    /// or `None` for a slot that is not a table entry.
    /// Why:
    /// the query path reads names of folders by the slot a ranked candidate carries.
    pub(crate) fn folder(
        &self,
        slot: usize,
    ) -> Option<&FolderRecord> {
        return self.folders.get(slot);
    }

    /// What:
    /// `listed_folders` lists the slots of the folders that Search offers as results.
    /// Why:
    /// a real folder named `Unfiled` is offered only when it has a subfolder or an `Unfiled/` path,
    /// because otherwise it is indistinguishable from the root-level group,
    /// which is never offered.
    pub(crate) fn listed_folders(&self) -> ListedFolders<'_> {
        return ListedFolders {
            records: self.folders.iter().enumerate(),
        };
    }

    /// What:
    /// `root_group_listed` tells whether the root-level group is offered as a folder result.
    /// Why:
    /// the group is offered only when a root-level track starts with `Unfiled/`,
    /// matching the folder index rule.
    pub(crate) fn root_group_listed(&self) -> bool {
        return self.has_root_track && self.root_prefixed;
    }

    /// What:
    /// `append` adds a prepared batch after the tracks already known.
    /// Why:
    /// this is the push done under the write lock.
    /// It copies text,
    /// shifts offsets and extends bucket lists;
    /// all normalization was done by `prepare_batch`.
    ///
    /// # Panics
    /// When a library passes four billion tracks,
    /// which is far above the supported size.
    pub fn append(
        &mut self,
        batch: PreparedBatch,
    ) {
        let base: u32 =
            u32::try_from(self.nlen.len()).expect("a library holds under four billion tracks");
        self.paths.append(&batch.paths);
        self.norm.append(&batch.norm);
        self.nlen.extend_from_slice(&batch.nlen);
        let mut run_start: usize = 0;
        while run_start < batch.by_first.len() {
            let key: char = batch.by_first[run_start].0;
            let mut run_len: usize = 0;
            while run_start + run_len < batch.by_first.len()
                && batch.by_first[run_start + run_len].0 == key
            {
                run_len += 1;
            }
            let bucket: &mut Vec<u32> = self.by_first.entry(key).or_default();
            bucket.reserve(run_len);
            for entry in &batch.by_first[run_start..run_start + run_len] {
                bucket.push(entry.1 + base);
            }
            run_start += run_len;
        }
        run_start = 0;
        while run_start < batch.by_pair.len() {
            let key: (char, char) = batch.by_pair[run_start].0;
            let mut run_len: usize = 0;
            while run_start + run_len < batch.by_pair.len()
                && batch.by_pair[run_start + run_len].0 == key
            {
                run_len += 1;
            }
            let bucket: &mut Vec<u32> = self.by_pair.entry(key).or_default();
            bucket.reserve(run_len);
            for entry in &batch.by_pair[run_start..run_start + run_len] {
                bucket.push(entry.1 + base);
            }
            run_start += run_len;
        }
        for sighting in batch.folders {
            match self.folder_slots.get(&sighting.name) {
                Some(slot) => self.folders[*slot].nested_or_prefixed |= sighting.nested_or_prefixed,
                None => {
                    // Record the new folder's slot under an owned copy of its name.
                    self.folder_slots
                        .insert(sighting.name.clone(), self.folders.len());
                    // Move the sighting's folder into a record with its search form ready.
                    self.folders
                        .push(folder_record(sighting.name, sighting.nested_or_prefixed));
                }
            }
        }
        self.has_root_track |= batch.has_root_track;
        self.root_prefixed |= batch.root_prefixed;
    }

    /// What:
    ///      `pub fn prepare_replacement<S: AsRef<str>>(&self, new_paths: &[S]) -> Option<PathReplacement>`.
    ///  Builds the new paths and folder table for every appended track without changing the index.
    /// Why:
    ///       This is the cost that grows with the text,
    ///  so it runs outside the index's write lock;
    ///  it returns `None` when the path count differs or a title changed,
    ///  leaving the index exactly as it was.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const replacement = index.prepareReplacement(newPaths); // PathReplacement | undefined
    /// ```
    #[must_use]
    pub fn prepare_replacement<S: AsRef<str>>(
        &self,
        new_paths: &[S],
    ) -> Option<PathReplacement> {
        // Refuse a path list that does not cover exactly the appended tracks.
        if new_paths.len() != self.track_count() {
            // What: `None` here is the absent variant of `Option`, Rust's "return null" wrapper.
            // Why: tell the caller the replacement was refused without changing the index.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
        // Every new path must keep its track's title, because the buckets hold title keys.
        for (position, new_path) in new_paths.iter().enumerate() {
            // Borrow the new path text from the generic element.
            let new_text: &str = new_path.as_ref();
            // Compare borrowed title slices without allocating one string per track.
            if !crate::track_entries::same_title(self.paths.get(position), new_text) {
                // A changed title refuses the whole replacement and leaves the index untouched.
                return None;
            }
        }
        // Collect the new paths and folder sightings off the lock.
        let batch: PreparedBatch =
            crate::search_index_batch::prepare_folders_only(new_paths);
        // Build the folder table in the same sorted order a fresh append gives it.
        let mut folders: Vec<FolderRecord> = Vec::with_capacity(batch.folders.len());
        let mut folder_slots: HashMap<String, usize> = HashMap::new();
        for sighting in batch.folders {
            // Record the slot before pushing so the table index matches the map value.
            folder_slots.insert(sighting.name.clone(), folders.len());
            // Build the normalized folder record exactly as an append would.
            folders.push(folder_record(sighting.name, sighting.nested_or_prefixed));
        }
        // What: `Some(...)` wraps the prepared table in the present variant of `Option`.
        // Why: the caller gets a replacement ready to apply, or `None` when it was refused.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { paths: ..., trackCount: newPaths.length, folders, folderSlots, ... };
        // ```
        return Some(PathReplacement {
            paths: batch.paths,
            track_count: new_paths.len(),
            folders,
            folder_slots,
            has_root_track: batch.has_root_track,
            root_prefixed: batch.root_prefixed,
        });
    }

    /// What:
    ///      `pub fn apply_replacement(&mut self, replacement: PathReplacement) -> bool`.
    ///  Swaps a prepared replacement into the index,
    ///  or refuses it and leaves the index as it was.
    /// Why:
    ///       This is the push under the write lock:
    ///  titles and buckets do not depend on paths,
    ///  so they stay;
    ///  paths,
    ///  the folder table and the single-character answer cache are replaced.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const applied = index.applyReplacement(replacement); // false when the track count changed
    /// ```
    pub fn apply_replacement(
        &mut self,
        replacement: PathReplacement,
    ) -> bool {
        // Refuse a replacement prepared before an append changed the track count.
        if replacement.track_count != self.track_count() {
            // False means the index was left exactly as it was.
            return false;
        }
        // Move the prepared path arena into the index.
        self.paths = replacement.paths;
        // Move the new folder table and its slot map so folder results follow the new paths.
        self.folders = replacement.folders;
        self.folder_slots = replacement.folder_slots;
        // Keep the root-level flags in step with the new folder table.
        self.has_root_track = replacement.has_root_track;
        self.root_prefixed = replacement.root_prefixed;
        // Drop cached single-character answers because their tie order read the old paths.
        self.top = TopCache::new();
        // True means the new paths and folder table are now installed.
        return true;
    }

    /// What:
    /// `heap_bytes` estimates the memory the index holds:
    /// both text arenas with their offsets,
    /// the title-length vector,
    /// the bucket vectors and their maps,
    /// the folder records and their slot table,
    /// and the single-character answer cache.
    /// Why:
    /// the scale tests and the report state the cost per million tracks,
    /// so every heap allocation the index owns must be counted at its own size,
    /// not as an assumed number per entry.
    #[must_use]
    pub fn heap_bytes(&self) -> usize {
        let mut total: usize = self.paths.heap_bytes() + self.norm.heap_bytes();
        total += self.nlen.capacity() * std::mem::size_of::<u32>();
        for list in self.by_first.values() {
            total += list.capacity() * std::mem::size_of::<u32>();
        }
        for list in self.by_pair.values() {
            total += list.capacity() * std::mem::size_of::<u32>();
        }
        total += self.by_first.capacity()
            * (std::mem::size_of::<char>() + std::mem::size_of::<Vec<u32>>() + 1);
        total += self.by_pair.capacity()
            * (std::mem::size_of::<(char, char)>() + std::mem::size_of::<Vec<u32>>() + 1);
        total += self.folders.capacity() * std::mem::size_of::<FolderRecord>();
        for folder in &self.folders {
            total += folder.name.capacity() + folder.norm.capacity();
        }
        total += self.folder_slots.capacity()
            * (std::mem::size_of::<String>() + std::mem::size_of::<usize>() + 1);
        for name in self.folder_slots.keys() {
            total += name.capacity();
        }
        total += self.top.heap_bytes();
        return total;
    }
}

/// Parity tests against the replaced matcher in `search_index_tests.rs`,
///  pulled in at this point.
#[cfg(test)]
#[path = "search_index_tests.rs"]
mod tests;
