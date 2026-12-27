//! Storage that an append fills,
//! shared by the whole index and an immutable part.
//!
//! What:
//! `AppendTarget` borrows the fields that one prepared batch appends into,
//! and `PartStorage` owns those fields for one part that never changes.
//! Why:
//! the whole index and a part must turn a prepared batch into buckets and folder records by one rule,
//! and a part may hold no cached one-character answer of its own;
//! a part is a plain storage value that searches only read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type AppendTarget = { paths: TextArena; norm: TextArena; nlen: number[]; /* ... */ };
//! class PartStorage { constructor(batch: PreparedBatch) { /* append into fresh fields */ } path(i: number) { /* ... */ } }
//! ```

/// Imports the map type of the bucket maps and the folder-slot map.
use std::collections::HashMap;
/// Imports the shared pointer that lets a path-swapped part keep the old part's titles and buckets.
use std::sync::Arc;

/// Imports the listed-folder iterator and builder that part folder tables expose.
use crate::search_index::{
    ListedFolders,
    listed_folders_of,
};
/// Imports the prepared batch whose tracks a part holds.
use crate::search_index_batch::PreparedBatch;
/// Imports the ranked candidate type of a one-character answer.
use crate::search_index_rank::Ranked;
/// Imports the folder record,
/// its builder and its heap estimate for a part's table.
use crate::search_index_records::{
    FolderRecord,
    folder_record,
    folder_table_heap_bytes,
};
/// Imports the text arena that stores paths and normalized titles.
use crate::search_index_text::TextArena;
/// Imports the uncached one-character ranking that a part uses.
use crate::search_index_top::single_character_matches_uncached;
/// Imports the track and result fields that matching and ranking read from a part.
use crate::search_index_view::{
    ResultView,
    TrackView,
};

/// What:
/// `pub(crate) struct AppendTarget<'a>` borrows the mutable fields an append changes.
/// Why:
/// the whole index and a part keep their fields in their own values,
/// and one append implementation takes both by borrowing these fields for the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AppendTarget = { paths: TextArena; norm: TextArena; nlen: number[]; byFirst: Map<string, number[]>; /* ... */ };
/// ```
pub(crate) struct AppendTarget<'a> {
    /// Display paths of tracks appended so far.
    pub(crate) paths: &'a mut TextArena,
    /// Trimmed normalized titles of tracks appended so far.
    pub(crate) norm: &'a mut TextArena,
    /// UTF-16 lengths of normalized titles.
    pub(crate) nlen: &'a mut Vec<u32>,
    /// First-character buckets in track order.
    pub(crate) by_first: &'a mut HashMap<char, Vec<u32>>,
    /// Two-character buckets in track order.
    pub(crate) by_pair: &'a mut HashMap<(char, char), Vec<u32>>,
    /// Top-level folder records in append order.
    pub(crate) folders: &'a mut Vec<FolderRecord>,
    /// Folder name to table slot.
    pub(crate) folder_slots: &'a mut HashMap<String, usize>,
    /// Whether some track has fewer than two path segments.
    pub(crate) has_root_track: &'a mut bool,
    /// Whether a root-level track starts with `Unfiled/`.
    pub(crate) root_prefixed: &'a mut bool,
}

/// Methods of `AppendTarget`.
impl AppendTarget<'_> {
    /// What:
    /// `append` adds one prepared batch to the borrowed fields.
    /// Why:
    /// the whole index and a part copy text,
    /// shift offsets and extend buckets with the same loops;
    /// normalization and key extraction already happened in `prepare_batch`.
    ///
    /// # Panics
    /// When a library passes four billion tracks,
    /// which is far above the supported size.
    pub(crate) fn append(
        &mut self,
        batch: PreparedBatch,
    ) {
        // Compute the batch-local track number of the first new track.
        let base: u32 =
            u32::try_from(self.nlen.len()).expect("a library holds under four billion tracks");
        // Append the batch's display paths and normalized titles to their arenas.
        self.paths.append(&batch.paths);
        self.norm.append(&batch.norm);
        // Append the batch's title lengths.
        self.nlen.extend_from_slice(&batch.nlen);
        // Walk the sorted first-character entries in runs of one key.
        let mut run_start: usize = 0;
        while run_start < batch.by_first.len() {
            // Take the key of this run.
            let key: char = batch.by_first[run_start].0;
            // Measure how many entries this key has.
            let mut run_len: usize = 0;
            while run_start + run_len < batch.by_first.len()
                && batch.by_first[run_start + run_len].0 == key
            {
                run_len += 1;
            }
            // Find or create this key's bucket and push shifted track numbers.
            let bucket: &mut Vec<u32> = self.by_first.entry(key).or_default();
            bucket.reserve(run_len);
            for entry in &batch.by_first[run_start..run_start + run_len] {
                // Count one posting pushed into a part's bucket in a test build.
                #[cfg(test)]
                crate::search_counted_work::note_postings_recorded();
                bucket.push(entry.1 + base);
            }
            run_start += run_len;
        }
        // Walk the sorted two-character entries in runs of one key.
        run_start = 0;
        while run_start < batch.by_pair.len() {
            // Take the key of this run.
            let key: (char, char) = batch.by_pair[run_start].0;
            // Measure how many entries this key has.
            let mut run_len: usize = 0;
            while run_start + run_len < batch.by_pair.len()
                && batch.by_pair[run_start + run_len].0 == key
            {
                run_len += 1;
            }
            // Find or create this key's bucket and push shifted track numbers.
            let bucket: &mut Vec<u32> = self.by_pair.entry(key).or_default();
            bucket.reserve(run_len);
            for entry in &batch.by_pair[run_start..run_start + run_len] {
                // Count one two-character posting pushed into a bucket in a test build.
                #[cfg(test)]
                crate::search_counted_work::note_postings_recorded();
                bucket.push(entry.1 + base);
            }
            run_start += run_len;
        }
        // Merge the batch's folder sightings into the folder table.
        for sighting in batch.folders {
            match self.folder_slots.get(&sighting.name) {
                // An existing folder only gains the batch's nested-or-prefixed flag.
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
        // Carry the root-level flags forward from the batch.
        *self.has_root_track |= batch.has_root_track;
        *self.root_prefixed |= batch.root_prefixed;
    }
}

/// What:
/// `pub(crate) struct SharedPartStorage` holds one part's normalized titles,
/// title lengths and character buckets.
/// Why:
/// a display-path swap keeps every title and bucket exactly as it was,
/// so the replacement part shares this value with the part it replaces through an `Arc`
/// instead of copying its text and bucket lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SharedPartStorage = { norm: TextArena; nlen: number[]; byFirst: Map<string, number[]>; byPair: Map<[string, string], number[]> };
/// ```
#[derive(Debug)]
pub(crate) struct SharedPartStorage {
    /// Trimmed normalized title of each track in this part.
    pub(crate) norm: TextArena,
    /// UTF-16 length of each normalized title.
    pub(crate) nlen: Vec<u32>,
    /// Tracks having a word that starts with a character,
    /// in part-local track order.
    pub(crate) by_first: HashMap<char, Vec<u32>>,
    /// Tracks having a word that starts with a character pair,
    /// in part-local track order.
    pub(crate) by_pair: HashMap<(char, char), Vec<u32>>,
}

/// Methods of `SharedPartStorage`.
impl SharedPartStorage {
    /// What:
    /// `new` makes empty title and bucket storage for a part being filled.
    /// Why:
    /// `PartStorage::from_batch` begins with empty fields and appends one prepared batch into them.
    fn new() -> SharedPartStorage {
        // An empty shared storage starts with an empty arena, vector and maps.
        return SharedPartStorage {
            norm: TextArena::new(),
            nlen: Vec::new(),
            by_first: HashMap::new(),
            by_pair: HashMap::new(),
        };
    }

    /// What:
    /// `heap_bytes` estimates the memory the shared titles and buckets hold on the heap.
    /// Why:
    /// a snapshot's heap figure and a swap measurement must count these unchanged bytes once.
    pub(crate) fn heap_bytes(&self) -> usize {
        // Count the title arena and its length vector.
        let mut total: usize =
            self.norm.heap_bytes() + self.nlen.capacity() * std::mem::size_of::<u32>();
        // Count every first-character bucket and its map table.
        for list in self.by_first.values() {
            total += list.capacity() * std::mem::size_of::<u32>();
        }
        total += self.by_first.capacity()
            * (std::mem::size_of::<char>() + std::mem::size_of::<Vec<u32>>() + 1);
        // Count every two-character bucket and its map table.
        for list in self.by_pair.values() {
            total += list.capacity() * std::mem::size_of::<u32>();
        }
        total += self.by_pair.capacity()
            * (std::mem::size_of::<(char, char)>() + std::mem::size_of::<Vec<u32>>() + 1);
        return total;
    }
}

/// What:
/// `pub(crate) struct PartStorage` is the track text,
/// shared titles and buckets,
/// and folder records of one immutable part,
/// with local track numbers starting at zero.
/// Why:
/// a part is published once and never changed or rebuilt;
/// it holds no cached one-character answer and no shared concurrency guard,
/// so a search reads it through shared references only,
/// while a path swap keeps its shared title and bucket value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PartStorage {
///   paths: TextArena; shared: SharedPartStorage;
///   folders: FolderRecord[]; folderSlots: Map<string, number>;
///   hasRootTrack: boolean; rootPrefixed: boolean;
/// }
/// ```
#[derive(Debug)]
pub(crate) struct PartStorage {
    /// Display path of each track in this part,
    /// by part-local position.
    pub(crate) paths: TextArena,
    /// Titles and buckets of this part,
    /// shared by reference with the part a path swap replaces.
    pub(crate) shared: Arc<SharedPartStorage>,
    /// Top-level folders seen in this part,
    /// in this part's append order.
    pub(crate) folders: Vec<FolderRecord>,
    /// Position of each folder name in `folders`.
    pub(crate) folder_slots: HashMap<String, usize>,
    /// Whether some track in this part has fewer than two path segments.
    pub(crate) has_root_track: bool,
    /// Whether a root-level track in this part starts with `Unfiled/`.
    pub(crate) root_prefixed: bool,
}

/// Methods of `PartStorage`.
impl PartStorage {
    /// What:
    /// `from_batch` builds one part's storage from one prepared batch.
    /// Why:
    /// each append makes one immutable part;
    /// the append implementation turns the batch into the same fields a whole index would hold.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const storage = PartStorage.fromBatch(batch);
    /// ```
    pub(crate) fn from_batch(batch: PreparedBatch) -> PartStorage {
        // Start with empty part fields and empty shared titles and buckets.
        let mut paths: TextArena = TextArena::new();
        let mut shared: SharedPartStorage = SharedPartStorage::new();
        let mut folders: Vec<FolderRecord> = Vec::new();
        let mut folder_slots: HashMap<String, usize> = HashMap::new();
        let mut has_root_track: bool = false;
        let mut root_prefixed: bool = false;
        // Borrow those fields as an append target and append the prepared batch.
        let mut target: AppendTarget<'_> = AppendTarget {
            paths: &mut paths,
            norm: &mut shared.norm,
            nlen: &mut shared.nlen,
            by_first: &mut shared.by_first,
            by_pair: &mut shared.by_pair,
            folders: &mut folders,
            folder_slots: &mut folder_slots,
            has_root_track: &mut has_root_track,
            root_prefixed: &mut root_prefixed,
        };
        target.append(batch);
        // Wrap the filled shared value in one atomic reference and return the part storage.
        return PartStorage {
            paths,
            shared: Arc::new(shared),
            folders,
            folder_slots,
            has_root_track,
            root_prefixed,
        };
    }

    /// What:
    /// `track_count` is the number of tracks this part holds.
    /// Why:
    /// the snapshot sums part counts and maps a library position to its part and local position.
    pub(crate) fn track_count(&self) -> usize {
        return self.shared.nlen.len();
    }

    /// What:
    /// `path` is the display path of track `position` in this part,
    /// or an empty string past the end.
    /// Why:
    /// a snapshot's result rows read the path from the part that holds the track.
    pub(crate) fn path(
        &self,
        position: usize,
    ) -> &str {
        return self.paths.get(position);
    }

    /// What:
    /// `heap_bytes` estimates the memory this part holds:
    /// its new paths,
    /// its shared titles and buckets,
    /// and its folder table.
    /// Why:
    /// a swap measurement counts the shared part once and each replaced part's paths and folders separately.
    pub(crate) fn heap_bytes(&self) -> usize {
        // Count the path arena, shared title and bucket storage, and folder table.
        return self.paths.heap_bytes()
            + self.shared.heap_bytes()
            + folder_table_heap_bytes(&self.folders, &self.folder_slots);
    }
}

/// What:
/// `impl TrackView for PartStorage` exposes this part's local track fields to the shared matching code.
/// Why:
/// a part is matched by the same candidate selection and tier test the whole index uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // PartStorage satisfies TrackView with its own arrays and buckets.
/// ```
impl TrackView for PartStorage {
    /// The part's local track count.
    fn track_count(&self) -> usize {
        return PartStorage::track_count(self);
    }

    /// The part's normalized title at one local position.
    fn norm(
        &self,
        position: usize,
    ) -> &str {
        return self.shared.norm.get(position);
    }

    /// The part's title length at one local position.
    fn nlen(
        &self,
        position: usize,
    ) -> u32 {
        return self.shared.nlen.get(position).copied().unwrap_or(0);
    }

    /// The part's first-character bucket for one character.
    fn bucket_first(
        &self,
        character: char,
    ) -> &[u32] {
        return self
            .shared
            .by_first
            .get(&character)
            .map_or(&[], Vec::as_slice);
    }

    /// The part's two-character bucket for one character pair.
    fn bucket_pair(
        &self,
        pair: (char, char),
    ) -> &[u32] {
        return self.shared.by_pair.get(&pair).map_or(&[], Vec::as_slice);
    }

    /// Ranks the part's matches for one character without a cached answer.
    fn single_character_matches(
        &self,
        character: char,
    ) -> (Vec<Ranked>, usize) {
        return single_character_matches_uncached(self, character);
    }
}

/// What:
/// `impl ResultView for PartStorage` gives ranking this part's paths and its own folder table.
/// Why:
/// selecting a part's best one-character tracks uses the same path and folder tie order as a whole snapshot,
/// and a part alone answers those lookups from its own tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // PartStorage satisfies ResultView with its own paths and folders.
/// ```
impl ResultView for PartStorage {
    /// The part's display path at one local position.
    fn path(
        &self,
        position: usize,
    ) -> &str {
        return self.paths.get(position);
    }

    /// The part's own folder record at one local slot.
    fn folder(
        &self,
        slot: usize,
    ) -> Option<&FolderRecord> {
        return self.folders.get(slot);
    }

    /// The part's own listed folder slots.
    fn listed_folders(&self) -> ListedFolders<'_> {
        return listed_folders_of(&self.folders);
    }

    /// The part's own root-level folder rule.
    fn root_group_listed(&self) -> bool {
        return self.has_root_track && self.root_prefixed;
    }
}
