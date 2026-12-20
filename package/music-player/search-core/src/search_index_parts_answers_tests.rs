// What: Unit, writer and concurrency tests for the one-character answers held on a parts snapshot.
// Why:  Every writer must keep the snapshot answer map exact beside the parts it describes,
//       a path swap must rebuild answers for the new tie order, a losing write must leave nothing,
//       and readers must never see an answer that differs from a whole index of the snapshot's own parts.
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Barrier;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::thread;

use crate::search_index::SearchIndex;
use crate::search_index_batch::prepare_batch;
use crate::search_index_parts::{
    IndexSnapshot,
    SearchIndexParts,
    append_next,
};
use crate::search_index_parts_answers::{
    answers_for_parts,
};
use crate::search_index_view::ResultView;
use crate::search_results::SearchState;
use crate::search_results::oracle::oracle_search_library;
use crate::track::Track;
use crate::track_entries::file_name_of;

// What: The one-character queries the answer equality checks use.
// Why:  They cover common Latin letters, an accented letter, a kana and a character with no bucket.
const ONE_CHARACTER_QUERIES: &[&str] = &["a", "c", "k", "m", "z", "é", "カ", "q"];

// What: Generated library names covering folders, root tracks, accents, kana and tie candidates.
// Why:  Equality and concurrency tests need varied generated names, never a real library.
fn generated_names(count: usize) -> Vec<String> {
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
    // Titles cover one-character matches, accents, kana and equal lengths.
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
        // Every so often add a root-level track that lists the root group as a folder.
        if position % 257 == 0 && position > 0 {
            names.push("Unfiled/".to_string());
            continue;
        }
        // Pick a folder and title for this generated track.
        let folder: &str = FOLDERS[position % FOLDERS.len()];
        let album: usize = (position / 17) % 12;
        let title: &str = TITLES[(position / 5) % TITLES.len()];
        // Keep a loose root track and a dot-prefixed Unfiled folder for part of the library.
        if position % 97 == 0 {
            names.push(format!("Root {position:07} {title}.flac"));
        } else if folder == "Café" && position % 2 == 0 {
            names.push(format!("./Unfiled {position:07}/Album {album:02}/{title}.flac"));
        } else if folder == "藍月" && position % 2 == 0 {
            names.push(format!("./Unfiled/Dot {position:07} {title}.flac"));
        } else if folder == "Kaleidoscope" && position % 3 == 0 {
            names.push(format!("Unfiled/Real {position:07} {title}.flac"));
        } else {
            names.push(format!("{folder}/Album {album:02}/{position:07} {title}.flac"));
        }
    }
    return names;
}

// What: Builds tracks with deterministic URIs for the oracle.
// Why:  The oracle takes Track values while the index takes display paths.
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

// What: Builds one whole index from all names in a single batch.
// Why:  Every parts answer must equal the whole index's answer for the same tracks.
fn whole_index_of(names: &[String]) -> SearchIndex {
    let mut whole: SearchIndex = SearchIndex::new(1);
    if !names.is_empty() {
        whole.append(prepare_batch(names));
    }
    return whole;
}

// What: Moves every generated track to a new folder while keeping its file name and title.
// Why:  A display-path swap must keep titles and buckets while rebuilding answers for the new path order.
fn moved_folder_names(names: &[String]) -> Vec<String> {
    return names
        .iter()
        .enumerate()
        .map(|(position, name)| {
            let file: &str = file_name_of(name);
            return match position % 5 {
                0 => format!("Moved00/{file}"),
                1 => format!("Moved01/Album/{file}"),
                2 => format!("Unfiled/{file}"),
                3 => format!("./Unfiled/Album/{file}"),
                _ => format!("Moved03/{file}"),
            };
        })
        .collect();
}

// What: Loads the current snapshot as a shared reference.
// Why:  The tests inspect the held answer map beside the parts it describes.
fn loaded_snapshot(parts: &SearchIndexParts) -> Arc<IndexSnapshot> {
    return Arc::clone(&*parts.snapshot.load());
}

// What: Checks a snapshot's held answers equal a map recomputed from its own parts.
// Why:  A stale or partial answer map would differ from one rebuilt from the snapshot's parts.
fn assert_answers_match_parts(parts: &SearchIndexParts, context: &str) {
    let snapshot: Arc<IndexSnapshot> = loaded_snapshot(parts);
    let recomputed = answers_for_parts(&snapshot);
    assert_eq!(
        snapshot.answers, recomputed,
        "{context}: the held answer map equals a recomputation from the snapshot's parts"
    );
    // Every first-character bucket of every part must have an answer entry.
    for part in &snapshot.parts {
        for character in part.storage.shared.by_first.keys() {
            assert!(
                snapshot.answers.contains_key(character),
                "{context}: character {character:?} has a held answer"
            );
        }
    }
}

// What: Checks every one-character query against the whole index and the oracle.
// Why:  The held answers must return what the index returns today for every query shape.
fn assert_one_character_equal(
    parts: &SearchIndexParts,
    whole: &SearchIndex,
    tracks: &[Track],
    context: &str,
) {
    for query in ONE_CHARACTER_QUERIES {
        let expected_whole: SearchState = whole.search(query);
        let expected_oracle: SearchState = oracle_search_library(query, tracks, true);
        let actual: SearchState = parts.search(query);
        assert_eq!(actual, expected_whole, "{context}: parts equal the whole index for {query:?}");
        assert_eq!(actual, expected_oracle, "{context}: parts equal the oracle for {query:?}");
    }
}

// What: Appends one prepared batch to a parts index and checks its answer map after the append.
// Why:  An incremental append must merge the new part's answers with the map before it exactly.
fn append_batch(
    parts: &SearchIndexParts,
    whole: &mut SearchIndex,
    names: &[String],
    position: usize,
    context: &str,
) {
    let batch = prepare_batch(names);
    assert!(
        parts.append(1, position, batch),
        "{context}: the append at {position} is accepted"
    );
    whole.append(prepare_batch(names));
    assert_answers_match_parts(parts, context);
}

// What: Every append, path swap, library replacement and clear keeps held answers equal to recomputed answers.
// Why:  The snapshot's answer map must describe the parts beside it after every writer kind.
#[test]
fn single_character_answers_are_held_for_every_writer_and_match_recomputed_answers() {
    let names: Vec<String> = generated_names(220);
    let parts: SearchIndexParts = SearchIndexParts::new(1);
    let mut whole: SearchIndex = SearchIndex::new(1);
    let batch_sizes: [usize; 5] = [1, 17, 3, 40, 2];
    let mut position: usize = 0;
    let mut batch_index: usize = 0;
    while position < names.len() {
        let end: usize = (position + batch_sizes[batch_index % batch_sizes.len()]).min(names.len());
        let slice: &[String] = &names[position..end];
        append_batch(&parts, &mut whole, slice, position, &format!("append at {position}"));
        position = end;
        batch_index += 1;
        let so_far: Vec<Track> = tracks_of(&names[..position]);
        assert_one_character_equal(&parts, &whole, &so_far, &format!("after {position} tracks"));
    }
    // A path swap rebuilds every answer against the new paths.
    let moved: Vec<String> = moved_folder_names(&names);
    assert!(parts.replace_paths(1, &moved), "the path swap publishes");
    let moved_whole: SearchIndex = whole_index_of(&moved);
    let moved_tracks: Vec<Track> = tracks_of(&moved);
    assert_answers_match_parts(&parts, "after replace_paths");
    assert_one_character_equal(&parts, &moved_whole, &moved_tracks, "after replace_paths");
    // A library replacement builds new parts and their answers together.
    let replaced: Vec<String> = generated_names(160)
        .iter()
        .enumerate()
        .map(|(index, name)| return format!("Replaced{:02}/{name}", index % 4))
        .collect();
    assert!(parts.replace_library(9, &replaced), "the library replacement publishes");
    let replaced_whole: SearchIndex = whole_index_of(&replaced);
    let replaced_tracks: Vec<Track> = tracks_of(&replaced);
    assert_answers_match_parts(&parts, "after replace_library");
    assert_one_character_equal(&parts, &replaced_whole, &replaced_tracks, "after replace_library");
    // Installing a library built on the side recomputes its answers from the shared parts.
    let installed: Vec<String> = generated_names(150)
        .iter()
        .enumerate()
        .map(|(index, name)| return format!("Installed{:02}/{name}", index % 3))
        .collect();
    let built: SearchIndexParts = SearchIndexParts::new(3);
    let mut built_position: usize = 0;
    for chunk in installed.chunks(19) {
        assert!(
            built.append(3, built_position, prepare_batch(chunk)),
            "the side-built library appends at {built_position}"
        );
        built_position += chunk.len();
    }
    assert!(
        parts.replace_library_from_parts(11, &built),
        "the side-built library is installed"
    );
    let installed_whole: SearchIndex = whole_index_of(&installed);
    let installed_tracks: Vec<Track> = tracks_of(&installed);
    assert_answers_match_parts(&parts, "after replace_library_from_parts");
    assert_one_character_equal(
        &parts,
        &installed_whole,
        &installed_tracks,
        "after replace_library_from_parts",
    );
    // A clear publishes an empty answer map beside no parts.
    assert!(parts.clear(12), "the clear publishes");
    let cleared_snapshot: Arc<IndexSnapshot> = loaded_snapshot(&parts);
    assert!(cleared_snapshot.answers.is_empty(), "a cleared snapshot holds no answers");
    assert_eq!(parts.search("k"), SearchState::EmptyInventory, "a cleared library is empty");
}

// What: A path swap rebuilds one-character answers for the new order of tied names.
// Why:  Two equal titles swap their display-path order, so a cached answer from the old paths would reverse the rows.
#[test]
fn path_swap_rebuilds_one_character_answers_for_the_new_tie_order() {
    let old_names: Vec<String> = vec!["A/x.flac".to_string(), "B/x.flac".to_string()];
    let new_names: Vec<String> = vec!["Z/x.flac".to_string(), "A/x.flac".to_string()];
    let parts: SearchIndexParts = SearchIndexParts::new(1);
    assert!(parts.append(1, 0, prepare_batch(&old_names)), "the old library appends");
    let old_whole: SearchIndex = whole_index_of(&old_names);
    assert_eq!(parts.search("x"), old_whole.search("x"), "the old order matches the whole index");
    assert!(parts.replace_paths(1, &new_names), "the path swap publishes");
    assert_answers_match_parts(&parts, "after the tie-reordering swap");
    let new_whole: SearchIndex = whole_index_of(&new_names);
    let new_state: SearchState = parts.search("x");
    assert_eq!(new_state, new_whole.search("x"), "the swapped answer matches a fresh whole index");
    // The old order put track 0 (A/x) first; the new paths put track 1 (A/x) first.
    match new_state {
        SearchState::Results {
            items,
            ..
        } => {
            assert_eq!(items[0].index_in_library, Some(1), "the track at A/x now sorts first");
            assert_eq!(items[1].index_in_library, Some(0), "the track at Z/x now sorts second");
        }
        other => panic!("expected results, got {other:?}"),
    }
}

// What: A library replacement and a clear publish answers for the new snapshot rather than the old one.
// Why:  Replacing after warming characters must not keep answers from the old library.
#[test]
fn replace_library_and_clear_hold_answers_for_the_new_snapshot_only() {
    let old_names: Vec<String> = generated_names(120);
    let parts: SearchIndexParts = SearchIndexParts::new(1);
    let mut whole: SearchIndex = SearchIndex::new(1);
    let mut position: usize = 0;
    for chunk in old_names.chunks(40) {
        append_batch(&parts, &mut whole, chunk, position, "old library");
        position += chunk.len();
    }
    let _warmed: Vec<SearchState> = ONE_CHARACTER_QUERIES
        .iter()
        .map(|query| return parts.search(query))
        .collect();
    let new_names: Vec<String> = generated_names(140)
        .iter()
        .enumerate()
        .map(|(index, name)| return format!("New{index:03}/{name}"))
        .collect();
    assert!(parts.replace_library(5, &new_names), "the replacement publishes");
    let new_whole: SearchIndex = whole_index_of(&new_names);
    let new_tracks: Vec<Track> = tracks_of(&new_names);
    assert_answers_match_parts(&parts, "after replacing a warmed library");
    assert_one_character_equal(&parts, &new_whole, &new_tracks, "after replacing a warmed library");
    assert!(parts.clear(6), "the clear publishes");
    assert!(loaded_snapshot(&parts).answers.is_empty(), "the clear leaves no old answers");
}

// What: A write that loses its compare-and-swap leaves the published snapshot and its answers unchanged.
// Why:  A losing writer must leave nothing behind in the map or the part list beside it.
#[test]
fn losing_write_leaves_the_published_snapshot_and_its_answers_unchanged() {
    let base_names: Vec<String> = vec![
        "Alpha/a.flac".to_string(),
        "Beta/b.flac".to_string(),
        "Gamma/c.flac".to_string(),
    ];
    let parts: SearchIndexParts = SearchIndexParts::new(1);
    assert!(parts.append(1, 0, prepare_batch(&base_names)), "the base library appends");
    assert_answers_match_parts(&parts, "before the racing writes");
    let read: Arc<IndexSnapshot> = loaded_snapshot(&parts);
    let left_extra: Vec<String> = vec!["Left/x.flac".to_string()];
    let right_extra: Vec<String> = vec!["Right/y.flac".to_string()];
    let left_next: IndexSnapshot = append_next(&read, 1, 3, prepare_batch(&left_extra))
        .expect("the left append expects the read snapshot");
    let right_next: IndexSnapshot = append_next(&read, 1, 3, prepare_batch(&right_extra))
        .expect("the right append expects the read snapshot");
    let barrier: Barrier = Barrier::new(2);
    let (left_published, right_published) = thread::scope(|scope| {
        let left_parts: &SearchIndexParts = &parts;
        let left_read: Arc<IndexSnapshot> = Arc::clone(&read);
        let left_barrier: &Barrier = &barrier;
        let left_handle = scope.spawn(move || {
            left_barrier.wait();
            return left_parts.publish_snapshot(&left_read, left_next);
        });
        let right_parts: &SearchIndexParts = &parts;
        let right_read: Arc<IndexSnapshot> = Arc::clone(&read);
        let right_barrier: &Barrier = &barrier;
        let right_handle = scope.spawn(move || {
            right_barrier.wait();
            return right_parts.publish_snapshot(&right_read, right_next);
        });
        let right_result: bool = right_handle.join().expect("the right writer finishes");
        let left_result: bool = left_handle.join().expect("the left writer finishes");
        return (left_result, right_result);
    });
    assert_ne!(left_published, right_published, "exactly one writer publishes");
    let winning_names: Vec<String> = if left_published {
        let mut names: Vec<String> = base_names.clone();
        names.extend(left_extra);
        names
    } else {
        let mut names: Vec<String> = base_names.clone();
        names.extend(right_extra);
        names
    };
    let winner_whole: SearchIndex = whole_index_of(&winning_names);
    let winner_tracks: Vec<Track> = tracks_of(&winning_names);
    assert_eq!(parts.track_count(), winning_names.len(), "only the winner's track is in the library");
    assert_answers_match_parts(&parts, "after the losing write");
    assert_one_character_equal(&parts, &winner_whole, &winner_tracks, "after the losing write");
    // The loser's track must not be found by a one-character query.
    assert_eq!(
        parts.search(if left_published { "y" } else { "x" }),
        SearchState::NoMatch((if left_published { "y" } else { "x" }).to_string()),
        "the losing writer's track is absent"
    );
}

// What: One writer operation in the concurrent-reader test, with the library it publishes.
// Why:  The writer and the expected-answer table walk the same deterministic op list.
#[derive(Debug)]
enum WriteOp {
    Append(Vec<String>),
    ReplacePaths(Vec<String>),
    ReplaceLibrary(u64, Vec<String>),
    ReplaceLibraryFromParts(u64, Vec<String>),
    Clear(u64),
}

// What: Makes fresh generated names with a distinguishing folder prefix for one round of replacing.
// Why:  A replaced library must answer differently enough from the previous one to catch a stale snapshot.
fn fresh_library_names(round: usize, count: usize) -> Vec<String> {
    return generated_names(count)
        .iter()
        .enumerate()
        .map(|(index, name)| {
            let title_part: &str = match name.rsplit_once('/') {
                Some((_folder, rest)) => rest,
                None => name.as_str(),
            };
            return format!("Fresh{round:02}/Album{:02}/{title_part}", index % 7);
        })
        .collect();
}

// What: Builds the deterministic writer operations and the whole-index answer set each published version may show.
// Why:  Readers compare each concurrent answer with the whole index's answer for a library the writers published.
fn concurrent_versions(
    base_names: &[String],
    queries: &[&str],
) -> (Vec<WriteOp>, HashMap<String, Vec<SearchState>>) {
    let mut ops: Vec<WriteOp> = Vec::new();
    let mut current: Vec<String> = base_names.to_vec();
    let mut allowed: HashMap<String, Vec<SearchState>> = HashMap::new();
    // Record the initial library's answers as an allowed version.
    let initial_whole: SearchIndex = whole_index_of(&current);
    for query in queries {
        allowed.entry(query.to_string()).or_default().push(initial_whole.search(query));
    }
    for round in 0..6_usize {
        // Append a batch of generated tracks with a round-specific folder.
        let extra: Vec<String> = (0..25_usize)
            .map(|index| return format!("Extra{round:02}/Kalimba {index:03} Kale.flac"))
            .collect();
        let mut appended_names: Vec<String> = current.clone();
        appended_names.extend(extra.iter().cloned());
        ops.push(WriteOp::Append(extra));
        current = appended_names;
        let appended_whole: SearchIndex = whole_index_of(&current);
        for query in queries {
            allowed.entry(query.to_string()).or_default().push(appended_whole.search(query));
        }
        // Swap display paths while keeping every title.
        let moved: Vec<String> = moved_folder_names(&current);
        ops.push(WriteOp::ReplacePaths(moved.clone()));
        current = moved;
        let moved_whole: SearchIndex = whole_index_of(&current);
        for query in queries {
            allowed.entry(query.to_string()).or_default().push(moved_whole.search(query));
        }
        // Replace the whole library under a new generation.
        let replaced: Vec<String> = fresh_library_names(round, 80);
        let generation: u64 = 10 + round as u64;
        ops.push(WriteOp::ReplaceLibrary(generation, replaced.clone()));
        current = replaced;
        let replaced_whole: SearchIndex = whole_index_of(&current);
        for query in queries {
            allowed.entry(query.to_string()).or_default().push(replaced_whole.search(query));
        }
        // Install a library built on the side under another generation.
        let side_built: Vec<String> = fresh_library_names(100 + round, 70);
        let installed_generation: u64 = 300 + round as u64;
        ops.push(WriteOp::ReplaceLibraryFromParts(installed_generation, side_built.clone()));
        current = side_built;
        let installed_whole: SearchIndex = whole_index_of(&current);
        for query in queries {
            allowed.entry(query.to_string()).or_default().push(installed_whole.search(query));
        }
        // Clear the library under another generation.
        let cleared_generation: u64 = 100 + round as u64;
        ops.push(WriteOp::Clear(cleared_generation));
        current.clear();
        let cleared_whole: SearchIndex = SearchIndex::new(1);
        for query in queries {
            allowed.entry(query.to_string()).or_default().push(cleared_whole.search(query));
        }
    }
    return (ops, allowed);
}

// What: Runs one writer operation on the parts index and checks the published answer after it.
// Why:  Every published snapshot must hold answers matching its own parts and the whole index of its library.
fn apply_write_op(
    parts: &SearchIndexParts,
    op: WriteOp,
    generation: &mut u64,
    track_count: &mut usize,
    expected_for_version: &HashMap<String, SearchState>,
) {
    let accepted: bool = match op {
        WriteOp::Append(names) => {
            let accepted: bool = parts.append(*generation, *track_count, prepare_batch(&names));
            if accepted {
                *track_count += names.len();
            }
            accepted
        }
        WriteOp::ReplacePaths(names) => {
            let accepted: bool = parts.replace_paths(*generation, &names);
            if accepted {
                *track_count = names.len();
            }
            accepted
        }
        WriteOp::ReplaceLibrary(new_generation, names) => {
            let accepted: bool = parts.replace_library(new_generation, &names);
            if accepted {
                *generation = new_generation;
                *track_count = names.len();
            }
            accepted
        }
        WriteOp::ReplaceLibraryFromParts(new_generation, names) => {
            let built: SearchIndexParts = SearchIndexParts::new(1);
            let mut position: usize = 0;
            for chunk in names.chunks(11) {
                assert!(
                    built.append(1, position, prepare_batch(chunk)),
                    "the side-built library appends at {position}"
                );
                position += chunk.len();
            }
            let accepted: bool = parts.replace_library_from_parts(new_generation, &built);
            if accepted {
                *generation = new_generation;
                *track_count = names.len();
            }
            accepted
        }
        WriteOp::Clear(new_generation) => {
            let accepted: bool = parts.clear(new_generation);
            if accepted {
                *generation = new_generation;
                *track_count = 0;
            }
            accepted
        }
    };
    assert!(accepted, "the only writer's operation publishes");
    assert_answers_match_parts(parts, "after a concurrent-test writer operation");
    for (query, expected) in expected_for_version {
        assert_eq!(
            &parts.search(query),
            expected,
            "the writer's own search for {query:?} matches its snapshot's whole index"
        );
    }
}

// What: Searches from other threads while writers run, comparing each answer with the whole index of its snapshot.
// Why:  A reader must never see answers from one snapshot beside parts from another, and a losing write must leave nothing.
#[test]
fn concurrent_searches_see_only_snapshots_whose_answers_match_their_parts() {
    let base_names: Vec<String> = generated_names(90);
    let queries: [&str; 5] = ["k", "a", "c", "m", "z"];
    let (ops, allowed) = concurrent_versions(&base_names, &queries);
    let parts: SearchIndexParts = SearchIndexParts::new(1);
    assert!(parts.append(1, 0, prepare_batch(&base_names)), "the base library appends");
    // Precompute the expected whole-index state for each op's version in the same order as the ops.
    let mut versions: Vec<HashMap<String, SearchState>> = Vec::with_capacity(ops.len());
    {
        let mut current: Vec<String> = base_names.clone();
        for op in &ops {
            match op {
                WriteOp::Append(extra) => current.extend(extra.iter().cloned()),
                WriteOp::ReplacePaths(names) => current = names.clone(),
                WriteOp::ReplaceLibrary(_generation, names) => current = names.clone(),
                WriteOp::ReplaceLibraryFromParts(_generation, names) => current = names.clone(),
                WriteOp::Clear(_generation) => current.clear(),
            }
            let whole: SearchIndex = whole_index_of(&current);
            let mut states: HashMap<String, SearchState> = HashMap::new();
            for query in queries {
                states.insert(query.to_string(), whole.search(query));
            }
            versions.push(states);
        }
    }
    let allowed_shared: Arc<HashMap<String, Vec<SearchState>>> = Arc::new(allowed);
    let versions_shared: Arc<Vec<HashMap<String, SearchState>>> = Arc::new(versions);
    let stop: AtomicBool = AtomicBool::new(false);
    let searches: AtomicUsize = AtomicUsize::new(0);
    let reader_count: usize = 4;
    let barrier: Barrier = Barrier::new(reader_count + 1);
    thread::scope(|scope| {
        let mut handles = Vec::new();
        for reader_index in 0..reader_count {
            let reader_parts: &SearchIndexParts = &parts;
            let reader_allowed: &HashMap<String, Vec<SearchState>> = &allowed_shared;
            let reader_stop: &AtomicBool = &stop;
            let reader_searches: &AtomicUsize = &searches;
            let reader_barrier: &Barrier = &barrier;
            let handle = scope.spawn(move || {
                reader_barrier.wait();
                for iteration in 0..400_usize {
                    if reader_stop.load(Ordering::Acquire) {
                        break;
                    }
                    let query: &str = queries[(reader_index + iteration) % queries.len()];
                    let state: SearchState = reader_parts.search(query);
                    let known: &Vec<SearchState> = &reader_allowed[query];
                    assert!(
                        known.contains(&state),
                        "a concurrent reader saw an answer that no whole index of a published library gives for {query:?}"
                    );
                    // Every so often, also answer from the loaded snapshot itself and compare with its own parts' whole index.
                    if iteration % 32 == 0 {
                        let snapshot: Arc<IndexSnapshot> = Arc::clone(&*reader_parts.snapshot.load());
                        let snapshot_query: &str = queries[(reader_index + iteration) % queries.len()];
                        let mut snapshot_names: Vec<String> = Vec::with_capacity(snapshot.track_count);
                        for position in 0..snapshot.track_count {
                            snapshot_names.push(ResultView::path(&*snapshot, position).to_string());
                        }
                        let mut snapshot_whole: SearchIndex = SearchIndex::new(1);
                        if !snapshot_names.is_empty() {
                            snapshot_whole.append(prepare_batch(&snapshot_names));
                        }
                        let held_answer: SearchState = snapshot.search_held_answers(snapshot_query);
                        assert_eq!(
                            held_answer,
                            snapshot_whole.search(snapshot_query),
                            "the loaded snapshot's held answer matches a whole index of its own parts for {snapshot_query:?}"
                        );
                        assert_eq!(
                            snapshot.answers,
                            answers_for_parts(&snapshot),
                            "the loaded snapshot's answer map equals a recomputation from its parts"
                        );
                    }
                    let _count: usize = reader_searches.fetch_add(1, Ordering::Relaxed);
                }
            });
            handles.push(handle);
        }
        // The writer waits with the readers, then publishes every version in order.
        let writer_parts: &SearchIndexParts = &parts;
        let writer_versions: &Vec<HashMap<String, SearchState>> = &versions_shared;
        let writer_stop: &AtomicBool = &stop;
        let writer_barrier: &Barrier = &barrier;
        let writer = scope.spawn(move || {
            writer_barrier.wait();
            let mut generation: u64 = 1;
            let mut track_count: usize = base_names.len();
            for (op, expected) in ops.into_iter().zip(writer_versions.iter()) {
                apply_write_op(writer_parts, op, &mut generation, &mut track_count, expected);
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
        "readers searched while the writer ran"
    );
    // The final snapshot after the last clear is an empty library under the last generation.
    assert_answers_match_parts(&parts, "after the concurrent writer finished");
}
