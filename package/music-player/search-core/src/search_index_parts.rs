//! The shared Search index held as immutable parts and read as snapshots.
//!
//! What:
//! `SearchIndexParts` holds a snapshot of an append-only library:
//! a list of immutable parts in library order,
//! the merged folder table of the snapshot,
//! and the library number.
//! Each append builds one part from a prepared batch,
//! publishes a new list of parts that shares every older part atomically with `arc-swap`,
//! and a search loads one snapshot and never waits for a writer.
//! Why:
//! the owner chose immutable parts on 2026-12-20 so no search waits behind a writer or a shared cache guard;
//! every part is read through shared references only,
//! and the merged folder table makes a search over parts answer exactly as a search over one whole index.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class SearchIndexParts {
//!   private snapshot = new ArcSwap(IndexSnapshot.empty(generation));
//!   append(expectedTracks: number, batch: PreparedBatch): boolean { /* check count, build part, swap */ }
//!   search(query: string): SearchState { const snapshot = this.snapshot.load(); /* match parts, merge */ }
//! }
//! ```

/// Imports the atomic swap that publishes a new snapshot without blocking a reader.
use arc_swap::ArcSwap;
/// Imports the map type that maps each folder name to its slot in the merged folder table.
use std::collections::HashMap;
/// Imports the shared reference that lets old and new snapshots share immutable parts.
use std::sync::Arc;

/// Imports the prepared batch that one append turns into one part.
use crate::search_index_batch::PreparedBatch;
/// Imports the listed-folder iterator and its builder for the snapshot's merged folder table.
use crate::search_index::{
    ListedFolders,
    listed_folders_of,
};
/// Imports the shared query functions and the parallel scan threshold.
use crate::search_index_query::{
    PARALLEL_SCAN_FROM,
    QueryStart,
    finish_track_query,
    start_query,
};
/// Imports the shared track scanning that matches one part's tracks.
use crate::search_index_query_scan::track_matches;
/// Imports the ranked candidate type and the result view trait.
use crate::search_index_rank::Ranked;
/// Imports the immutable storage of one part.
use crate::search_index_storage::PartStorage;
/// Imports the folder record type for the snapshot's merged folder table.
use crate::search_index_records::FolderRecord;
/// Imports the result view that ordering and row building read from a snapshot.
use crate::search_index_view::ResultView;
/// Imports the search state that a query returns.
use crate::search_results::SearchState;

/// What:
/// `pub(crate) struct Part` is one immutable append's tracks and merged folder table.
/// Why:
/// a part is never changed after it is published,
/// so searches and new snapshots share it without copying its storage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Part = { start: number; storage: PartStorage };
/// ```
#[derive(Debug)]
pub(crate) struct Part {
    /// Library position of this part's first track.
    pub(crate) start: usize,
    /// Text and buckets of this part's tracks,
    /// with part-local track numbers.
    pub(crate) storage: PartStorage,
}

/// Methods of `Part`.
impl Part {
    /// What:
    /// `new` builds one part from `batch`,
    /// whose first track sits at library position `start`.
    /// Why:
    /// each append turns one prepared batch into one immutable part.
    fn new(
        start: usize,
        batch: PreparedBatch,
    ) -> Part {
        // Put the batch's tracks at the part's library offset and fill their local storage.
        return Part {
            start,
            storage: PartStorage::from_batch(batch),
        };
    }
}

/// What:
/// `pub(crate) struct IndexSnapshot` is one immutable view of the library as a list of parts.
/// Why:
/// a search loads one snapshot and sees one consistent library;
/// a writer publishes a new snapshot that shares all old parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IndexSnapshot = {
///   generation: number; trackCount: number; parts: Part[];
///   folders: FolderRecord[]; folderSlots: Map<string, number>;
///   hasRootTrack: boolean; rootPrefixed: boolean;
/// };
/// ```
#[derive(Debug)]
pub(crate) struct IndexSnapshot {
    /// Number of the library this snapshot describes.
    pub(crate) generation: u64,
    /// Total number of tracks in the snapshot.
    pub(crate) track_count: usize,
    /// Immutable parts in library order.
    parts: Vec<Arc<Part>>,
    /// Merged top-level folder records in the whole index's first-seen order.
    folders: Vec<FolderRecord>,
    /// Position of each folder name in `folders`.
    folder_slots: HashMap<String, usize>,
    /// Whether any track in the snapshot has fewer than two path segments.
    has_root_track: bool,
    /// Whether a root-level track in the snapshot starts with `Unfiled/`.
    root_prefixed: bool,
}

/// Methods of `IndexSnapshot`.
impl IndexSnapshot {
    /// What:
    /// `empty` makes the snapshot of an empty library `generation`.
    /// Why:
    /// a new shared index starts with no parts and no folders.
    fn empty(generation: u64) -> IndexSnapshot {
        // An empty snapshot has no parts, no folders and no tracks.
        return IndexSnapshot {
            generation,
            track_count: 0,
            parts: Vec::new(),
            folders: Vec::new(),
            folder_slots: HashMap::new(),
            has_root_track: false,
            root_prefixed: false,
        };
    }

    /// What:
    /// `with_part` returns a new snapshot that shares every old part and appends `part`.
    /// Why:
    /// publishing a new part must not copy old parts;
    /// merging the new part's folders keeps the folder table equal to a whole index's.
    fn with_part(
        &self,
        part: Arc<Part>,
    ) -> IndexSnapshot {
        // Copy the short list of part references and append the new part.
        let mut parts: Vec<Arc<Part>> = self.parts.clone();
        parts.push(part);
        // Copy the merged folder table and fold the new part's folder records into it.
        let mut folders: Vec<FolderRecord> = self.folders.clone();
        let mut folder_slots: HashMap<String, usize> = self.folder_slots.clone();
        let last: &Part = parts
            .last()
            .expect("the list has the new part after pushing it");
        for record in &last.storage.folders {
            match folder_slots.get(&record.name) {
                // An existing folder only gains the new part's nested-or-prefixed flag.
                Some(slot) => folders[*slot].nested_or_prefixed |= record.nested_or_prefixed,
                None => {
                    // A new folder keeps its record and takes the next slot.
                    folder_slots.insert(record.name.clone(), folders.len());
                    folders.push(record.clone());
                }
            }
        }
        // Carry the root-level flags across all parts.
        let track_count: usize = self.track_count + last.storage.track_count();
        let has_root_track: bool = self.has_root_track || last.storage.has_root_track;
        let root_prefixed: bool = self.root_prefixed || last.storage.root_prefixed;
        // Return the immutable next snapshot.
        return IndexSnapshot {
            generation: self.generation,
            track_count,
            parts,
            folders,
            folder_slots,
            has_root_track,
            root_prefixed,
        };
    }

    /// What:
    /// `part_for_position` finds the part holding library position and its local position.
    /// Why:
    /// result ordering and row building read a track's path by its library position.
    fn part_for_position(
        &self,
        position: usize,
    ) -> Option<(&Part, usize)> {
        // Binary search the parts by their contiguous start positions.
        let mut low: usize = 0;
        let mut high: usize = self.parts.len();
        while low < high {
            let middle: usize = low + (high - low) / 2;
            let part: &Part = &self.parts[middle];
            let end: usize = part.start + part.storage.track_count();
            if position < part.start {
                high = middle;
            } else if position >= end {
                low = middle + 1;
            } else {
                return Some((part, position - part.start));
            }
        }
        return None;
    }
}

/// What:
/// `impl ResultView for IndexSnapshot` gives ordering and row building the snapshot's paths and folder table.
/// Why:
/// a snapshot's candidates carry library positions and snapshot folder slots,
/// so one generic ranking and row builder can serve it and a whole index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // IndexSnapshot satisfies ResultView by finding the part of each track position.
/// ```
impl ResultView for IndexSnapshot {
    /// Finds the part holding `position` and returns that track's display path.
    fn path(
        &self,
        position: usize,
    ) -> &str {
        return match self.part_for_position(position) {
            Some((part, local)) => part.storage.path(local),
            None => "",
        };
    }

    /// Reads a folder record by its snapshot slot.
    fn folder(
        &self,
        slot: usize,
    ) -> Option<&FolderRecord> {
        return self.folders.get(slot);
    }

    /// Iterates the slots of the folders that Search offers from the merged folder table.
    fn listed_folders(&self) -> ListedFolders<'_> {
        return listed_folders_of(&self.folders);
    }

    /// Applies the root-level folder rule to the snapshot's merged flags.
    fn root_group_listed(&self) -> bool {
        return self.has_root_track && self.root_prefixed;
    }
}

/// What:
/// `pub struct SearchIndexParts` holds a library as immutable parts behind one atomic snapshot pointer.
/// Why:
/// a writer can publish a new part without making a search wait,
/// and a search reads one consistent snapshot of the parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SearchIndexParts {
///   constructor(generation: number) { /* empty snapshot */ }
///   append(expectedTracks: number, batch: PreparedBatch): boolean { /* ... */ }
///   search(query: string): SearchState { /* ... */ }
/// }
/// ```
pub struct SearchIndexParts {
    /// The current snapshot pointer;
    /// a writer swaps it atomically and a search loads it once.
    snapshot: ArcSwap<IndexSnapshot>,
}

/// Methods of `SearchIndexParts`.
impl SearchIndexParts {
    /// What:
    /// `new` makes an empty shared index for library `generation`.
    /// Why:
    /// an empty library has no parts and no tracks.
    #[must_use]
    pub fn new(generation: u64) -> SearchIndexParts {
        // Wrap the empty snapshot in one atomic pointer.
        return SearchIndexParts {
            snapshot: ArcSwap::from_pointee(IndexSnapshot::empty(generation)),
        };
    }

    /// What:
    /// `generation` is the library number of the loaded snapshot.
    /// Why:
    /// callers compare the number to know when a library was replaced.
    #[must_use]
    pub fn generation(&self) -> u64 {
        return self.snapshot.load().generation;
    }

    /// What:
    /// `track_count` is the number of tracks the loaded snapshot holds.
    /// Why:
    /// a track's position is its index in the library,
    /// and the count is the next position and the expected count of the next append.
    #[must_use]
    pub fn track_count(&self) -> usize {
        return self.snapshot.load().track_count;
    }

    /// What:
    /// `append` adds one prepared batch as one new part when the library holds exactly `expected_tracks` tracks.
    /// Why:
    /// two callers' appends could otherwise interleave batch by batch and shift every track's position with no error;
    /// a mismatched count is refused and leaves the library exactly as it was.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const accepted = index.append(knownTracks, prepareBatch(names)); // false when another count
    /// ```
    pub fn append(
        &self,
        expected_tracks: usize,
        batch: PreparedBatch,
    ) -> bool {
        // Load the current snapshot and refuse before building a part when the count differs.
        let mut current = self.snapshot.load();
        if current.track_count != expected_tracks {
            return false;
        }
        // Build the one immutable part that this append publishes;
        // its first track sits at the expected library position.
        let part: Arc<Part> = Arc::new(Part::new(expected_tracks, batch));
        // Retry the compare-and-swap while another writer changes the snapshot.
        loop {
            // A changed snapshot with another count refuses this append.
            if current.track_count != expected_tracks {
                return false;
            }
            // Build the next snapshot from the current one and the new part.
            let next: Arc<IndexSnapshot> = Arc::new(current.with_part(Arc::clone(&part)));
            // Publish it only if the pointer still names the snapshot we read.
            let previous = self.snapshot.compare_and_swap(&*current, next);
            if Arc::ptr_eq(&*current, &*previous) {
                return true;
            }
            // Another writer moved the pointer; read the new snapshot and retry.
            current = previous;
        }
    }

    /// What:
    /// `search` answers one query over the parts of one loaded snapshot.
    /// Why:
    /// a search never waits for a writer and always sees a consistent set of parts;
    /// matching each part and ranking all candidates together gives the answer of one whole index.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const state = parts.search("cam"); // same SearchState as a whole index
    /// ```
    #[must_use]
    pub fn search(
        &self,
        query: &str,
    ) -> SearchState {
        // Load one snapshot for the whole query.
        let snapshot = self.snapshot.load();
        // Decide the early states or split the query into terms.
        let (terms, joined): (Vec<String>, String) =
            match start_query(query, snapshot.track_count) {
                QueryStart::Finished(state) => return state,
                QueryStart::Ready(terms, joined) => (terms, joined),
            };
        // Match every part and shift its candidates to library positions.
        let mut candidates: Vec<Ranked> = Vec::new();
        let mut track_total: usize = 0;
        for part in &snapshot.parts {
            let (mut part_ranked, part_total): (Vec<Ranked>, usize) =
                track_matches(&part.storage, &terms, &joined, PARALLEL_SCAN_FROM);
            track_total += part_total;
            for candidate in &mut part_ranked {
                candidate.id = u32::try_from(part.start + candidate.id as usize)
                    .expect("a library holds under four billion tracks");
            }
            candidates.extend(part_ranked);
        }
        // Merge folders, select the best rows and build the state on the snapshot view.
        return finish_track_query(&**snapshot, query, &terms, &joined, candidates, track_total);
    }
}

/// What:
/// `mod tests;` pulls in the parts equality and append tests from `search_index_parts_tests.rs`.
/// Why:
/// the tests live in a sidecar file so this module stays under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // unit tests are in search_index_parts_tests.rs
/// ```
#[cfg(test)]
#[path = "search_index_parts_tests.rs"]
mod tests;
