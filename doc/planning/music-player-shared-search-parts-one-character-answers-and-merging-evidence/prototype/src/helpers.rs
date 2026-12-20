//! Shared fixtures and helpers for the measurement scenarios.

/// Import an item used by this module.
use std::collections::HashMap;
/// Import an item used by this module.
use std::sync::Arc;
/// Import an item used by this module.
use std::time::Instant;

/// Import an item used by this module.
use crate::reporting::line;
/// Import an item used by this module.
use crate::scale_library_tests::build_library;
/// Import an item used by this module.
use crate::search_index::SearchIndex;
/// Import an item used by this module.
use crate::search_index_batch::prepare_batch;
/// Import an item used by this module.
use crate::search_results::SearchState;
/// Import an item used by this module.
use crate::track_entries::track_title_for;
/// Import an item used by this module.
use crate::variants::{
    ProtoPart,
    ProtoSnapshot,
};

/// Size of the generated million-track library.
pub const RUN_TRACKS: usize = 1_000_000;
/// Size of the extra batch appended after a warmed cache.
pub const EXTRA_TRACKS: usize = 10_000;
/// Size of the generated owner-scale library (41 artists of 100 tracks).
pub const SMALL_TRACKS: usize = 4_100;
/// Repeats for timed search pairs.
pub const REPEATS: usize = 5;
/// Repeats for timed append pairs.
pub const APPEND_REPEATS: usize = 3;
/// Fanout of the size-tier merge rule.
pub const TIER_FANOUT: usize = 4;

/// Generate the million-track library from the desktop scale generator.
pub fn million_names() -> Vec<String> {
    let library = build_library(1000, 1000);
    assert_eq!(library.names.len(), RUN_TRACKS, "one million generated names");
    return library.names;
}

/// Generate an extra batch of ten thousand names.
pub fn extra_names() -> Vec<String> {
    let library = build_library(100, 100);
    assert_eq!(library.names.len(), EXTRA_TRACKS, "ten thousand extra names");
    return library.names;
}

/// Generate the owner-scale library of 4,100 names.
pub fn small_names() -> Vec<String> {
    let library = build_library(41, 100);
    assert_eq!(library.names.len(), SMALL_TRACKS, "4,100 generated names");
    return library.names;
}

/// Warm every first character on a whole index and return milliseconds.
pub fn warm_whole_characters(whole: &SearchIndex, chars: &[char]) -> f64 {
    let started: Instant = Instant::now();
    for character in chars {
        whole.warm(*character);
    }
    return started.elapsed().as_secs_f64() * 1000.0;
}

/// Eight-character query drawn from the middle of the library.
pub fn eight_char_query(names: &[String]) -> String {
    for name in names.iter().skip(names.len() / 2) {
        let title: String = track_title_for(name);
        for word in title.split(' ') {
            if word.chars().count() >= 8 {
                return word.chars().take(8).collect();
            }
        }
    }
    return "qzxjvkqz".to_string();
}

/// A folder-name query drawn from the first path with a top-level folder.
pub fn folder_query(names: &[String]) -> String {
    for name in names {
        if let Some((folder, _rest)) = name.split_once('/') {
            let trimmed: &str = folder.trim_start_matches("./");
            if !trimmed.is_empty() && trimmed != "." && trimmed != ".." {
                return trimmed.to_string();
            }
        }
    }
    return "album".to_string();
}

/// The query list every equality check uses.
pub fn query_list(names: &[String]) -> Vec<String> {
    return vec![
        "k".to_string(),
        "ka".to_string(),
        "kal".to_string(),
        eight_char_query(names),
        "qzxjvk".to_string(),
        folder_query(names),
    ];
}

/// Build a whole index from names in 65,536-name batches.
pub fn whole_index_of(names: &[String]) -> SearchIndex {
    let mut index: SearchIndex = SearchIndex::new(1);
    let path_bytes: usize = names.iter().map(String::len).sum();
    index.reserve(names.len(), path_bytes, path_bytes / 2);
    for chunk in names.chunks(65_536) {
        index.append(prepare_batch(chunk));
    }
    return index;
}

/// Precompute the whole-index answer for every query.
pub fn expected_states(
    whole: &SearchIndex,
    queries: &[String],
) -> HashMap<String, SearchState> {
    let mut states: HashMap<String, SearchState> = HashMap::new();
    for query in queries {
        states.insert(query.clone(), whole.search(query));
    }
    return states;
}

/// Split names into `parts_count` near-equal contiguous parts and build a part-carried snapshot.
pub fn snapshot_with_parts(
    names: &[String],
    parts_count: usize,
    with_answers: bool,
    generation: u64,
) -> (ProtoSnapshot, Vec<f64>, Vec<usize>) {
    let chunk_size: usize = names.len().div_ceil(parts_count);
    let mut snapshot: ProtoSnapshot = ProtoSnapshot::empty(generation);
    let mut append_ms: Vec<f64> = Vec::new();
    let mut part_sizes: Vec<usize> = Vec::new();
    let mut position: usize = 0;
    for chunk in names.chunks(chunk_size) {
        if position >= names.len() {
            break;
        }
        let batch = prepare_batch(chunk);
        let started: Instant = Instant::now();
        let part: Arc<ProtoPart> = Arc::new(ProtoPart::from_batch(position, batch, with_answers));
        let next: ProtoSnapshot = snapshot.with_part(Arc::clone(&part));
        append_ms.push(started.elapsed().as_secs_f64() * 1000.0);
        snapshot = next;
        position += chunk.len();
        part_sizes.push(chunk.len());
    }
    assert_eq!(position, names.len(), "all names are in parts");
    assert_eq!(snapshot.parts.len(), parts_count, "snapshot has the requested part count");
    return (snapshot, append_ms, part_sizes);
}

/// Time one search expression and return its milliseconds and state.
/// What:
/// `timed_search!` is a macro so no closure is passed to a timing function.
/// Why:
/// the repository's closure lint refuses closures whose callee does not keep them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [ms, state] = timedSearch(() => index.search(query));
/// ```
#[macro_export]
macro_rules! timed_search {
    ($call:expr) => {{
        let started: std::time::Instant = std::time::Instant::now();
        let state: crate::search_results::SearchState = std::hint::black_box($call);
        let ms: f64 = started.elapsed().as_secs_f64() * 1000.0;
        (ms, state)
    }};
}

/// Log an equality check line once per arm and query set.
pub fn log_equality(
    mode: &str,
    run: usize,
    arm: &str,
    parts: &str,
    queries: &[String],
) {
    let joined: String = queries.join(",");
    line( "EQUALITY", &[ ("mode", mode.to_string()), ("run", run.to_string()), ("arm", arm.to_string()), ("parts", parts.to_string()), ("queries", joined), ("ok", "true".to_string()), ], );
}
