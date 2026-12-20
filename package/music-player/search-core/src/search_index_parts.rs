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
//! A query of two characters or more tiers the parts on several threads when the work of all parts together reaches the whole index's threshold,
//! sharing consecutive groups of parts among them;
//! a one-character query reads the answer held on the loaded snapshot.
//! Why:
//! the owner chose immutable parts on 2026-12-20 so no search waits behind a writer or a shared cache guard;
//! every part is read through shared references only,
//! and the merged folder table and held one-character answers make a search over parts answer exactly as a search over one whole index.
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
/// Imports the thread module whose scope shares a snapshot's parts among workers.
use std::thread;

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
/// Imports the shared track scanning and rules that decide and share a parts scan among threads.
use crate::search_index_query_scan::{
    SCAN_THREADS,
    candidate_member_count,
    single_character_query,
    track_matches,
};
/// Imports the ranked candidate type and the result view trait.
use crate::search_index_rank::Ranked;
/// Imports the snapshot answer map and the append merge rule.
use crate::search_index_parts_answers::{
    AnswerMap,
    answers_after_part,
};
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
    pub(crate) fn new(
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
/// `part_candidates` scans one part for `terms`,
/// shifts its part-local candidates to library positions,
/// and returns them with how many matched.
/// Why:
/// the sequential parts path and each parallel worker turn part-local track numbers into library positions by one rule,
/// and the `parallel_from` argument lets a one-part snapshot keep the whole index's own scan rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function partCandidates(part: Part, terms: string[], joined: string, parallelFrom: number): [Ranked[], number] {
///   const [ranked, total] = trackMatches(part.storage, terms, joined, parallelFrom);
///   for (const candidate of ranked) candidate.id = part.start + candidate.id;
///   return [ranked, total];
/// }
/// ```
fn part_candidates(
    part: &Part,
    terms: &[String],
    joined: &str,
    parallel_from: usize,
) -> (Vec<Ranked>, usize) {
    // Tier this part's chosen bucket with the caller's thread rule.
    let (mut ranked, total): (Vec<Ranked>, usize) =
        track_matches(&part.storage, terms, joined, parallel_from);
    // Shift every part-local candidate number to its library position.
    for candidate in &mut ranked {
        candidate.id = u32::try_from(part.start + candidate.id as usize)
            .expect("a library holds under four billion tracks");
    }
    // Hand back the shifted candidates and how many matched.
    return (ranked, total);
}

/// What:
/// `scan_parts_group` scans one consecutive group of parts on the calling thread and adds up its match count.
/// Why:
/// the parallel parts scan gives each worker one consecutive group of parts,
/// and joining groups in order keeps the candidate list in library order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanPartsGroup(parts: Part[], terms: string[], joined: string, parallelFrom: number): [Ranked[], number] {
///   const candidates: Ranked[] = []; let total = 0;
///   for (const part of parts) {
///     const [more, count] = partCandidates(part, terms, joined, parallelFrom);
///     candidates.push(...more); total += count;
///   }
///   return [candidates, total];
/// }
/// ```
pub(crate) fn scan_parts_group(
    parts: &[Arc<Part>],
    terms: &[String],
    joined: &str,
    parallel_from: usize,
) -> (Vec<Ranked>, usize) {
    // Accumulate every part's candidates and match count in group order.
    let mut candidates: Vec<Ranked> = Vec::new();
    let mut track_total: usize = 0;
    for part in parts {
        // Scan this part and extend the group list with its shifted candidates.
        let (part_ranked, part_total): (Vec<Ranked>, usize) =
            part_candidates(part, terms, joined, parallel_from);
        track_total += part_total;
        candidates.extend(part_ranked);
    }
    // Return the group's candidates and count.
    return (candidates, track_total);
}

/// What:
/// `scan_parts_in_parallel` scans a snapshot's parts in at most `SCAN_THREADS` consecutive groups
/// and joins their candidates in order.
/// Why:
/// a search over parts uses the whole index's four-thread rule,
/// and the threads share the snapshot read-only with no lock between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanPartsInParallel(parts: Part[], terms: string[], joined: string): [Ranked[], number] {
///   const groupLength = Math.ceil(parts.length / SCAN_THREADS);
///   const groups = chunks(parts, groupLength);
///   return joinInOrder(groups.map((group) => spawn(() => scanPartsGroup(group, terms, joined, MAX))));
/// }
/// ```
fn scan_parts_in_parallel(
    parts: &[Arc<Part>],
    terms: &[String],
    joined: &str,
) -> (Vec<Ranked>, usize) {
    // Cut the parts into at most SCAN_THREADS consecutive groups and log the scan shape.
    let group_len: usize = parts.len().div_ceil(SCAN_THREADS);
    tracing::debug!(
        parts = parts.len(),
        group_len,
        "scanning a snapshot's parts on several threads"
    );
    // Spawn one scoped thread per group and join their candidates in group order.
    #[cfg_attr(
        dylint_lib = "monochromatic_lint_closure",
        expect(
            avoidable_closure,
            reason = "std::thread::scope takes only a callable bounded by the scope, and the scoped spawn takes only a callable that borrows the part group, the terms and the joined text; no named function can carry them and no loop can start the threads"
        )
    )]
    return thread::scope(|scope| {
        let mut workers: Vec<thread::ScopedJoinHandle<'_, (Vec<Ranked>, usize)>> = Vec::new();
        for group in parts.chunks(group_len) {
            workers.push(scope.spawn(move || {
                return scan_parts_group(group, terms, joined, usize::MAX);
            }));
        }
        let mut candidates: Vec<Ranked> = Vec::new();
        let mut track_total: usize = 0;
        for worker in workers {
            match worker.join() {
                Ok((group_ranked, group_total)) => {
                    track_total += group_total;
                    candidates.extend(group_ranked);
                }
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        return (candidates, track_total);
    });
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
    pub(crate) parts: Vec<Arc<Part>>,
    /// Merged top-level folder records in the whole index's first-seen order.
    pub(crate) folders: Vec<FolderRecord>,
    /// Position of each folder name in `folders`.
    pub(crate) folder_slots: HashMap<String, usize>,
    /// Whether any track in the snapshot has fewer than two path segments.
    pub(crate) has_root_track: bool,
    /// Whether a root-level track in the snapshot starts with `Unfiled/`.
    pub(crate) root_prefixed: bool,
    /// One-character answers of this snapshot, keyed by first character.
    pub(crate) answers: AnswerMap,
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
            answers: AnswerMap::new(),
        };
    }

    /// What:
    /// `with_part_mode` builds the snapshot after `part`,
    /// sharing every old part and appending `part`,
    /// holding its one-character answers only when `hold_answers` is true.
    /// Why:
    /// production appends always hold answers while the measurement's no-answers arm builds the old shape
    /// through the same part and folder merge.
    fn with_part_mode(
        &self,
        part: Arc<Part>,
        hold_answers: bool,
    ) -> IndexSnapshot {
        // Copy the short list of part references and append the new part.
        let mut parts: Vec<Arc<Part>> = self.parts.clone();
        parts.push(Arc::clone(&part));
        // Copy the merged folder table and fold the new part's folder records into it.
        let mut folders: Vec<FolderRecord> = self.folders.clone();
        let mut folder_slots: HashMap<String, usize> = self.folder_slots.clone();
        for record in &part.storage.folders {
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
        let track_count: usize = self.track_count + part.storage.track_count();
        let has_root_track: bool = self.has_root_track || part.storage.has_root_track;
        let root_prefixed: bool = self.root_prefixed || part.storage.root_prefixed;
        // Build the immutable next snapshot with an empty answer map before filling it.
        let mut next: IndexSnapshot = IndexSnapshot {
            generation: self.generation,
            track_count,
            parts,
            folders,
            folder_slots,
            has_root_track,
            root_prefixed,
            answers: AnswerMap::new(),
        };
        // Merge the new part's answers with the old snapshot's answers against the next snapshot's paths.
        if hold_answers {
            next.answers = answers_after_part(&next, &self.answers, &part);
        }
        // Return the immutable next snapshot.
        return next;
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
    pub(crate) snapshot: ArcSwap<IndexSnapshot>,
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
    /// `append` adds one prepared batch as one new part when the library is still `expected_generation`
    /// and holds exactly `expected_tracks` tracks.
    /// Why:
    /// two callers' appends could otherwise interleave batch by batch and shift every track's position with no error,
    /// and a feeder of a replaced library must not land its late batch in the new one;
    /// a stale generation or mismatched count is refused and leaves the library exactly as it was.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const accepted = index.append(knownGeneration, knownTracks, prepareBatch(names)); // false when stale or another count
    /// ```
    pub fn append(
        &self,
        expected_generation: u64,
        expected_tracks: usize,
        batch: PreparedBatch,
    ) -> bool {
        // Read one snapshot and refuse before building a part when the generation or count differs.
        let read: Arc<IndexSnapshot> = Arc::clone(&*self.snapshot.load());
        let prepared: Option<IndexSnapshot> = append_next(
            &read,
            expected_generation,
            expected_tracks,
            batch,
        );
        // A refused precondition publishes nothing and leaves the library exactly as it was.
        let Some(next_snapshot) = prepared else {
            return false;
        };
        // Publish by comparing with the snapshot this writer read.
        return self.publish_snapshot(&read, next_snapshot);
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
        return self.search_with(query, PARALLEL_SCAN_FROM);
    }

    /// What:
    /// `search_with` answers one query,
    /// scanning the snapshot's parts on several threads when their work together reaches `parallel_from`.
    /// Why:
    /// tests force the parallel parts path on small libraries and the sequential path on large ones,
    /// so both are proven to answer as the whole index and the oracle.
    #[must_use]
    pub(crate) fn search_with(
        &self,
        query: &str,
        parallel_from: usize,
    ) -> SearchState {
        // Load one snapshot for the whole query.
        let snapshot = self.snapshot.load();
        // Decide the early states or split the query into terms.
        let (terms, joined): (Vec<String>, String) =
            match start_query(query, snapshot.track_count) {
                QueryStart::Finished(state) => return state,
                QueryStart::Ready(terms, joined) => (terms, joined),
            };
        // Read the held one-character answer, or scan every part through one rule and shift candidates to library positions.
        let (candidates, track_total): (Vec<Ranked>, usize) =
            if let Some(character) = single_character_query(&terms) {
                // Read the loaded snapshot's held one-character answer without ranking the parts again.
                snapshot.answer_candidates(character)
            } else if snapshot.parts.len() == 1 {
                // A one-part snapshot keeps the whole index's own scan rule for its single bucket.
                let part: &Arc<Part> = &snapshot.parts[0];
                part_candidates(part, &terms, &joined, parallel_from)
            } else {
                // Sum the chosen bucket work across every part; the parts together decide whether threads are used.
                let mut total_work: usize = 0;
                for part in &snapshot.parts {
                    total_work += candidate_member_count(&part.storage, &terms);
                }
                if total_work >= parallel_from {
                    // Share the parts out among the threads that scan them.
                    scan_parts_in_parallel(&snapshot.parts, &terms, &joined)
                } else {
                    // The work together is below the threshold, so scan the parts one after another.
                    scan_parts_group(&snapshot.parts, &terms, &joined, usize::MAX)
                }
            };
        // Merge folders, select the best rows and build the state on the snapshot view.
        return finish_track_query(&**snapshot, query, &terms, &joined, candidates, track_total);
    }
}

/// What:
/// `append_next` builds the snapshot after appending `batch` to `read`,
/// or `None` when `read` has another generation or track count.
/// Why:
/// every append and the concurrent-writer tests prepare their next snapshot by this one rule
/// before publishing it against the snapshot they read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appendNext(read: IndexSnapshot, generation: number, tracks: number, batch: PreparedBatch): IndexSnapshot | undefined {
///   if (read.generation !== generation || read.trackCount !== tracks) return undefined;
///   const part = new Part(tracks, PartStorage.fromBatch(batch));
///   return read.withPart(part);
/// }
/// ```
pub(crate) fn append_next(
    read: &IndexSnapshot,
    expected_generation: u64,
    expected_tracks: usize,
    batch: PreparedBatch,
) -> Option<IndexSnapshot> {
    return append_next_mode(read, expected_generation, expected_tracks, batch, true);
}

/// What:
/// `append_next_mode` builds the snapshot after appending `batch` to `read`,
/// holding one-character answers only when `hold_answers` is true.
/// Why:
/// the measurement's no-answers arm needs the same precondition and part construction without answer work.
fn append_next_mode(
    read: &IndexSnapshot,
    expected_generation: u64,
    expected_tracks: usize,
    batch: PreparedBatch,
    hold_answers: bool,
) -> Option<IndexSnapshot> {
    // Refuse a stale library number or another track count before building the part.
    if read.generation != expected_generation || read.track_count != expected_tracks {
        // `None` is the absent variant of `Option`.
        return None;
    }
    // Build the one immutable part whose first track sits at the expected library position.
    let part: Arc<Part> = Arc::new(Part::new(expected_tracks, batch));
    // Return the next snapshot that shares every old part and folds in the new one.
    return Some(read.with_part_mode(part, hold_answers));
}

/// Test-only builder of the next snapshot that holds no one-character answers.
#[cfg(test)]
pub(crate) fn append_next_without_answers(
    read: &IndexSnapshot,
    expected_generation: u64,
    expected_tracks: usize,
    batch: PreparedBatch,
) -> Option<IndexSnapshot> {
    return append_next_mode(read, expected_generation, expected_tracks, batch, false);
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
