// What: Unit, writer and concurrency tests for the one-character answers held on a parts snapshot.
// Why:  Every writer must keep the snapshot answer map exact beside the parts it describes,
//       a path swap must rebuild answers for the new tie order, a losing write must leave nothing,
//       and readers must never see an answer that differs from a whole index of the snapshot's own parts.
use std::collections::HashMap;
use std::collections::HashSet;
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
    Part,
    SearchIndexParts,
    append_next,
};
use crate::search_index_parts_answers::{
    answers_after_appended_tracks,
    answers_for_parts,
};
use crate::search_index_top::TRACK_KEEP;
use crate::search_index_view::ResultView;
use crate::search_results::SearchState;
use crate::search_results::oracle::oracle_search_library;
use crate::track::Track;
use crate::track_entries::file_name_of;

// What: The one-character queries the answer equality checks use.
// Why:  They cover common Latin letters, an accented letter, a kana and a character with no bucket.
const ONE_CHARACTER_QUERIES: &[&str] = &["a", "c", "k", "m", "x", "z", "é", "カ", "q"];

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
fn assert_answers_match_parts(
    parts: &SearchIndexParts,
    context: &str,
) {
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
        assert_eq!(
            actual, expected_whole,
            "{context}: parts equal the whole index for {query:?}"
        );
        assert_eq!(
            actual, expected_oracle,
            "{context}: parts equal the oracle for {query:?}"
        );
    }
}

// What: Checks every first-character bucket the whole index has against the parts index.
// Why:  One-character equality must cover every character the generated names produce, not only fixed probes.
fn assert_all_first_characters_equal(
    parts: &SearchIndexParts,
    whole: &SearchIndex,
    context: &str,
) {
    let mut characters: Vec<char> = Vec::new();
    for (character, _size) in whole.first_characters() {
        characters.push(character);
    }
    assert!(
        !characters.is_empty(),
        "{context}: the whole index has first-character buckets"
    );
    for character in characters {
        let query: String = character.to_string();
        assert_eq!(
            parts.search(&query),
            whole.search(&query),
            "{context}: parts equal the whole index for every first character ({character:?})"
        );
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
    assert_all_first_characters_equal(parts, whole, context);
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
        append_batch(
            &parts,
            &mut whole,
            slice,
            position,
            &format!("append at {position}"),
        );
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
    assert_all_first_characters_equal(&parts, &moved_whole, "after replace_paths");
    assert_one_character_equal(&parts, &moved_whole, &moved_tracks, "after replace_paths");
    // A library replacement builds new parts and their answers together.
    let replaced: Vec<String> = generated_names(160)
        .iter()
        .enumerate()
        .map(|(index, name)| return format!("Replaced{:02}/{name}", index % 4))
        .collect();
    assert!(
        parts.replace_library(9, &replaced),
        "the library replacement publishes"
    );
    let replaced_whole: SearchIndex = whole_index_of(&replaced);
    let replaced_tracks: Vec<Track> = tracks_of(&replaced);
    assert_answers_match_parts(&parts, "after replace_library");
    assert_all_first_characters_equal(&parts, &replaced_whole, "after replace_library");
    assert_one_character_equal(
        &parts,
        &replaced_whole,
        &replaced_tracks,
        "after replace_library",
    );
    // Installing a library built on the side carries its answers over from the shared parts.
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
    assert_all_first_characters_equal(&parts, &installed_whole, "after replace_library_from_parts");
    assert_one_character_equal(
        &parts,
        &installed_whole,
        &installed_tracks,
        "after replace_library_from_parts",
    );
    // The installed snapshot shares every built answer entry instead of recomputing answers.
    let installed_snapshot: Arc<IndexSnapshot> = loaded_snapshot(&parts);
    let built_snapshot: Arc<IndexSnapshot> = loaded_snapshot(&built);
    assert_eq!(
        installed_snapshot.answers.len(),
        built_snapshot.answers.len(),
        "the installed snapshot carries every built answer"
    );
    for (character, built_answer) in &built_snapshot.answers {
        let installed_answer = installed_snapshot
            .answers
            .get(character)
            .expect("the installed snapshot has the built character's answer");
        assert!(
            Arc::ptr_eq(built_answer, installed_answer),
            "the installed snapshot shares the built character answer for {character:?}"
        );
    }
    // A clear publishes an empty answer map beside no parts.
    assert!(parts.clear(12), "the clear publishes");
    let cleared_snapshot: Arc<IndexSnapshot> = loaded_snapshot(&parts);
    assert!(
        cleared_snapshot.answers.is_empty(),
        "a cleared snapshot holds no answers"
    );
    assert_eq!(
        parts.search("k"),
        SearchState::EmptyInventory,
        "a cleared library is empty"
    );
}

// What: A path swap rebuilds one-character answers for the new order of tied names.
// Why:  Two equal titles swap their display-path order, so a cached answer from the old paths would reverse the rows.
#[test]
fn path_swap_rebuilds_one_character_answers_for_the_new_tie_order() {
    let old_names: Vec<String> = vec!["A/x.flac".to_string(), "B/x.flac".to_string()];
    let new_names: Vec<String> = vec!["Z/x.flac".to_string(), "A/x.flac".to_string()];
    let parts: SearchIndexParts = SearchIndexParts::new(1);
    assert!(
        parts.append(1, 0, prepare_batch(&old_names)),
        "the old library appends"
    );
    let old_whole: SearchIndex = whole_index_of(&old_names);
    assert_eq!(
        parts.search("x"),
        old_whole.search("x"),
        "the old order matches the whole index"
    );
    assert!(
        parts.replace_paths(1, &new_names),
        "the path swap publishes"
    );
    assert_answers_match_parts(&parts, "after the tie-reordering swap");
    let new_whole: SearchIndex = whole_index_of(&new_names);
    let new_state: SearchState = parts.search("x");
    assert_eq!(
        new_state,
        new_whole.search("x"),
        "the swapped answer matches a fresh whole index"
    );
    // The old order put track 0 (A/x) first; the new paths put track 1 (A/x) first.
    match new_state {
        SearchState::Results {
            items,
            ..
        } => {
            assert_eq!(
                items[0].index_in_library,
                Some(1),
                "the track at A/x now sorts first"
            );
            assert_eq!(
                items[1].index_in_library,
                Some(0),
                "the track at Z/x now sorts second"
            );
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
    assert!(
        parts.replace_library(5, &new_names),
        "the replacement publishes"
    );
    let new_whole: SearchIndex = whole_index_of(&new_names);
    let new_tracks: Vec<Track> = tracks_of(&new_names);
    assert_answers_match_parts(&parts, "after replacing a warmed library");
    assert_one_character_equal(
        &parts,
        &new_whole,
        &new_tracks,
        "after replacing a warmed library",
    );
    assert!(parts.clear(6), "the clear publishes");
    assert!(
        loaded_snapshot(&parts).answers.is_empty(),
        "the clear leaves no old answers"
    );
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
    assert!(
        parts.append(1, 0, prepare_batch(&base_names)),
        "the base library appends"
    );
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
    assert_ne!(
        left_published, right_published,
        "exactly one writer publishes"
    );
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
    assert_eq!(
        parts.track_count(),
        winning_names.len(),
        "only the winner's track is in the library"
    );
    assert_answers_match_parts(&parts, "after the losing write");
    assert_one_character_equal(
        &parts,
        &winner_whole,
        &winner_tracks,
        "after the losing write",
    );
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
fn fresh_library_names(
    round: usize,
    count: usize,
) -> Vec<String> {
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
        allowed
            .entry(query.to_string())
            .or_default()
            .push(initial_whole.search(query));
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
            allowed
                .entry(query.to_string())
                .or_default()
                .push(appended_whole.search(query));
        }
        // Swap display paths while keeping every title.
        let moved: Vec<String> = moved_folder_names(&current);
        ops.push(WriteOp::ReplacePaths(moved.clone()));
        current = moved;
        let moved_whole: SearchIndex = whole_index_of(&current);
        for query in queries {
            allowed
                .entry(query.to_string())
                .or_default()
                .push(moved_whole.search(query));
        }
        // Replace the whole library under a new generation.
        let replaced: Vec<String> = fresh_library_names(round, 80);
        let generation: u64 = 10 + round as u64;
        ops.push(WriteOp::ReplaceLibrary(generation, replaced.clone()));
        current = replaced;
        let replaced_whole: SearchIndex = whole_index_of(&current);
        for query in queries {
            allowed
                .entry(query.to_string())
                .or_default()
                .push(replaced_whole.search(query));
        }
        // Install a library built on the side under another generation.
        let side_built: Vec<String> = fresh_library_names(100 + round, 70);
        let installed_generation: u64 = 300 + round as u64;
        ops.push(WriteOp::ReplaceLibraryFromParts(
            installed_generation,
            side_built.clone(),
        ));
        current = side_built;
        let installed_whole: SearchIndex = whole_index_of(&current);
        for query in queries {
            allowed
                .entry(query.to_string())
                .or_default()
                .push(installed_whole.search(query));
        }
        // Clear the library under another generation.
        let cleared_generation: u64 = 100 + round as u64;
        ops.push(WriteOp::Clear(cleared_generation));
        current.clear();
        let cleared_whole: SearchIndex = SearchIndex::new(1);
        for query in queries {
            allowed
                .entry(query.to_string())
                .or_default()
                .push(cleared_whole.search(query));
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
    assert!(
        parts.append(1, 0, prepare_batch(&base_names)),
        "the base library appends"
    );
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
                let mut seen: HashSet<usize> = HashSet::new();
                let mut snapshot_wholes: HashMap<usize, (Arc<IndexSnapshot>, SearchIndex)> =
                    HashMap::new();
                for iteration in 0..2_000_usize {
                    if reader_stop.load(Ordering::Acquire) {
                        break;
                    }
                    let query: &str = queries[(reader_index + iteration) % queries.len()];
                    // Load one snapshot and remember which snapshot this reader saw.
                    let snapshot: Arc<IndexSnapshot> =
                        Arc::clone(&*reader_parts.snapshot.load());
                    let snapshot_id: usize = Arc::as_ptr(&snapshot) as usize;
                    let _inserted_seen: bool = seen.insert(snapshot_id);
                    // Build the whole index of this very snapshot's parts once and keep it for comparison.
                    let snapshot_entry = match snapshot_wholes.entry(snapshot_id) {
                        std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
                        std::collections::hash_map::Entry::Vacant(entry) => {
                            let mut snapshot_names: Vec<String> =
                                Vec::with_capacity(snapshot.track_count);
                            for position in 0..snapshot.track_count {
                                snapshot_names.push(
                                    ResultView::path(&*snapshot, position).to_string()
                                );
                            }
                            let snapshot_whole: SearchIndex = whole_index_of(&snapshot_names);
                            assert_eq!(
                                snapshot.answers,
                                answers_for_parts(&snapshot),
                                "the loaded snapshot's answer map equals a recomputation from its parts"
                            );
                            entry.insert((Arc::clone(&snapshot), snapshot_whole))
                        }
                    };
                    // Compare the held answer from that snapshot with that snapshot's own whole index.
                    let snapshot_whole: &SearchIndex = &snapshot_entry.1;
                    let held_answer: SearchState = snapshot.search_held_answers(query);
                    assert_eq!(
                        held_answer,
                        snapshot_whole.search(query),
                        "the loaded snapshot's held answer matches its own parts' whole index for {query:?}"
                    );
                    // Also check the production search path only sees a published library's answer.
                    let state: SearchState = reader_parts.search(query);
                    let known: &Vec<SearchState> = &reader_allowed[query];
                    assert!(
                        known.contains(&state),
                        "a concurrent reader saw an answer that no whole index of a published library gives for {query:?}"
                    );
                    let _count: usize = reader_searches.fetch_add(1, Ordering::Relaxed);
                }
                return seen;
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
                apply_write_op(
                    writer_parts,
                    op,
                    &mut generation,
                    &mut track_count,
                    expected,
                );
                // Let readers run between publications so they observe more than one snapshot.
                std::thread::yield_now();
            }
            writer_stop.store(true, Ordering::Release);
        });
        writer.join().expect("the writer finishes");
        let mut observed_snapshots: HashSet<usize> = HashSet::new();
        for handle in handles {
            let seen: HashSet<usize> = handle.join().expect("a reader finishes");
            for snapshot_id in seen {
                observed_snapshots.insert(snapshot_id);
            }
        }
        assert!(
            observed_snapshots.len() > 1,
            "readers observed more than one snapshot (saw {})",
            observed_snapshots.len()
        );
    });
    assert!(
        searches.load(Ordering::Relaxed) > 0,
        "readers searched while the writer ran"
    );
    // The final snapshot after the last clear is an empty library under the last generation.
    assert_answers_match_parts(&parts, "after the concurrent writer finished");
}

// What: Builds names whose first characters are all distinct across several scripts.
// Why:  answers_for_parts must handle a library with thousands of first characters without quadratic lookup.
fn many_distinct_first_chars(count: usize) -> Vec<char> {
    // Ranges cover several scripts before the CJK range supplies the rest.
    const RANGES: &[(u32, u32)] = &[
        (0x0430, 0x04FF),
        (0x03B1, 0x03C9),
        (0x0531, 0x0587),
        (0x05D0, 0x05EA),
        (0x0627, 0x064A),
        (0x0905, 0x0939),
        (0x3041, 0x3096),
        (0x30A1, 0x30FA),
        (0x4E00, 0x9FFF),
    ];
    let mut characters: Vec<char> = Vec::with_capacity(count);
    let mut seen: HashSet<char> = HashSet::new();
    for (start, end) in RANGES {
        for code in *start..=*end {
            let Some(candidate) = char::from_u32(code) else {
                continue;
            };
            if candidate.is_whitespace()
                || crate::search_matcher::WORD_SEPARATORS.contains(&candidate)
            {
                continue;
            }
            let normalized: String =
                crate::search_matcher::normalize_for_search(&candidate.to_string());
            let mut normalized_chars = normalized.chars();
            let Some(single) = normalized_chars.next() else {
                continue;
            };
            if normalized_chars.next().is_some() || single != candidate {
                continue;
            }
            if seen.insert(candidate) {
                characters.push(candidate);
                if characters.len() == count {
                    return characters;
                }
            }
        }
    }
    return characters;
}

// What: Answers stay right for a library with many distinct first characters.
// Why:  answers_for_parts finds distinct characters in linear time and must keep every character's answer.
#[test]
fn answers_handle_many_distinct_first_characters() {
    let characters: Vec<char> = many_distinct_first_chars(1_500);
    assert_eq!(
        characters.len(),
        1_500,
        "the generated library has 1,500 distinct first characters"
    );
    let names: Vec<String> = characters
        .iter()
        .map(|character| return format!("Folder/{character}.flac"))
        .collect();
    let parts: SearchIndexParts = SearchIndexParts::new(1);
    let mut position: usize = 0;
    for chunk in names.chunks(250) {
        assert!(
            parts.append(1, position, prepare_batch(chunk)),
            "the many-character library appends at {position}"
        );
        position += chunk.len();
    }
    let snapshot: Arc<IndexSnapshot> = loaded_snapshot(&parts);
    assert_eq!(
        snapshot.answers.len(),
        characters.len(),
        "every distinct first character has an answer"
    );
    assert_answers_match_parts(&parts, "many distinct first characters");
    let whole: SearchIndex = whole_index_of(&names);
    for character in characters {
        let query: String = character.to_string();
        assert_eq!(
            parts.search(&query),
            whole.search(&query),
            "parts equal the whole index for generated first character {character:?}"
        );
    }
}

// What: Answers keep the best 500 of more than 500 matches and share an unchanged best list on append.
// Why:  The answer-holder tests must exercise the cap, the boundary pruning and the shared best list.
#[test]
fn answers_keep_the_best_five_hundred_and_share_an_unchanged_best_list() {
    let mut names: Vec<String> = Vec::with_capacity(620);
    for index in 0..620_usize {
        let title: String = format!("x{}", "a".repeat(index % 7));
        names.push(format!("Tie{index:03}/{title}.flac"));
    }
    let parts: SearchIndexParts = SearchIndexParts::new(1);
    let mut position: usize = 0;
    for chunk in names.chunks(123) {
        assert!(
            parts.append(1, position, prepare_batch(chunk)),
            "the many-match library appends at {position}"
        );
        position += chunk.len();
        assert_answers_match_parts(&parts, "building the many-match library");
    }
    let whole: SearchIndex = whole_index_of(&names);
    assert_all_first_characters_equal(&parts, &whole, "many matches in the whole library");
    let snapshot: Arc<IndexSnapshot> = loaded_snapshot(&parts);
    let answer = snapshot
        .character_answer('x')
        .expect("the many-match library has an x answer");
    assert_eq!(
        answer.matched,
        names.len(),
        "every generated name matches x"
    );
    assert_eq!(
        answer.best.len(),
        TRACK_KEEP,
        "the answer keeps the best 500 tracks"
    );
    let old_matched: usize = answer.matched;
    let old_best = Arc::clone(&answer.best);
    // Append long x titles that rank below the old last kept one.
    let late: Vec<String> = (0..9_usize)
        .map(|index| return format!("Late{index:02}/x{}.flac", "a".repeat(120 + index)))
        .collect();
    let mut after_names: Vec<String> = names.clone();
    after_names.extend(late.iter().cloned());
    let late_count: usize = late.len();
    assert!(
        parts.append(1, names.len(), prepare_batch(&late)),
        "the long-title append is accepted"
    );
    assert_answers_match_parts(&parts, "after the many-match append");
    let after_snapshot: Arc<IndexSnapshot> = loaded_snapshot(&parts);
    let after_answer = after_snapshot
        .character_answer('x')
        .expect("the appended library has an x answer");
    assert_eq!(
        after_answer.matched,
        old_matched + late_count,
        "the match count includes the appended long titles"
    );
    assert!(
        Arc::ptr_eq(&old_best, &after_answer.best),
        "an append with no better candidate shares the old best list"
    );
    let after_whole: SearchIndex = whole_index_of(&after_names);
    assert_all_first_characters_equal(&parts, &after_whole, "after the many-match append");
    // A path swap rebuilds the capped answers for the new tie order and matches every first character.
    let moved: Vec<String> = moved_folder_names(&after_names);
    assert!(
        parts.replace_paths(1, &moved),
        "the many-match path swap publishes"
    );
    assert_answers_match_parts(&parts, "after the many-match path swap");
    let moved_whole: SearchIndex = whole_index_of(&moved);
    assert_all_first_characters_equal(&parts, &moved_whole, "after the many-match path swap");
}

// What: Appended answers count only the tracks at or after the old track count when the last part grows.
// Why:  A rule that rebuilds the last part must not count its old names twice in the answer map.
#[test]
fn appended_answers_use_only_appended_tracks_when_the_last_part_grows() {
    let old_names: Vec<String> = vec!["Old/x.flac".to_string(), "Old/y.flac".to_string()];
    let new_names: Vec<String> = vec!["New/x.flac".to_string(), "New/xa.flac".to_string()];
    let mut combined: Vec<String> = old_names.clone();
    combined.extend(new_names.iter().cloned());
    let old_parts: SearchIndexParts = SearchIndexParts::new(1);
    assert!(
        old_parts.append(1, 0, prepare_batch(&old_names)),
        "the old library appends"
    );
    let old_snapshot: Arc<IndexSnapshot> = loaded_snapshot(&old_parts);
    // Build one grown part that holds the old names and the appended names together.
    let grown_part: Arc<Part> = Arc::new(Part::new(0, prepare_batch(&combined)));
    let mut grown_view: IndexSnapshot =
        IndexSnapshot::from_parts_base(1, vec![Arc::clone(&grown_part)]);
    grown_view.answers = answers_after_appended_tracks(
        &grown_view,
        &old_snapshot.answers,
        &grown_part,
        old_names.len(),
    );
    assert_eq!(
        grown_view.answers,
        answers_for_parts(&grown_view),
        "the grown part's answers count only the appended tracks"
    );
    let old_x = old_snapshot
        .character_answer('x')
        .expect("the old library has an x answer");
    let grown_x = grown_view
        .character_answer('x')
        .expect("the grown library has an x answer");
    assert_eq!(
        grown_x.matched,
        old_x.matched + 2,
        "only the two appended x tracks add to the old match count"
    );
    let grown_whole: SearchIndex = whole_index_of(&combined);
    for query in ["x", "y", "a"] {
        assert_eq!(
            grown_view.search_held_answers(query),
            grown_whole.search(query),
            "the grown library answers {query:?} as the whole index"
        );
    }
}
