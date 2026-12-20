//! Replacing,
//! clearing and swapping display paths on the parts-backed Search index.
//!
//! What:
//! `replace_library` builds a fresh snapshot beside the old one and publishes it in one step,
//! `clear` publishes an empty snapshot under the generation given,
//! and `replace_paths` builds each part's new paths and folder table while sharing its titles and buckets.
//! A replacement or path swap recomputes the new snapshot's one-character answers from its new parts and paths before publishing.
//! Every writer compares with the snapshot it read and publishes only if the snapshot pointer still names it.
//! Why:
//! the desktop service and the Android surface need a whole library replaced without an empty window,
//! a stale server's append refused,
//! and paths swapped without rebuilding titles and buckets;
//! a path swap changes the order of tied names,
//! so the new snapshot's answers must follow the new paths;
//! publishing by one compare-and-swap keeps one writer when two meet.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const replaceLibrary = (index: SearchIndexParts, generation: number, paths: string[]) => /* build beside, swap */;
//! const replacePaths = (index: SearchIndexParts, generation: number, paths: string[]) => /* share titles, swap */;
//! const clear = (index: SearchIndexParts, generation: number) => /* empty snapshot, swap */;
//! ```

/// Imports the map type that holds a snapshot's folder name to slot table.
use std::collections::HashMap;
/// Imports the shared pointer that lets a swapped part share the old part's titles and buckets.
use std::sync::Arc;

/// Imports the prepared batch type and the two batch builders a replacement needs.
use crate::search_index_batch::{
    PreparedBatch,
    folder_table_from_sightings,
    prepare_batch,
    prepare_folders_only,
};
/// Imports the folder record type and its heap estimator for snapshot and part tables.
use crate::search_index_records::{
    FolderRecord,
    folder_table_heap_bytes,
};
/// Imports the part types and snapshot type that the replacement methods read and publish.
use crate::search_index_parts::{
    IndexSnapshot,
    Part,
    SearchIndexParts,
};
/// Imports the answer map builder and its heap estimate for snapshots built from parts.
use crate::search_index_parts_answers::{
    AnswerMap,
    answers_for_parts,
    answers_heap_bytes,
};
/// Imports the part storage that a swapped part fills with new paths and shared titles.
use crate::search_index_storage::PartStorage;
/// Imports the title comparison that refuses a path swap changing any track's title.
use crate::track_entries::same_title;

/// Methods of `IndexSnapshot` that replace parts and measure their memory.
impl IndexSnapshot {
    /// What:
    /// `from_parts` builds a snapshot from `parts` under `generation`,
    /// merging every part's folder records in part order and summing their track counts and flags.
    /// Why:
    /// a replaced library and a path-swapped library publish new parts,
    /// and their merged folder table must equal the one a fresh index of the same tracks builds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fromParts(generation: number, parts: Part[]): IndexSnapshot { /* fold folders, flags and counts */ }
    /// ```
    pub(crate) fn from_parts(
        generation: u64,
        parts: Vec<Arc<Part>>,
    ) -> IndexSnapshot {
        return Self::from_parts_mode(generation, parts, true);
    }

    /// What:
    /// `from_parts_mode` builds a snapshot from `parts` under `generation`,
    /// holding answers only when `hold_answers` is true.
    /// Why:
    /// production replacements hold answers while the measurement's no-answers arm builds the old shape.
    fn from_parts_mode(
        generation: u64,
        parts: Vec<Arc<Part>>,
        hold_answers: bool,
    ) -> IndexSnapshot {
        // Start with an empty merged folder table and zeroed sums.
        let mut folders: Vec<FolderRecord> = Vec::new();
        let mut folder_slots: HashMap<String, usize> = HashMap::new();
        let mut track_count: usize = 0;
        let mut has_root_track: bool = false;
        let mut root_prefixed: bool = false;
        for part in &parts {
            // Add this part's track count and root-level flags to the snapshot's totals.
            track_count += part.storage.track_count();
            has_root_track |= part.storage.has_root_track;
            root_prefixed |= part.storage.root_prefixed;
            // Fold each of this part's folder records into the merged table in first-seen order.
            for record in &part.storage.folders {
                match folder_slots.get(&record.name) {
                    // An existing folder only gains the part's nested-or-prefixed flag.
                    Some(slot) => folders[*slot].nested_or_prefixed |= record.nested_or_prefixed,
                    None => {
                        // A new folder keeps its record and takes the next slot.
                        folder_slots.insert(record.name.clone(), folders.len());
                        folders.push(record.clone());
                    }
                }
            }
        }
        // Build the immutable snapshot with an empty answer map before filling it.
        let mut snapshot: IndexSnapshot = IndexSnapshot {
            generation,
            track_count,
            parts,
            folders,
            folder_slots,
            has_root_track,
            root_prefixed,
            answers: AnswerMap::new(),
        };
        // Recompute every one-character answer against the new parts and paths when answers are held.
        if hold_answers {
            snapshot.answers = answers_for_parts(&snapshot);
        }
        // Return the immutable snapshot over the parts.
        return snapshot;
    }


    /// What:
    /// `heap_bytes` estimates the memory one snapshot holds:
    /// its part list,
    /// each part's paths,
    /// shared titles and buckets and folder table,
    /// and the snapshot's merged folder table.
    /// Why:
    /// a measurement of the swap while old and new snapshots coexist needs each snapshot's own heap cost
    /// before subtracting the shared title and bucket value counted in both.
    pub(crate) fn heap_bytes(&self) -> usize {
        // Count the part reference vector, the merged folder table and the held answers.
        let mut total: usize = self.parts.capacity() * std::mem::size_of::<Arc<Part>>();
        total += folder_table_heap_bytes(&self.folders, &self.folder_slots);
        total += answers_heap_bytes(&self.answers);
        // Count each part's paths, shared storage and folder table.
        for part in &self.parts {
            total += part.storage.heap_bytes();
        }
        return total;
    }

    /// What:
    /// `shared_heap_bytes` sums the title and bucket storage the snapshot's parts share with their old parts.
    /// Why:
    /// while old and new snapshots coexist the same shared values are held once,
    /// so one snapshot's shared bytes are subtracted when adding the two snapshots' figures.
    #[cfg(test)]
    pub(crate) fn shared_heap_bytes(&self) -> usize {
        // Sum each part's shared title and bucket storage.
        let mut total: usize = 0;
        for part in &self.parts {
            total += part.storage.shared.heap_bytes();
        }
        return total;
    }

    /// What:
    /// `non_shared_heap_bytes` is the snapshot's heap estimate without the title and bucket storage it shares.
    /// Why:
    /// the memory held while old and new snapshots coexist is the old snapshot's full figure
    /// plus the new snapshot's paths,
    /// folder tables and part list.
    #[cfg(test)]
    pub(crate) fn non_shared_heap_bytes(&self) -> usize {
        // Subtract the shared titles and buckets from the snapshot's whole heap figure.
        return self.heap_bytes() - self.shared_heap_bytes();
    }
}

/// What:
/// `swapped_part` builds the part that replaces `part` with `new_paths`,
/// keeping its start position,
/// titles and buckets,
/// or returns `None` when a new path changes a title.
/// Why:
/// a display-path swap keeps every title and bucket,
/// so the new part shares that storage through an `Arc` and copies only paths and folder records;
/// one changed title refuses the whole swap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function swappedPart(part: Part, newPaths: string[]): Part | undefined {
///   if (newPaths.some((p, i) => !sameTitle(part.path(i), p))) return undefined;
///   return new Part(part.start, { paths: newPaths, shared: part.shared, folders: foldersOf(newPaths) });
/// }
/// ```
fn swapped_part<S: AsRef<str>>(
    part: &Part,
    new_paths: &[S],
) -> Option<Part> {
    // Every new path must keep its track's title, because the shared buckets hold title keys.
    for (local, new_path) in new_paths.iter().enumerate() {
        // Borrow the new path text from the generic element.
        let new_text: &str = new_path.as_ref();
        // Compare borrowed title slices without allocating one string per track.
        if !same_title(part.storage.path(local), new_text) {
            // A changed title refuses the whole swap and leaves the library untouched.
            return None;
        }
    }
    // Collect the new paths and folder sightings for this part off the snapshot.
    let PreparedBatch {
        paths,
        folders: sightings,
        has_root_track,
        root_prefixed,
        ..
    } = prepare_folders_only(new_paths);
    // Build this part's folder table by the same rule an append uses.
    let (folders, folder_slots): (Vec<FolderRecord>, HashMap<String, usize>) =
        folder_table_from_sightings(sightings);
    // Share the old part's titles and buckets by cloning its atomic reference and keep its start position.
    let storage: PartStorage = PartStorage {
        paths,
        shared: Arc::clone(&part.storage.shared),
        folders,
        folder_slots,
        has_root_track,
        root_prefixed,
    };
    // Return the replacement part with its unchanged shared storage.
    return Some(Part {
        start: part.start,
        storage,
    });
}

/// What:
/// `prepare_replace_library` builds a fresh snapshot of `paths` under `generation` beside the old library.
/// Why:
/// `replace_library` must finish every allocation and title normalization before publishing,
/// so a search never sees a partially built library or an empty intermediate snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareReplaceLibrary(generation: number, paths: string[]): IndexSnapshot {
///   const part = new Part(0, PartStorage.fromBatch(prepareBatch(paths)));
///   return IndexSnapshot.fromParts(generation, [part]);
/// }
/// ```
pub(crate) fn prepare_replace_library<S: AsRef<str>>(
    generation: u64,
    paths: &[S],
) -> IndexSnapshot {
    return prepare_replace_library_mode(generation, paths, true);
}

/// What:
/// `prepare_replace_library_mode` builds a fresh snapshot of `paths` under `generation`,
/// holding answers only when `hold_answers` is true.
/// Why:
/// the measurement's no-answers arm needs the same fresh library build without answer work.
fn prepare_replace_library_mode<S: AsRef<str>>(
    generation: u64,
    paths: &[S],
    hold_answers: bool,
) -> IndexSnapshot {
    // An empty library has no parts, matching a fresh empty index.
    if paths.is_empty() {
        // Return the empty snapshot under the requested generation.
        return IndexSnapshot::from_parts_mode(generation, Vec::new(), hold_answers);
    }
    // Build one part from the prepared batch of every path.
    let part: Arc<Part> = Arc::new(Part::new(0, prepare_batch(paths)));
    // Put that part into the new snapshot under the requested generation.
    let parts: Vec<Arc<Part>> = vec![part];
    return IndexSnapshot::from_parts_mode(generation, parts, hold_answers);
}

/// Test-only builder of a fresh library snapshot that holds no one-character answers.
#[cfg(test)]
pub(crate) fn prepare_replace_library_without_answers<S: AsRef<str>>(
    generation: u64,
    paths: &[S],
) -> IndexSnapshot {
    return prepare_replace_library_mode(generation, paths, false);
}

/// What:
/// `prepare_replace_paths` builds the snapshot whose parts carry `new_paths` under `expected_generation`,
/// or returns `None` for a stale generation,
/// another track count or a changed title.
/// Why:
/// the path swap is prepared beside the library and refused as a whole before publishing,
/// so the library is left exactly as it was on every refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareReplacePaths(snapshot: IndexSnapshot, expected: number, newPaths: string[]): IndexSnapshot | undefined {
///   if (snapshot.generation !== expected || newPaths.length !== snapshot.trackCount) return undefined;
///   const parts = snapshot.parts.map((part) => swappedPart(part, sliceFor(part, newPaths)));
///   return IndexSnapshot.fromParts(snapshot.generation, parts);
/// }
/// ```
pub(crate) fn prepare_replace_paths<S: AsRef<str>>(
    snapshot: &IndexSnapshot,
    expected_generation: u64,
    new_paths: &[S],
) -> Option<IndexSnapshot> {
    return prepare_replace_paths_mode(snapshot, expected_generation, new_paths, true);
}

/// What:
/// `prepare_replace_paths_mode` builds the path-swapped snapshot,
/// recomputing answers only when `hold_answers` is true.
/// Why:
/// the measurement's no-answers arm needs the same path copy and folder rebuild without answer work.
fn prepare_replace_paths_mode<S: AsRef<str>>(
    snapshot: &IndexSnapshot,
    expected_generation: u64,
    new_paths: &[S],
    hold_answers: bool,
) -> Option<IndexSnapshot> {
    // Refuse a stale library number before touching any part.
    if snapshot.generation != expected_generation {
        // `None` means the replacement was refused and the library stays as it was.
        return None;
    }
    // Refuse a path list that does not cover exactly the snapshot's tracks.
    if new_paths.len() != snapshot.track_count {
        // Return the absent variant of `Option`.
        return None;
    }
    // Build one replacement part per old part while preserving each part's track range.
    let mut new_parts: Vec<Arc<Part>> = Vec::with_capacity(snapshot.parts.len());
    let mut position: usize = 0;
    for part in &snapshot.parts {
        // Take the slice of new paths that belongs to this part's library range.
        let count: usize = part.storage.track_count();
        let slice: &[S] = &new_paths[position..position + count];
        // Build the swapped part or refuse the whole replacement on a changed title.
        let Some(swapped) = swapped_part(part, slice) else {
            // A changed title in any part refuses every part.
            return None;
        };
        // Keep the new part and advance to the next part's range.
        new_parts.push(Arc::new(swapped));
        position += count;
    }
    // Build one snapshot over the new parts with the same generation and merged folder table.
    return Some(IndexSnapshot::from_parts_mode(snapshot.generation, new_parts, hold_answers));
}

/// Test-only builder of a path-swapped snapshot that holds no one-character answers.
#[cfg(test)]
pub(crate) fn prepare_replace_paths_without_answers<S: AsRef<str>>(
    snapshot: &IndexSnapshot,
    expected_generation: u64,
    new_paths: &[S],
) -> Option<IndexSnapshot> {
    return prepare_replace_paths_mode(snapshot, expected_generation, new_paths, false);
}

/// What:
/// `prepare_clear` builds an empty snapshot under `generation`.
/// Why:
/// clearing publishes a library with no tracks and no parts under the generation the caller names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareClear(generation: number): IndexSnapshot { return IndexSnapshot.fromParts(generation, []); }
/// ```
pub(crate) fn prepare_clear(generation: u64) -> IndexSnapshot {
    // An empty snapshot has no parts, no folders, no tracks and no answers.
    return IndexSnapshot::from_parts(generation, Vec::new());
}

/// Methods of `SearchIndexParts` that publish replacements and clear the library.
impl SearchIndexParts {
    /// What:
    /// `publish_snapshot` publishes `next` only if the snapshot pointer still names `read`.
    /// Why:
    /// every writer compares with the snapshot it read,
    /// so two writers that meet publish one result and refuse the other.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const published = index.publishSnapshot(read, next); // false when another writer published first
    /// ```
    pub(crate) fn publish_snapshot(
        &self,
        read: &Arc<IndexSnapshot>,
        next: IndexSnapshot,
    ) -> bool {
        // Wrap the next snapshot in the atomic reference the swap expects.
        let next_arc: Arc<IndexSnapshot> = Arc::new(next);
        // Compare the pointer with the snapshot this writer read and publish only on a match.
        let previous = self.snapshot.compare_and_swap(read, next_arc);
        // The swap succeeded exactly when the pointer it replaced is the snapshot read.
        return Arc::ptr_eq(read, &*previous);
    }

    /// What:
    /// `replace_library` builds `paths` as a fresh library beside the old one under `generation`
    /// and publishes it in one step.
    /// Why:
    /// a search meanwhile sees the old library whole or the new one whole,
    /// never a mixture and never an empty one;
    /// losing a race with another writer refuses the replacement and leaves the library as it was.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const replaced = parts.replaceLibrary(generation, paths);
    /// ```
    pub fn replace_library<S: AsRef<str>>(
        &self,
        generation: u64,
        paths: &[S],
    ) -> bool {
        // Read one snapshot before building so the publication compares with it.
        let read: Arc<IndexSnapshot> = Arc::clone(&*self.snapshot.load());
        // Build the new library beside the old one before touching the published pointer.
        let next: IndexSnapshot = prepare_replace_library(generation, paths);
        // Publish only if the pointer still names the snapshot read.
        return self.publish_snapshot(&read, next);
    }

    /// What:
    /// `replace_paths` publishes parts with `new_paths` and their new folder tables when the library is still
    /// `expected_generation`,
    /// has the same track count and keeps every title.
    /// Why:
    /// a path swap keeps titles and buckets but changes paths and folders;
    /// sharing the unchanged titles and buckets and publishing in one step keeps a search consistent,
    /// and a stale generation,
    /// another count or a changed title refuses the swap with the library left as it was.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const swapped = parts.replacePaths(expectedGeneration, newPaths);
    /// ```
    pub fn replace_paths<S: AsRef<str>>(
        &self,
        expected_generation: u64,
        new_paths: &[S],
    ) -> bool {
        // Read one snapshot and refuse before building when the generation or count or title disagrees.
        let read: Arc<IndexSnapshot> = Arc::clone(&*self.snapshot.load());
        // Build the new parts beside the old ones, sharing each old part's titles and buckets.
        let Some(next) = prepare_replace_paths(&read, expected_generation, new_paths) else {
            return false;
        };
        // Publish only if the pointer still names the snapshot read.
        return self.publish_snapshot(&read, next);
    }

    /// What:
    /// `clear` publishes an empty library under `generation`.
    /// Why:
    /// a caller that replaces a library with no tracks can start over with one empty snapshot;
    /// losing a race with another writer refuses the clear and leaves the library as it was.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const cleared = parts.clear(generation);
    /// ```
    pub fn clear(
        &self,
        generation: u64,
    ) -> bool {
        // Read one snapshot before publishing so the comparison sees any writer that got there first.
        let read: Arc<IndexSnapshot> = Arc::clone(&*self.snapshot.load());
        // Build the empty snapshot under the requested generation.
        let next: IndexSnapshot = prepare_clear(generation);
        // Publish only if the pointer still names the snapshot read.
        return self.publish_snapshot(&read, next);
    }

    /// What:
    /// `heap_bytes` estimates the memory the loaded snapshot holds.
    /// Why:
    /// the scale tests and the swap measurement report the cost of the parts shape against the whole index.
    #[must_use]
    pub fn heap_bytes(&self) -> usize {
        // Load one snapshot and sum its part lists, paths, shared storage and folder tables.
        let snapshot = self.snapshot.load();
        return IndexSnapshot::heap_bytes(&snapshot);
    }
}

/// What:
/// `mod tests;` pulls in the replacement,
/// clearing,
/// path-swap and measurement tests from its sidecar file.
/// Why:
/// the tests live in a sidecar file so this module stays under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // unit tests are in search_index_parts_replacement_tests.rs
/// ```
#[cfg(test)]
#[path = "search_index_parts_replacement_tests.rs"]
mod tests;
