//! Tests for merging trailing small parts in the parts-backed Search index.
//!
//! What:
//! these tests check the merge boundary across append sizes,
//! equality with the whole index and oracle after every append,
//! the carried answer map,
//! every writer over merged parts,
//! searches from other threads while merges run and a race of two writers where one publishes.
//! Why:
//! the owner chose tail merging on 2026-12-20,
//! so every append must keep order,
//! positions,
//! titles,
//! paths,
//! answers and folders unchanged
//! and a losing write must leave nothing behind.

/// Imports the shared reference that lets tests hold a snapshot beside the index.
use std::sync::Arc;
/// Imports the barrier that starts concurrent readers and writers together.
use std::sync::Barrier;
/// Imports the atomic flag that tells concurrent readers a merged snapshot was observed.
use std::sync::atomic::AtomicBool;
/// Imports the atomic counter that shows readers searched while the writer ran.
use std::sync::atomic::AtomicUsize;
/// Imports the atomic ordering that publishes the flag and counter between threads.
use std::sync::atomic::Ordering;
/// Imports the thread scope that spawns the concurrent reader and writer threads.
use std::thread;
/// Imports the length and the point of time the writer's wait for the readers ends by.
use std::time::{
    Duration,
    Instant,
};

/// Imports the merging module's append rule and merge set size.
use super::*;
/// Imports the whole-index type that every parts result must equal.
use crate::search_index::SearchIndex;
/// Imports the batch builder that turns generated names into an appendable batch.
use crate::search_index_batch::prepare_batch;
/// Imports the parts index type whose merged snapshots the tests inspect.
use crate::search_index_parts::SearchIndexParts;
/// Imports the key answer recomputation that checks the carried map made afresh.
use crate::search_index_parts_answers::answers_for_parts;
/// Imports the search state that every query returns.
use crate::search_results::SearchState;
/// Imports the oracle that checks every result against the replaced matcher.
use crate::search_results::oracle::oracle_search_library;
/// Imports the track value that the oracle expects.
use crate::track::Track;
/// Imports the kept project files of the generated names' moves.
use crate::track_entries::file_name_of;

/// How long a writer waits for the readers to see what the test asks for,
/// before the test says what they did not see.
const READERS_TURN: Duration = Duration::from_secs(20);

/// What:
/// `merged_buffers_are_exact` reports whether every merged text arena,
/// length vector and bucket vector holds exactly what it stores.
/// Why:
/// the round requires merged buffers of exact size,
/// and the tests check this property on the parts a merge publishes.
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
/// `merging_names` generates varied display paths covering folders,
/// accents,
/// kana,
/// root tracks and Unfiled rules.
/// Why:
/// every merge boundary must keep the same folders and search answers as one whole index,
/// and no test may open or list a real music library.
fn merging_names(count: usize) -> Vec<String> {
    // Folder names cover Latin, accented, kana and the Unfiled rule.
    const FOLDERS: &[&str] = &[
        "Camellia",
        "Café",
        "藍月",
        "Kaleidoscope",
        "Kalimba",
        "Mötley",
        "Zed",
    ];
    // Titles cover one-, two- and more-character matches, accents and equal lengths.
    const TITLES: &[&str] = &[
        "Kalimba Song",
        "Kalorama",
        "Kale",
        "カラス",
        "kalamata",
        "Kal",
        "Camera",
        "Live at Kal",
        "Quiet Rain",
        "Éclat",
    ];
    // Build one unique display path per position from the fixed lists.
    let mut names: Vec<String> = Vec::with_capacity(count);
    for position in 0..count {
        // Every so often add the root-level track that lists the root group as a folder.
        if position % 17 == 0 && position > 0 {
            names.push("Unfiled/".to_string());
            continue;
        }
        // Pick a folder and title for this generated track.
        let folder: &str = FOLDERS[position % FOLDERS.len()];
        let album: usize = (position / 7) % 12;
        let title: &str = TITLES[(position / 5) % TITLES.len()];
        // Keep a loose root track and a dot-prefixed Unfiled folder for part of the library.
        if position % 13 == 0 {
            names.push(format!("Root {position:07} {title}.flac"));
        } else if folder == "Café" && position % 2 == 0 {
            names.push(format!(
                "./Unfiled {position:07}/Album {album:02}/{title}.flac"
            ));
        } else if folder == "藍月" && position % 2 == 0 {
            names.push(format!("./Unfiled/Dot {position:07} {title}.flac"));
        } else if folder == "Kaleidoscope" && position % 3 == 0 {
            names.push(format!("Unfiled/Real {position:07} {title}.flac"));
        } else {
            names.push(format!(
                "{folder}/Album {album:02}/{position:07} {title}.flac"
            ));
        }
    }
    return names;
}

/// What:
/// `tracks_of` gives each generated name a deterministic track URI for the oracle.
/// Why:
/// the oracle searches `Track` values while the index stores display paths.
fn tracks_of(names: &[String]) -> Vec<Track> {
    return names
        .iter()
        .enumerate()
        .map(|(position, name)| {
            return Track {
                uri: format!("u{position}"),
                display_path: name.clone(),
            };
        })
        .collect();
}

/// What:
/// `whole_index_of` builds one whole index holding every name in one batch.
/// Why:
/// every merged snapshot must answer exactly as one whole index of its tracks.
fn whole_index_of(names: &[String]) -> SearchIndex {
    let mut whole: SearchIndex = SearchIndex::new(1);
    if !names.is_empty() {
        whole.append(prepare_batch(names));
    }
    return whole;
}

/// What:
/// `assert_parts_equal` compares one query across parts,
/// the whole index and the oracle.
/// Why:
/// every equality check must hold against both references at once.
fn assert_parts_equal(
    parts: &SearchIndexParts,
    whole: &SearchIndex,
    tracks: &[Track],
    query: &str,
    context: &str,
) {
    let expected_whole: SearchState = whole.search(query);
    let expected_oracle: SearchState = oracle_search_library(query, tracks, true);
    let actual: SearchState = parts.search(query);
    assert_eq!(
        actual, expected_whole,
        "{context}: parts differ from the whole index for {query:?}"
    );
    assert_eq!(
        actual, expected_oracle,
        "{context}: parts differ from the oracle for {query:?}"
    );
}

/// What:
/// The queries every merge test compares.
/// Why:
/// they cover one character,
/// two and three characters,
/// folders,
/// accents,
/// kana,
/// a miss and a blank query.
const MERGE_QUERIES: &[&str] = &[
    "k",
    "ka",
    "kal",
    "kalimba",
    "kaleidoscope",
    "camellia",
    "café",
    "unfiled",
    "album 03",
    "Live",
    "カラス",
    "éclat",
    "qzxjvk",
    "  ",
    "",
];

/// What:
/// `part_lengths` reads every part's track count in library order.
/// Why:
/// the merge rule is checked by comparing the exact part list with an independent simulation.
fn part_lengths(snapshot: &IndexSnapshot) -> Vec<usize> {
    return snapshot
        .parts
        .iter()
        .map(|part| return part.storage.track_count())
        .collect();
}

/// What:
/// `simulated_part_lengths` applies the tail-merge rule to batch sizes without building any part.
/// Why:
/// the test must compare the production part list with an independent model of the chosen rule.
fn simulated_part_lengths(
    batch_sizes: &[usize],
    set_size: usize,
) -> Vec<usize> {
    // Start with no parts and push the size of each appended batch.
    let mut lengths: Vec<usize> = Vec::new();
    for &batch in batch_sizes {
        lengths.push(batch);
        if batch >= set_size {
            continue;
        }
        // Find the trailing run of parts smaller than the set size.
        let mut start: usize = lengths.len();
        while start > 0 && lengths[start - 1] < set_size {
            start -= 1;
        }
        // Merge that trailing run into one part when its sum reaches the set size.
        let tail: usize = lengths[start..].iter().sum();
        if tail >= set_size {
            lengths.truncate(start);
            lengths.push(tail);
        }
    }
    return lengths;
}

/// What:
/// `assert_part_layout` checks part starts,
/// contiguity,
/// exact merged buffers and the folder table.
/// Why:
/// a merged part must start at its first track's library position and leave no gap or extra capacity.
fn assert_part_layout(
    snapshot: &IndexSnapshot,
    set_size: usize,
    context: &str,
) {
    // Walk the parts in order and check each starts where the previous one ended.
    let mut expected_start: usize = 0;
    for part in &snapshot.parts {
        assert_eq!(
            part.start, expected_start,
            "{context}: part starts at its contiguous library position"
        );
        let count: usize = part.storage.track_count();
        expected_start += count;
    }
    assert_eq!(
        expected_start, snapshot.track_count,
        "{context}: the parts cover every track exactly once"
    );
    // The trailing run of parts smaller than the set size must stay below the set size after any append.
    let tail_start: usize = trailing_small_start(&snapshot.parts, set_size);
    let tail_tracks: usize = snapshot.track_count
        - snapshot
            .parts
            .get(tail_start)
            .map_or(snapshot.track_count, |part| return part.start);
    assert!(
        tail_tracks < set_size,
        "{context}: the trailing small parts add up to fewer names than the set size"
    );
    // The merged folder table must equal a fresh fold of the snapshot's parts.
    let rebuilt: IndexSnapshot = IndexSnapshot::from_parts_base(1, snapshot.parts.clone());
    let actual_folders: Vec<(&str, u32, bool)> = snapshot
        .folders
        .iter()
        .map(|record| return (record.name.as_str(), record.nlen, record.nested_or_prefixed))
        .collect();
    let rebuilt_folders: Vec<(&str, u32, bool)> = rebuilt
        .folders
        .iter()
        .map(|record| return (record.name.as_str(), record.nlen, record.nested_or_prefixed))
        .collect();
    assert_eq!(
        actual_folders, rebuilt_folders,
        "{context}: the merged folder table equals a fresh fold of the parts"
    );
    assert_eq!(
        snapshot.folder_slots, rebuilt.folder_slots,
        "{context}: the folder slot map equals a fresh fold of the parts"
    );
}

/// What:
/// `assert_answers_match_parts` checks the snapshot's carried answers equal a fresh recomputation.
/// Why:
/// a merge must carry the map over and still match one made afresh from the merged parts.
fn assert_answers_match_parts(
    parts: &SearchIndexParts,
    context: &str,
) {
    let snapshot: Arc<IndexSnapshot> = Arc::clone(&*parts.snapshot.load());
    let recomputed = answers_for_parts(&snapshot);
    assert_eq!(
        snapshot.answers, recomputed,
        "{context}: the carried answer map equals one made afresh from the merged parts"
    );
}

/// What:
/// `merging_matches_the_whole_index_and_oracle_for_every_append_size` appends generated names in every batch size
/// from one name to more than the set size,
/// checking the exact merge rule,
/// layout,
/// folders,
/// answers and equality after each append.
/// Why:
/// the rule must hold for tiny and oversized batches and at every crossing of the set size.
#[test]
fn merging_matches_the_whole_index_and_oracle_for_every_append_size() {
    // Each set size gets names long enough to merge several times; the largest batch size exceeds it.
    let cases: [(usize, usize); 3] = [(2, 12), (8, 30), (16, 45)];
    for (set_size, name_count) in cases {
        let names: Vec<String> = merging_names(name_count);
        let largest_batch: usize = set_size + 2;
        for batch_size in 1..=largest_batch {
            let parts: SearchIndexParts =
                SearchIndexParts::new_with_merge_set_size(1, Some(set_size));
            let mut whole: SearchIndex = SearchIndex::new(1);
            let mut batch_sizes: Vec<usize> = Vec::new();
            let mut position: usize = 0;
            while position < names.len() {
                let end: usize = (position + batch_size).min(names.len());
                let batch_len: usize = end - position;
                let accepted: bool =
                    parts.append(1, position, prepare_batch(&names[position..end]));
                assert!(
                    accepted,
                    "set {set_size} batch {batch_size}: the append at {position} is accepted"
                );
                whole.append(prepare_batch(&names[position..end]));
                batch_sizes.push(batch_len);
                position = end;
                let context: String = format!("set {set_size} batch {batch_size} at {position}");
                let snapshot: Arc<IndexSnapshot> = Arc::clone(&*parts.snapshot.load());
                let expected_lengths: Vec<usize> = simulated_part_lengths(&batch_sizes, set_size);
                assert_eq!(
                    part_lengths(&snapshot),
                    expected_lengths,
                    "{context}: the part list follows the tail-merge rule"
                );
                // A step whose part count did not grow by one merged its trailing small parts.
                if batch_sizes.len() > 1
                    && expected_lengths.len() < batch_sizes.len()
                    && batch_size < set_size
                {
                    let last: &Part = snapshot
                        .parts
                        .last()
                        .expect("a merged snapshot has a last part");
                    if last.storage.track_count() >= set_size {
                        assert!(
                            last.storage.merged_buffers_are_exact(),
                            "{context}: the latest merged part holds exact-size buffers"
                        );
                    }
                }
                assert_eq!(
                    parts.matching_paths_generation(&names[..position]),
                    Some(1),
                    "{context}: the merged parts keep every path at its library position"
                );
                assert_part_layout(&snapshot, set_size, &context);
                assert_answers_match_parts(&parts, &context);
                let tracks: Vec<Track> = tracks_of(&names[..position]);
                for query in MERGE_QUERIES {
                    assert_parts_equal(&parts, &whole, &tracks, query, &context);
                }
            }
        }
    }
}

/// What:
/// `default_new_index_merges_trailing_small_parts_at_the_chosen_set_size` proves every index made through `new`
/// turns tail merging on with `MERGE_SET_SIZE` names.
/// Why:
/// the owner's rule applies to every index the apps make,
/// not only to one built with a test constructor.
#[test]
fn default_new_index_merges_trailing_small_parts_at_the_chosen_set_size() {
    let names: Vec<String> = merging_names(MERGE_SET_SIZE);
    let parts: SearchIndexParts = SearchIndexParts::new(1);
    // Append one hundred-name batches until the trailing run reaches the chosen set size.
    let batch: usize = 100;
    let mut position: usize = 0;
    while position + batch < MERGE_SET_SIZE {
        let end: usize = position + batch;
        assert!(
            parts.append(1, position, prepare_batch(&names[position..end])),
            "the default index accepts the append at {position}"
        );
        position = end;
        let snapshot: Arc<IndexSnapshot> = Arc::clone(&*parts.snapshot.load());
        assert_eq!(
            snapshot.parts.len(),
            position / batch,
            "the default index keeps every small part below the set size unmerged"
        );
    }
    let end: usize = MERGE_SET_SIZE;
    assert!(
        parts.append(1, position, prepare_batch(&names[position..end])),
        "the crossing append on the default index is accepted"
    );
    let snapshot: Arc<IndexSnapshot> = Arc::clone(&*parts.snapshot.load());
    assert_eq!(
        snapshot.parts.len(),
        1,
        "the default index merges every trailing small part at the chosen set size"
    );
    let last: &Part = &snapshot.parts[0];
    assert_eq!(
        last.storage.track_count(),
        MERGE_SET_SIZE,
        "the merged part holds exactly the chosen set size of tracks"
    );
    assert!(
        last.storage.merged_buffers_are_exact(),
        "the merged part of the default index holds exact-size buffers"
    );
    assert_answers_match_parts(&parts, "after the default index merged at its set size");
}

/// What:
/// `merge_carries_the_answer_map_without_making_it_again` triggers a merge and checks the map equals a fresh one
/// while untouched answer entries keep their shared references.
/// Why:
/// the owner requires a merge to carry the answer map over and a test to show it equals one made afresh.
#[test]
fn merge_carries_the_answer_map_without_making_it_again() {
    let set_size: usize = 8;
    let parts: SearchIndexParts = SearchIndexParts::new_with_merge_set_size(1, Some(set_size));
    let old_names: Vec<String> = vec![
        "Zed/zebra one.flac".to_string(),
        "Zed/zebra two.flac".to_string(),
        "Zed/zebra three.flac".to_string(),
    ];
    assert!(
        parts.append(1, 0, prepare_batch(&old_names)),
        "the base small part appends"
    );
    let old_snapshot: Arc<IndexSnapshot> = Arc::clone(&*parts.snapshot.load());
    // Append two more small batches below the set size so the single trailing run waits below the threshold.
    let middle_names: Vec<String> = vec![
        "Kalimba/middle four.flac".to_string(),
        "Camera/camellia five.flac".to_string(),
    ];
    assert!(
        parts.append(1, old_names.len(), prepare_batch(&middle_names)),
        "the second small part appends"
    );
    let before_merge_snapshot: Arc<IndexSnapshot> = Arc::clone(&*parts.snapshot.load());
    assert_eq!(
        before_merge_snapshot.parts.len(),
        2,
        "the trailing small parts have not merged before they reach the set size"
    );
    // The old z answer is untouched by the appended batch and must be carried by reference.
    let old_z = before_merge_snapshot
        .character_answer('z')
        .expect("the library has a z answer before the merge");
    let old_z_arc: Arc<crate::search_index_parts_answers::CharacterAnswer> = Arc::clone(
        before_merge_snapshot
            .answers
            .get(&'z')
            .expect("the map holds the z entry"),
    );
    assert_eq!(
        old_z.matched, 3,
        "the base library has three z tracks before the merge"
    );
    // Append a batch that crosses the set size and therefore merges every trailing small part.
    let last_names: Vec<String> = vec![
        "Kalimba/last six.flac".to_string(),
        "Kalimba/last seven.flac".to_string(),
        "Kalimba/last eight.flac".to_string(),
        "Kalimba/last nine.flac".to_string(),
    ];
    assert!(
        parts.append(
            1,
            old_names.len() + middle_names.len(),
            prepare_batch(&last_names)
        ),
        "the crossing append is accepted"
    );
    let merged_snapshot: Arc<IndexSnapshot> = Arc::clone(&*parts.snapshot.load());
    assert_eq!(
        merged_snapshot.parts.len(),
        1,
        "the crossing append merges every trailing small part into one"
    );
    let merged_part: &Part = &merged_snapshot.parts[0];
    assert_eq!(
        merged_part.storage.track_count(),
        9,
        "the merged part holds every appended track"
    );
    assert!(
        merged_part.storage.merged_buffers_are_exact(),
        "the merged part holds exact-size buffers"
    );
    // The carried map must equal a map built afresh from the merged snapshot's parts.
    let fresh = answers_for_parts(&merged_snapshot);
    assert_eq!(
        merged_snapshot.answers, fresh,
        "the carried map equals one made afresh from the merged parts"
    );
    // The untouched z entry keeps the exact shared answer reference from before the merge.
    let merged_z_arc: Arc<crate::search_index_parts_answers::CharacterAnswer> = Arc::clone(
        merged_snapshot
            .answers
            .get(&'z')
            .expect("the map still holds the z entry"),
    );
    assert!(
        Arc::ptr_eq(&old_z_arc, &merged_z_arc),
        "the merge carries the untouched z answer instead of making it again"
    );
    assert_eq!(
        merged_z_arc.matched, old_z.matched,
        "the untouched z match count is unchanged"
    );
    // The whole-index and oracle equality also covers the merged library's searches.
    let mut all_names: Vec<String> = old_names;
    all_names.extend(middle_names);
    all_names.extend(last_names);
    let whole: SearchIndex = whole_index_of(&all_names);
    let tracks: Vec<Track> = tracks_of(&all_names);
    for query in ["k", "ka", "z", "kam", "qzxjvk"] {
        assert_parts_equal(&parts, &whole, &tracks, query, "after the carrying merge");
    }
    drop(old_snapshot);
}

/// What:
/// `every_writer_works_over_merged_parts` exercises `replace_paths`,
/// `replace_library_from_parts`,
/// `replace_library` and `clear` on an index whose parts have merged.
/// Why:
/// merged parts are the normal shape a large library holds,
/// so every replacement writer must keep equality,
/// carry answers and let a path swap share the merged part's titles and buckets.
#[test]
fn every_writer_works_over_merged_parts() {
    let set_size: usize = 8;
    let names: Vec<String> = merging_names(34);
    let parts: SearchIndexParts = SearchIndexParts::new_with_merge_set_size(1, Some(set_size));
    let mut position: usize = 0;
    while position < names.len() {
        let end: usize = (position + 3).min(names.len());
        assert!(
            parts.append(1, position, prepare_batch(&names[position..end])),
            "the merged base library accepts the append at {position}"
        );
        position = end;
    }
    let merged_snapshot: Arc<IndexSnapshot> = Arc::clone(&*parts.snapshot.load());
    assert!(
        part_lengths(&merged_snapshot)
            .iter()
            .any(|&count| return count >= set_size),
        "the base library holds at least one merged part"
    );
    for part in &merged_snapshot.parts {
        if part.storage.track_count() >= set_size {
            assert!(
                part.storage.merged_buffers_are_exact(),
                "every merged part of the base library holds exact-size buffers"
            );
        }
    }
    assert_part_layout(&merged_snapshot, set_size, "before the writers");
    let old_lengths: Vec<usize> = part_lengths(&merged_snapshot);
    let old_starts: Vec<usize> = merged_snapshot
        .parts
        .iter()
        .map(|part| return part.start)
        .collect();
    let old_shared: Vec<Arc<SharedPartStorage>> = merged_snapshot
        .parts
        .iter()
        .map(|part| return Arc::clone(&part.storage.shared))
        .collect();
    // A path swap keeps every merged part's track range and shares its titles and buckets.
    let moved: Vec<String> = names
        .iter()
        .enumerate()
        .map(|(index, name)| {
            let file: &str = file_name_of(name);
            return match index % 4 {
                0 => format!("Moved00/{file}"),
                1 => format!("Moved01/Album/{file}"),
                2 => format!("Unfiled/{file}"),
                _ => format!("Moved03/{file}"),
            };
        })
        .collect();
    assert!(
        parts.replace_paths(1, &moved),
        "the path swap over merged parts publishes"
    );
    let swapped_snapshot: Arc<IndexSnapshot> = Arc::clone(&*parts.snapshot.load());
    assert_eq!(
        part_lengths(&swapped_snapshot),
        old_lengths,
        "the path swap keeps every part's length"
    );
    let swapped_starts: Vec<usize> = swapped_snapshot
        .parts
        .iter()
        .map(|part| return part.start)
        .collect();
    assert_eq!(
        swapped_starts, old_starts,
        "the path swap keeps every part's start position"
    );
    for (index, part) in swapped_snapshot.parts.iter().enumerate() {
        assert!(
            Arc::ptr_eq(&old_shared[index], &part.storage.shared),
            "the path swap shares part {index}'s titles and buckets with the merged part it replaces"
        );
    }
    assert_answers_match_parts(&parts, "after replace_paths over merged parts");
    let moved_whole: SearchIndex = whole_index_of(&moved);
    let moved_tracks: Vec<Track> = tracks_of(&moved);
    for query in ["k", "kal", "moved00", "unfiled", "qzxjvk"] {
        assert_parts_equal(
            &parts,
            &moved_whole,
            &moved_tracks,
            query,
            "after replace_paths",
        );
    }
    // A side-built library that also merged installs by sharing its merged parts and carrying its answers.
    let installed_names: Vec<String> = merging_names(31)
        .iter()
        .enumerate()
        .map(|(index, name)| return format!("Installed{:02}/{name}", index % 5))
        .collect();
    let built: SearchIndexParts = SearchIndexParts::new_with_merge_set_size(3, Some(set_size));
    let mut built_position: usize = 0;
    for chunk in installed_names.chunks(5) {
        assert!(
            built.append(3, built_position, prepare_batch(chunk)),
            "the side-built library appends at {built_position}"
        );
        built_position += chunk.len();
    }
    let built_snapshot: Arc<IndexSnapshot> = Arc::clone(&*built.snapshot.load());
    assert!(
        part_lengths(&built_snapshot)
            .iter()
            .any(|&count| return count >= set_size),
        "the side-built library holds a merged part"
    );
    assert!(
        parts.replace_library_from_parts(11, &built),
        "installing the side-built merged library publishes"
    );
    let installed_snapshot: Arc<IndexSnapshot> = Arc::clone(&*parts.snapshot.load());
    assert_eq!(
        installed_snapshot.parts.len(),
        built_snapshot.parts.len(),
        "the installation shares every built part"
    );
    for (index, part) in installed_snapshot.parts.iter().enumerate() {
        assert!(
            Arc::ptr_eq(part, &built_snapshot.parts[index]),
            "the installation shares built part {index}"
        );
    }
    assert_eq!(
        installed_snapshot.answers, built_snapshot.answers,
        "the installation carries the built answers over"
    );
    assert_answers_match_parts(&parts, "after replace_library_from_parts over merged parts");
    let installed_whole: SearchIndex = whole_index_of(&installed_names);
    let installed_tracks: Vec<Track> = tracks_of(&installed_names);
    for query in ["k", "kal", "installed00", "qzxjvk"] {
        assert_parts_equal(
            &parts,
            &installed_whole,
            &installed_tracks,
            query,
            "after replace_library_from_parts",
        );
    }
    // A replacement from names builds one fresh part and recomputes the answers for it.
    let replaced_names: Vec<String> = merging_names(26)
        .iter()
        .enumerate()
        .map(|(index, name)| return format!("Replaced{:02}/{name}", index % 4))
        .collect();
    assert!(
        parts.replace_library(9, &replaced_names),
        "the library replacement over merged parts publishes"
    );
    assert_answers_match_parts(&parts, "after replace_library");
    let replaced_whole: SearchIndex = whole_index_of(&replaced_names);
    let replaced_tracks: Vec<Track> = tracks_of(&replaced_names);
    for query in ["k", "camellia", "replaced00", "qzxjvk"] {
        assert_parts_equal(
            &parts,
            &replaced_whole,
            &replaced_tracks,
            query,
            "after replace_library",
        );
    }
    // A clear removes every part and sets the answers to an empty map.
    assert!(parts.clear(12), "the clear over merged parts publishes");
    let cleared_snapshot: Arc<IndexSnapshot> = Arc::clone(&*parts.snapshot.load());
    assert!(
        cleared_snapshot.parts.is_empty(),
        "the clear leaves no part of the merged library"
    );
    assert!(
        cleared_snapshot.answers.is_empty(),
        "the clear leaves no answer of the merged library"
    );
    assert_eq!(
        parts.search("k"),
        SearchState::EmptyInventory,
        "the cleared merged library is empty"
    );
    drop(merged_snapshot);
    drop(swapped_snapshot);
    drop(built_snapshot);
    drop(installed_snapshot);
    drop(cleared_snapshot);
}

/// What:
/// `searches_from_other_threads_run_while_merges_publish` searches on reader threads while one writer appends batches
/// that trigger merges,
/// checking every answer against a published whole index and every loaded snapshot's answers.
/// Why:
/// a reader must see one consistent merged or pre-merge snapshot with answers that match its own parts.
#[test]
fn searches_from_other_threads_run_while_merges_publish() {
    let set_size: usize = 24;
    let names: Vec<String> = merging_names(180);
    // Precompute the batches and every whole-index state each published version may answer with.
    let batches: Vec<Vec<String>> = names.chunks(5).map(|chunk| return chunk.to_vec()).collect();
    let queries: [&str; 5] = ["k", "ka", "kal", "camellia", "qzxjvk"];
    let mut allowed: Vec<Vec<SearchState>> = Vec::new();
    for query in queries {
        allowed.push(vec![whole_index_of(&names[..0]).search(query)]);
    }
    let mut current: Vec<String> = Vec::new();
    for batch in &batches {
        current.extend(batch.iter().cloned());
        let whole: SearchIndex = whole_index_of(&current);
        for (query_index, query) in queries.iter().enumerate() {
            allowed[query_index].push(whole.search(query));
        }
    }
    let parts: SearchIndexParts = SearchIndexParts::new_with_merge_set_size(1, Some(set_size));
    let allowed_shared: Arc<Vec<Vec<SearchState>>> = Arc::new(allowed);
    let batches_shared: Arc<Vec<Vec<String>>> = Arc::new(batches);
    let stop: AtomicBool = AtomicBool::new(false);
    let searches: AtomicUsize = AtomicUsize::new(0);
    let saw_merged: AtomicBool = AtomicBool::new(false);
    let saw_more_than_one_snapshot: AtomicBool = AtomicBool::new(false);
    let reader_count: usize = 3;
    let barrier: Barrier = Barrier::new(reader_count + 1);
    thread::scope(|scope| {
        let mut handles = Vec::new();
        for reader_index in 0..reader_count {
            let reader_parts: &SearchIndexParts = &parts;
            let reader_allowed: &Arc<Vec<Vec<SearchState>>> = &allowed_shared;
            let reader_stop: &AtomicBool = &stop;
            let reader_searches: &AtomicUsize = &searches;
            let reader_saw_merged: &AtomicBool = &saw_merged;
            let reader_saw_many: &AtomicBool = &saw_more_than_one_snapshot;
            let reader_barrier: &Barrier = &barrier;
            let handle = scope.spawn(move || {
                reader_barrier.wait();
                // Held, so no later snapshot can stand at its address.
                let mut first_snapshot: Option<Arc<IndexSnapshot>> = None;
                let mut iteration: usize = 0;
                while !reader_stop.load(Ordering::Acquire) {
                    let query: &str = queries[(reader_index + iteration) % queries.len()];
                    iteration += 1;
                    // Load one snapshot and check its answers equal a fresh recomputation from its own parts.
                    let snapshot: Arc<IndexSnapshot> =
                        Arc::clone(&*reader_parts.snapshot.load());
                    match &first_snapshot {
                        None => first_snapshot = Some(Arc::clone(&snapshot)),
                        Some(first) if !Arc::ptr_eq(first, &snapshot) => {
                            reader_saw_many.store(true, Ordering::Release);
                        }
                        _ => {}
                    }
                    if snapshot
                        .parts
                        .iter()
                        .any(|part| return part.storage.track_count() >= set_size)
                    {
                        reader_saw_merged.store(true, Ordering::Release);
                    }
                    assert_eq!(
                        snapshot.answers,
                        answers_for_parts(&snapshot),
                        "a concurrent reader sees answers equal to a recomputation from its parts"
                    );
                    // The production search must equal one of the whole indices a published version gives.
                    let state: SearchState = reader_parts.search(query);
                    let query_index: usize =
                        queries.iter().position(|candidate| return *candidate == query).expect("query is list member");
                    let known: &Vec<SearchState> = &reader_allowed[query_index];
                    assert!(
                        known.contains(&state),
                        "a concurrent reader's search answer is one a published whole index gives for {query:?}"
                    );
                    let _count: usize = reader_searches.fetch_add(1, Ordering::Release);
                }
            });
            handles.push(handle);
        }
        // The writer appends every batch, and each merge it performs publishes a new snapshot.
        let writer_parts: &SearchIndexParts = &parts;
        let writer_batches: &Arc<Vec<Vec<String>>> = &batches_shared;
        let writer_stop: &AtomicBool = &stop;
        let writer_barrier: &Barrier = &barrier;
        let writer_searches: &AtomicUsize = &searches;
        let writer_saw_merged: &AtomicBool = &saw_merged;
        let writer_saw_many: &AtomicBool = &saw_more_than_one_snapshot;
        let writer = scope.spawn(move || {
            writer_barrier.wait();
            let deadline: Instant = Instant::now() + READERS_TURN;
            // What:     the writer waits until a reader has searched the empty index.
            // Why:      otherwise it can append everything before any reader ran once,
            //           and no reader sees two snapshots (GitHub, run 51922414241, 2026-12-26).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // while (searches === 0 && performance.now() < deadline) await turn();
            // ```
            while writer_searches.load(Ordering::Acquire) == 0 && Instant::now() < deadline {
                thread::yield_now();
            }
            let mut position: usize = 0;
            for batch in writer_batches.iter() {
                assert!(
                    writer_parts.append(1, position, prepare_batch(batch)),
                    "the writer's append at {position} is accepted"
                );
                position += batch.len();
                thread::yield_now();
            }
            // The last snapshot holds merged parts too: a reader that gets its turn only now still sees one.
            while !(writer_saw_merged.load(Ordering::Acquire)
                && writer_saw_many.load(Ordering::Acquire))
                && Instant::now() < deadline
            {
                thread::yield_now();
            }
            writer_stop.store(true, Ordering::Release);
        });
        writer.join().expect("the writer finishes");
        for handle in handles {
            handle.join().expect("a reader finishes");
        }
    });
    assert!(
        searches.load(Ordering::Relaxed) > 0,
        "readers searched while the writer merged parts"
    );
    assert!(
        saw_merged.load(Ordering::Acquire),
        "a reader observed a snapshot holding a merged part"
    );
    assert!(
        saw_more_than_one_snapshot.load(Ordering::Acquire),
        "readers observed more than one snapshot while the writer ran"
    );
    assert_eq!(
        parts.track_count(),
        names.len(),
        "the final merged library holds every appended track"
    );
    assert_eq!(
        parts.matching_paths_generation(&names),
        Some(1),
        "the final merged library keeps every generated path in order"
    );
    let final_snapshot: Arc<IndexSnapshot> = Arc::clone(&*parts.snapshot.load());
    assert_eq!(
        part_lengths(&final_snapshot),
        simulated_part_lengths(&vec![5; batches_shared.len()], set_size),
        "the final part list follows the tail-merge rule"
    );
    assert_answers_match_parts(&parts, "after the concurrent merge writer finished");
}

/// What:
/// `two_racing_appends_where_one_merges_let_one_publish_and_the_loser_leaves_nothing` races two public appends
/// against one snapshot when either or both would merge the trailing small parts.
/// Why:
/// a losing write must leave no part,
/// no answer and no track in the published merged library.
#[test]
fn two_racing_appends_where_one_merges_let_one_publish_and_the_loser_leaves_nothing() {
    let set_size: usize = 8;
    let base_names: Vec<String> = merging_names(6);
    for trial in 0..8_usize {
        // Alternate the two writers' sizes so some races merge on both sides and some merge on one side.
        let left_len: usize = if trial % 2 == 0 { 3 } else { 1 };
        let right_len: usize = if trial % 2 == 0 { 2 } else { 3 };
        let left_extra: Vec<String> = (0..left_len)
            .map(|index| return format!("LeftOnly{trial}/alpha {index}.flac"))
            .collect();
        let right_extra: Vec<String> = (0..right_len)
            .map(|index| return format!("RightOnly{trial}/beta {index}.flac"))
            .collect();
        let parts: SearchIndexParts = SearchIndexParts::new_with_merge_set_size(1, Some(set_size));
        assert!(
            parts.append(1, 0, prepare_batch(&base_names)),
            "trial {trial}: the base small part appends"
        );
        let left_batch: PreparedBatch = prepare_batch(&left_extra);
        let right_batch: PreparedBatch = prepare_batch(&right_extra);
        let base_len: usize = base_names.len();
        let barrier: Barrier = Barrier::new(2);
        let (left_result, right_result) = thread::scope(|scope| {
            let left_parts = &parts;
            let left_barrier = &barrier;
            let left_handle = scope.spawn(move || {
                left_barrier.wait();
                return left_parts.append(1, base_len, left_batch);
            });
            let right_parts = &parts;
            let right_barrier = &barrier;
            let right_handle = scope.spawn(move || {
                right_barrier.wait();
                return right_parts.append(1, base_len, right_batch);
            });
            let right_result: bool = right_handle.join().expect("the right appender finishes");
            let left_result: bool = left_handle.join().expect("the left appender finishes");
            return (left_result, right_result);
        });
        assert_ne!(
            left_result, right_result,
            "trial {trial}: exactly one racing append publishes"
        );
        let winner_extra: &Vec<String> = if left_result {
            &left_extra
        } else {
            &right_extra
        };
        let mut winner_names: Vec<String> = base_names.clone();
        winner_names.extend(winner_extra.iter().cloned());
        assert_eq!(
            parts.track_count(),
            winner_names.len(),
            "trial {trial}: only the winner's tracks are in the merged library"
        );
        assert_eq!(
            parts.matching_paths_generation(&winner_names),
            Some(1),
            "trial {trial}: the merged library holds exactly the winning names in order"
        );
        // Build the same winner sequentially and compare its parts, answers and heap estimate.
        let reference: SearchIndexParts =
            SearchIndexParts::new_with_merge_set_size(1, Some(set_size));
        assert!(
            reference.append(1, 0, prepare_batch(&base_names)),
            "trial {trial}: the reference appends the base"
        );
        assert!(
            reference.append(1, base_names.len(), prepare_batch(winner_extra)),
            "trial {trial}: the reference appends the winning batch"
        );
        let actual_snapshot: Arc<IndexSnapshot> = Arc::clone(&*parts.snapshot.load());
        let reference_snapshot: Arc<IndexSnapshot> = Arc::clone(&*reference.snapshot.load());
        assert_eq!(
            part_lengths(&actual_snapshot),
            part_lengths(&reference_snapshot),
            "trial {trial}: the winner leaves the same merged part list as a sequential write"
        );
        if winner_names.len() >= set_size {
            let last: &Part = actual_snapshot
                .parts
                .last()
                .expect("a merged winner has a last part");
            assert!(
                last.storage.merged_buffers_are_exact(),
                "trial {trial}: the winning merged part holds exact-size buffers"
            );
        }
        assert_eq!(
            parts.heap_bytes(),
            reference.heap_bytes(),
            "trial {trial}: the winning merged library holds no bytes of the losing write"
        );
        assert_answers_match_parts(&parts, &format!("trial {trial} after the racing merge"));
        let whole: SearchIndex = whole_index_of(&winner_names);
        let tracks: Vec<Track> = tracks_of(&winner_names);
        for query in [
            "k",
            "ka",
            "leftonly",
            "rightonly",
            "alpha",
            "beta",
            "qzxjvk",
        ] {
            assert_parts_equal(
                &parts,
                &whole,
                &tracks,
                query,
                &format!("trial {trial} after the racing append"),
            );
        }
        // The loser's track must not be found by a one-character or longer query.
        let loser_query: String = if left_result {
            format!("RightOnly{trial}")
        } else {
            format!("LeftOnly{trial}")
        };
        assert_eq!(
            parts.search(&loser_query),
            SearchState::NoMatch(loser_query.clone()),
            "trial {trial}: the losing writer's tracks are absent"
        );
    }
}
