//! Merging the trailing small parts of a parts-backed Search index.
//!
//! What:
//! `append_next_merging` builds the next snapshot of a parts index after one append:
//! it adds the appended batch's tracks and,
//! when the trailing parts smaller than the set size now add up to that size,
//! replaces them and the batch with one merged part whose buffers hold exactly their tracks.
//! The merged snapshot shares every earlier part,
//! keeps the tracks in library order and carries the answer map built for the append.
//! `merged_part` builds that part from earlier parts and one prepared batch.
//! Why:
//! the owner chose tail merging on 2026-12-20 so a large library in small appends keeps a few hundred parts
//! without rebuilding the last part on every append;
//! merging only small trailing parts means each track is copied into a merged part once,
//! the old snapshot stays readable while the new part is built,
//! and one compare-and-swap publishes the result with no lock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function appendNextMerging(read: IndexSnapshot, generation: number, tracks: number, setSize: number | undefined, batch: PreparedBatch): IndexSnapshot | undefined {
//!   if (read.generation !== generation || read.trackCount !== tracks) return undefined;
//!   const tail = trailingSmallStart(read.parts, setSize);
//!   if (batch.count < setSize && tail < read.parts.length && read.tracksAfter(tail) + batch.count >= setSize) {
//!     const merged = mergedPart(read.parts.slice(tail), batch, read.parts[tail].start);
//!     return snapshotWithMergedTail(read, tail, merged, batch.count);
//!   }
//!   return appendNext(read, generation, tracks, batch);
//! }
//! ```

/// Imports the map type that holds folder slots and the per-key member counts.
use std::collections::HashMap;
/// Imports the set type that counts distinct folders once before sizing their vector.
use std::collections::HashSet;
/// Imports the shared reference that holds each immutable part in a snapshot.
use std::sync::Arc;

/// Imports the prepared batch whose tracks a merge appends after the merged earlier parts.
use crate::search_index_batch::PreparedBatch;
/// Imports the answer map type that a merged snapshot starts with before the append's answers attach.
use crate::search_index_parts_answers::AnswerMap;
/// Imports the answer merge rule that fills the appended tracks' answers for the merged snapshot.
use crate::search_index_parts_answers::answers_after_appended_tracks;
/// Imports the never-merge append rule that handles a write whose trailing parts stay below the set size.
use crate::search_index_parts::append_next;
/// Imports the snapshot and part types that an append and a merge build and publish.
use crate::search_index_parts::{
    IndexSnapshot,
    Part,
};
/// Imports the folder record and builder that a merged part folds from its source parts.
use crate::search_index_records::{
    FolderRecord,
    folder_record,
};
/// Imports the part storage and shared storage that a merged part fills with exact-size buffers.
use crate::search_index_storage::{
    PartStorage,
    SharedPartStorage,
};
/// Imports the text arena type that holds merged paths and normalized titles.
use crate::search_index_text::TextArena;

/// What:
/// `MERGE_SET_SIZE` is the number of names the trailing small parts must add up to before a write merges them.
/// Why:
/// the owner left the set size to the session's measurement;
/// this constant is the size the round measured and chose,
/// and every index made through `SearchIndexParts::new` uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MERGE_SET_SIZE = 10_000;
/// ```
pub(crate) const MERGE_SET_SIZE: usize = 10_000;

/// What:
/// `trailing_small_start` returns the index of the first part in the trailing run of parts smaller than `set_size`.
/// Why:
/// only the small parts at the end are merged;
/// returning the first index of that run lets the writer keep every earlier part shared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trailingSmallStart(parts: Part[], setSize: number): number {
///   let start = parts.length;
///   while (start > 0 && parts[start - 1].trackCount < setSize) start -= 1;
///   return start;
/// }
/// ```
fn trailing_small_start(
    parts: &[Arc<Part>],
    set_size: usize,
) -> usize {
    // Walk back over the parts at the end that hold fewer tracks than the set size.
    let mut start: usize = parts.len();
    while start > 0 {
        // Read the preceding part's track count, which is one fewer than the current start.
        let part: &Part = &parts[start - 1];
        if part.storage.track_count() >= set_size {
            break;
        }
        start -= 1;
    }
    return start;
}

/// What:
/// `append_next_merging` builds the snapshot after appending `batch` to `read`,
/// merging the trailing small parts when they and the batch reach `merge_set_size`,
/// or adding one part through the never-merge rule otherwise.
/// Why:
/// an append publishes in one compare-and-swap either way,
/// and a merge keeps the earlier parts and the answer map of the append
/// without ranking any track again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appendNextMerging(read: IndexSnapshot, expectedGeneration: number, expectedTracks: number, mergeSetSize: number | undefined, batch: PreparedBatch): IndexSnapshot | undefined {
///   if (read.generation !== expectedGeneration || read.trackCount !== expectedTracks) return undefined;
///   if (mergeSetSize !== undefined && batch.count < mergeSetSize) {
///     const tail = trailingSmallStart(read.parts, mergeSetSize);
///     if (tail < read.parts.length && read.trackCount - read.parts[tail].start + batch.count >= mergeSetSize) {
///       const merged = mergedPart(read.parts.slice(tail), batch, read.parts[tail].start);
///       return snapshotWithMergedTail(read, tail, merged, batch.count);
///     }
///   }
///   return appendNext(read, expectedGeneration, expectedTracks, batch);
/// }
/// ```
pub(crate) fn append_next_merging(
    read: &IndexSnapshot,
    expected_generation: u64,
    expected_tracks: usize,
    merge_set_size: Option<usize>,
    batch: PreparedBatch,
) -> Option<IndexSnapshot> {
    // Refuse a stale library number or another track count before building anything.
    if read.generation != expected_generation || read.track_count != expected_tracks {
        // `None` is the absent variant of `Option`.
        return None;
    }
    // A write with no merge set size keeps the never-merge rule.
    let Some(set_size) = merge_set_size else {
        // Return the snapshot the never-merge append builds.
        return append_next(read, expected_generation, expected_tracks, batch);
    };
    // Measure the appended batch before deciding whether it joins the trailing small parts.
    let batch_tracks: usize = batch.nlen.len();
    if batch_tracks >= set_size {
        // Return the never-merge snapshot because the batch itself is already a full part.
        return append_next(read, expected_generation, expected_tracks, batch);
    }
    // Find the trailing run of parts smaller than the set size.
    let tail_start: usize = trailing_small_start(&read.parts, set_size);
    if tail_start == read.parts.len() {
        // Return the never-merge snapshot because no trailing small part waits to merge.
        return append_next(read, expected_generation, expected_tracks, batch);
    }
    // Sum the trailing small parts by subtracting where their first part starts from the library count.
    let tail_start_position: usize = read.parts[tail_start].start;
    let tail_tracks: usize = read.track_count - tail_start_position;
    if tail_tracks.saturating_add(batch_tracks) < set_size {
        // Return the never-merge snapshot because the trailing small parts stay below the set size.
        return append_next(read, expected_generation, expected_tracks, batch);
    }
    // Build one merged part from the trailing small parts and the batch at their first library position.
    let merged: Arc<Part> = Arc::new(merged_part(
        &read.parts[tail_start..],
        Some(batch),
        tail_start_position,
    ));
    // Build the next snapshot that keeps every earlier part and folds the merged part's folder records.
    let mut next: IndexSnapshot =
        snapshot_with_merged_tail(read, tail_start, Arc::clone(&merged), batch_tracks);
    // Attach the appended tracks' answers to the map the old snapshot held, without rebuilding any answer.
    next.answers =
        answers_after_appended_tracks(&next, &read.answers, &merged, read.track_count);
    // Return the immutable merged snapshot.
    return Some(next);
}

/// What:
/// `merged_part` builds one immutable part holding `parts` in order followed by `batch`,
/// whose first track sits at library position `start`.
/// Why:
/// the merged part keeps every library position and track order,
/// and every buffer is allocated at the exact bytes, entries and members it will hold,
/// so a merge reserves no capacity it does not fill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergedPart(parts: Part[], batch: PreparedBatch | undefined, start: number): Part {
///   const paths = TextArena.withCapacity(totalTracks, totalPathBytes);
///   const norm = TextArena.withCapacity(totalTracks, totalNormBytes);
///   const byFirst = mapBuckets(firstCounts);
///   const byPair = mapBuckets(pairCounts);
///   /* copy every source arena, bucket entry and folder record in library order */
///   return new Part(start, { paths, shared: { norm, nlen, byFirst, byPair }, folders, ... });
/// }
/// ```
pub(crate) fn merged_part(
    parts: &[Arc<Part>],
    batch: Option<PreparedBatch>,
    start: usize,
) -> Part {
    // Count the old parts' tracks and the batch's tracks before sizing every buffer.
    let mut old_tracks: usize = 0;
    for part in parts {
        old_tracks += part.storage.track_count();
    }
    let batch_tracks: usize = batch.as_ref().map_or(0, |prepared| return prepared.nlen.len());
    let total_tracks: usize = old_tracks + batch_tracks;
    // Sum the source path and title arenas' text bytes so each merged arena is sized exactly.
    let mut path_bytes: usize = 0;
    let mut norm_bytes: usize = 0;
    for part in parts {
        path_bytes += part.storage.paths.byte_len();
        norm_bytes += part.storage.shared.norm.byte_len();
    }
    if let Some(prepared) = &batch {
        path_bytes += prepared.paths.byte_len();
        norm_bytes += prepared.norm.byte_len();
    }
    // Allocate merged path and title arenas, the length vector, and start filling them in library order.
    let mut paths: TextArena = TextArena::with_capacity(total_tracks, path_bytes);
    let mut norm: TextArena = TextArena::with_capacity(total_tracks, norm_bytes);
    let mut nlen: Vec<u32> = Vec::with_capacity(total_tracks);
    for part in parts {
        paths.append(&part.storage.paths);
        norm.append(&part.storage.shared.norm);
        nlen.extend_from_slice(&part.storage.shared.nlen);
    }
    if let Some(prepared) = &batch {
        paths.append(&prepared.paths);
        norm.append(&prepared.norm);
        nlen.extend_from_slice(&prepared.nlen);
    }
    // Count each first-character bucket's total members before allocating any bucket vector.
    let mut first_counts: HashMap<char, usize> = HashMap::new();
    for part in parts {
        for (character, bucket) in &part.storage.shared.by_first {
            *first_counts.entry(*character).or_insert(0) += bucket.len();
        }
    }
    if let Some(prepared) = &batch {
        for (character, _local) in &prepared.by_first {
            *first_counts.entry(*character).or_insert(0) += 1;
        }
    }
    // Allocate one exactly sized vector per first-character bucket.
    let mut by_first: HashMap<char, Vec<u32>> = HashMap::with_capacity(first_counts.len());
    for (character, count) in first_counts {
        by_first.insert(character, Vec::with_capacity(count));
    }
    // Count each two-character bucket's total members before allocating any bucket vector.
    let mut pair_counts: HashMap<(char, char), usize> = HashMap::new();
    for part in parts {
        for (pair, bucket) in &part.storage.shared.by_pair {
            *pair_counts.entry(*pair).or_insert(0) += bucket.len();
        }
    }
    if let Some(prepared) = &batch {
        for (pair, _local) in &prepared.by_pair {
            *pair_counts.entry(*pair).or_insert(0) += 1;
        }
    }
    // Allocate one exactly sized vector per two-character bucket.
    let mut by_pair: HashMap<(char, char), Vec<u32>> = HashMap::with_capacity(pair_counts.len());
    for (pair, count) in pair_counts {
        by_pair.insert(pair, Vec::with_capacity(count));
    }
    // Fill every bucket in library order by shifting each source part's local track numbers by its offset.
    let mut offset: u32 = 0;
    for part in parts {
        for (character, bucket) in &part.storage.shared.by_first {
            let target: &mut Vec<u32> = by_first
                .get_mut(character)
                .expect("every first character was counted before its bucket was made");
            for member in bucket {
                target.push(*member + offset);
            }
        }
        for (pair, bucket) in &part.storage.shared.by_pair {
            let target: &mut Vec<u32> = by_pair
                .get_mut(pair)
                .expect("every character pair was counted before its bucket was made");
            for member in bucket {
                target.push(*member + offset);
            }
        }
        offset += u32::try_from(part.storage.track_count())
            .expect("a library holds under four billion tracks");
    }
    if let Some(prepared) = &batch {
        for (character, local) in &prepared.by_first {
            let target: &mut Vec<u32> = by_first
                .get_mut(character)
                .expect("every appended first character was counted before its bucket was made");
            target.push(*local + offset);
        }
        for (pair, local) in &prepared.by_pair {
            let target: &mut Vec<u32> = by_pair
                .get_mut(pair)
                .expect("every appended character pair was counted before its bucket was made");
            target.push(*local + offset);
        }
    }
    // Count the distinct folder names so the merged folder vector is sized exactly.
    let mut folder_names: HashSet<&str> = HashSet::new();
    for part in parts {
        for record in &part.storage.folders {
            folder_names.insert(record.name.as_str());
        }
    }
    if let Some(prepared) = &batch {
        for sighting in &prepared.folders {
            folder_names.insert(sighting.name.as_str());
        }
    }
    let folder_count: usize = folder_names.len();
    drop(folder_names);
    // Fold the source folder tables in library order, keeping first-seen order and combining flags.
    let mut folders: Vec<FolderRecord> = Vec::with_capacity(folder_count);
    let mut folder_slots: HashMap<String, usize> = HashMap::with_capacity(folder_count);
    for part in parts {
        for record in &part.storage.folders {
            match folder_slots.get(&record.name) {
                // An existing folder only gains this source part's nested-or-prefixed flag.
                Some(slot) => folders[*slot].nested_or_prefixed |= record.nested_or_prefixed,
                None => {
                    // A folder first seen here keeps its record and takes the next slot.
                    folder_slots.insert(record.name.clone(), folders.len());
                    folders.push(record.clone());
                }
            }
        }
    }
    if let Some(prepared) = &batch {
        for sighting in &prepared.folders {
            match folder_slots.get(&sighting.name) {
                // An existing folder only gains the batch's nested-or-prefixed flag.
                Some(slot) => folders[*slot].nested_or_prefixed |= sighting.nested_or_prefixed,
                None => {
                    // A folder first seen in the batch keeps its built record and takes the next slot.
                    folder_slots.insert(sighting.name.clone(), folders.len());
                    folders.push(folder_record(
                        sighting.name.clone(),
                        sighting.nested_or_prefixed,
                    ));
                }
            }
        }
    }
    // Combine the root-level flags across every source part and the batch.
    let mut has_root_track: bool = false;
    let mut root_prefixed: bool = false;
    for part in parts {
        has_root_track |= part.storage.has_root_track;
        root_prefixed |= part.storage.root_prefixed;
    }
    if let Some(prepared) = &batch {
        has_root_track |= prepared.has_root_track;
        root_prefixed |= prepared.root_prefixed;
    }
    // Return the merged immutable part at the supplied library start position.
    return Part {
        start,
        storage: PartStorage {
            paths,
            shared: Arc::new(SharedPartStorage {
                norm,
                nlen,
                by_first,
                by_pair,
            }),
            folders,
            folder_slots,
            has_root_track,
            root_prefixed,
        },
    };
}

/// What:
/// `snapshot_with_merged_tail` builds the snapshot after replacing the parts from `keep_parts` onward with `merged`,
/// adding `added_tracks` tracks to the snapshot's count.
/// Why:
/// the merged part holds the same tracks in the same order as the small parts it replaces plus the appended batch,
/// so the snapshot folds the merged part's folder records, carries the old folder table and flags,
/// and leaves the appended tracks' answers to the append's answer rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function snapshotWithMergedTail(read: IndexSnapshot, keepParts: number, merged: Part, addedTracks: number): IndexSnapshot {
///   const parts = [...read.parts.slice(0, keepParts), merged];
///   const folders = [...read.folders]; const folderSlots = new Map(read.folderSlots);
///   /* fold merged.folders into folders */
///   return { generation: read.generation, trackCount: read.trackCount + addedTracks, parts, folders, folderSlots,
///            hasRootTrack: read.hasRootTrack || merged.hasRootTrack, rootPrefixed: read.rootPrefixed || merged.rootPrefixed,
///            answers: new Map() };
/// }
/// ```
fn snapshot_with_merged_tail(
    read: &IndexSnapshot,
    keep_parts: usize,
    merged: Arc<Part>,
    added_tracks: usize,
) -> IndexSnapshot {
    // Copy the short earlier part list and push the one part that replaces the trailing small parts.
    let mut parts: Vec<Arc<Part>> = Vec::with_capacity(keep_parts + 1);
    parts.extend(read.parts[..keep_parts].iter().cloned());
    parts.push(merged);
    // Copy the merged folder table and fold the merged part's folder records into it.
    let mut folders: Vec<FolderRecord> = read.folders.clone();
    let mut folder_slots: HashMap<String, usize> = read.folder_slots.clone();
    let merged_part_ref: &Part = &parts[keep_parts];
    for record in &merged_part_ref.storage.folders {
        match folder_slots.get(&record.name) {
            // An existing folder only gains the merged part's nested-or-prefixed flag.
            Some(slot) => folders[*slot].nested_or_prefixed |= record.nested_or_prefixed,
            None => {
                // A folder new in the appended batch keeps its record and takes the next slot.
                folder_slots.insert(record.name.clone(), folders.len());
                folders.push(record.clone());
            }
        }
    }
    // Carry the track count and root-level flags forward from the old snapshot and the merged part.
    let track_count: usize = read.track_count + added_tracks;
    let has_root_track: bool = read.has_root_track || merged_part_ref.storage.has_root_track;
    let root_prefixed: bool = read.root_prefixed || merged_part_ref.storage.root_prefixed;
    // Return the immutable snapshot before the append's answers are attached.
    return IndexSnapshot {
        generation: read.generation,
        track_count,
        parts,
        folders,
        folder_slots,
        has_root_track,
        root_prefixed,
        answers: AnswerMap::new(),
    };
}

/// What:
/// `merged_buffers_are_exact` reports whether every merged text arena, length vector and bucket vector
/// holds exactly what it stores.
/// Why:
/// the round's requirement says merged buffers are of exact size,
/// and a test checks this property on the parts a merge publishes.
#[cfg(test)]
impl PartStorage {
    /// Reports whether every buffer and bucket of this merged part has no spare capacity.
    pub(crate) fn merged_buffers_are_exact(&self) -> bool {
        // Check both text arenas, the title length vector and every bucket vector for exact capacity.
        if !self.paths.buffers_are_exact() || !self.shared.norm.buffers_are_exact() {
            return false;
        }
        if self.shared.nlen.capacity() != self.shared.nlen.len() {
            return false;
        }
        for bucket in self.shared.by_first.values() {
            if bucket.capacity() != bucket.len() {
                return false;
            }
        }
        for bucket in self.shared.by_pair.values() {
            if bucket.capacity() != bucket.len() {
                return false;
            }
        }
        // The folder record vector is sized to its distinct folder count as well.
        return self.folders.capacity() == self.folders.len();
    }
}

/// What:
/// `mod tests;` pulls in the tail-merge boundary, equality, writer and concurrency tests from its sidecar file.
/// Why:
/// the tests live in a sidecar file so this module stays under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // unit tests are in search_index_parts_merging_tests.rs
/// ```
#[cfg(test)]
#[path = "search_index_parts_merging_tests.rs"]
mod tests;

/// What:
/// `mod measurement_tests;` pulls in the ignored scale measurement from its sidecar file.
/// Why:
/// the measurement stays out of the normal test compilation and under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // measurement is in search_index_parts_merging_measurement_tests.rs
/// ```
#[cfg(test)]
#[path = "search_index_parts_merging_measurement_tests.rs"]
mod measurement_tests;
