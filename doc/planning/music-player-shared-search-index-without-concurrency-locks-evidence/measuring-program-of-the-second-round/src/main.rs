//! Measurement harness for the shapes of a shared Search index without concurrency locks.
//!
//! It includes the worktree's own source files by path (the Search index,
//! matcher,
//! results,
//! feed helpers,
//! worker lock helpers and scale generator),
//! with two small
//! stand-ins:
//! `track` carries only the field `search_results` reads,
//! and `track_entries` copies `track_title_for` and `file_name_of` verbatim from the
//! worktree file because the full module pulls unrelated UI modules.

#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/non_spacing_mark.rs"]
mod non_spacing_mark;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/folder_rail.rs"]
mod folder_rail;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/pagination.rs"]
mod pagination;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/search_matcher.rs"]
mod search_matcher;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/search_results.rs"]
mod search_results;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/search_index_batch.rs"]
mod search_index_batch;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/search_index_text.rs"]
mod search_index_text;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/search_index_top.rs"]
mod search_index_top;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/search_index_rank.rs"]
mod search_index_rank;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/search_index.rs"]
mod search_index;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/search_index_query.rs"]
mod search_index_query;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/scale_library_tests.rs"]
mod scale_library_tests;

/// Stand-in for `track::Track`:
/// only the field `search_results::search_library` reads.
mod track {
    pub struct Track {
        pub uri: String,
        pub display_path: String,
    }
}

/// `track_title_for` and `file_name_of` copied verbatim from the worktree's track_entries.rs.
mod track_entries {
    const TRACK_PATH_SEPARATOR: char = '/';
    const EXTENSION_SEPARATOR: char = '.';

    fn file_name_of(display_path: &str) -> &str {
        return match display_path.rsplit_once(TRACK_PATH_SEPARATOR) {
            Some((_, file_name)) => file_name,
            None => display_path,
        };
    }

    pub fn track_title_for(display_path: &str) -> String {
        let file_name = file_name_of(display_path);
        return match file_name.rfind(EXTENSION_SEPARATOR) {
            Some(dot_index) if dot_index > 0 => file_name[..dot_index].to_string(),
            _ => file_name.to_string(),
        };
    }
}

use std::collections::HashSet;
use std::hint::black_box;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::{Duration, Instant};

use crate::folder_rail::collation_key;
use crate::pagination::root_level_folder_label;
use crate::scale_library_tests::{SyntheticLibrary, build_library};
use crate::search_index::{
    FOLDER_BIT, ROOT_FOLDER_SLOT, SearchIndex, UNFILED,
};
use crate::search_index_batch::{PreparedBatch, folder_of, prepare_batch};
use crate::search_index_query::PARALLEL_SCAN_FROM;
use crate::search_index_rank::{Ranked, fast_tier};
use crate::search_index_top::{
    single_character_tracks, warm_characters,
};
use crate::search_matcher::{
    WORD_SEPARATORS, highlight_ranges_for_terms, search_terms, trim_kotlin_whitespace,
};
use crate::search_results::{
    SEARCH_RESULT_LIMIT, SearchResult, SearchResultKind, SearchState,
};
use crate::track_entries::track_title_for;

const BATCH: usize = 65_536;
const DESKTOP_BATCH: usize = 10_000;
const TRACKS: usize = 1_000_000;
const REPEATS: usize = 5;
const MERGE_REPEATS: usize = 3;

/// A duration in milliseconds.
fn millis(duration: Duration) -> f64 {
    return duration.as_secs_f64() * 1000.0;
}

fn print_ms(tag: &str, samples: &[Duration]) {
    let values: Vec<String> = samples.iter().map(|d| format!("{:.3}", millis(*d))).collect();
    println!("{tag}\t{}", values.join(","));
}

fn sorted_stats(samples: &[Duration]) -> (f64, f64, f64) {
    let mut values: Vec<f64> = samples.iter().map(|d| millis(*d)).collect();
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let median = values[values.len() / 2];
    return (values[0], median, values[values.len() - 1]);
}

fn print_summary(tag: &str, samples: &[Duration]) {
    let (min, median, max) = sorted_stats(samples);
    println!("SUMMARY\t{tag}\tcount={}\tmin={min:.3}\tmedian={median:.3}\tmax={max:.3}", samples.len());
}

fn library() -> SyntheticLibrary {
    return build_library(TRACKS / 1000, 1000);
}

fn build_whole(names: &[String], record_pushes: bool) -> (SearchIndex, Vec<Duration>, Vec<Duration>) {
    let mut index = SearchIndex::new(1);
    let path_bytes: usize = names.iter().map(String::len).sum();
    index.reserve(names.len(), path_bytes, path_bytes / 2);
    let mut full_pushes: Vec<Duration> = Vec::new();
    let mut remainder_pushes: Vec<Duration> = Vec::new();
    for chunk in names.chunks(BATCH) {
        let prepared: PreparedBatch = prepare_batch(chunk);
        let started = Instant::now();
        index.append(prepared);
        let elapsed = started.elapsed();
        if record_pushes {
            if chunk.len() == BATCH {
                full_pushes.push(elapsed);
            } else {
                remainder_pushes.push(elapsed);
            }
        }
    }
    return (index, full_pushes, remainder_pushes);
}

/// Eight-character query drawn from the middle of the library,
/// as the scale test does.
fn eight_char_query(names: &[String]) -> String {
    for name in names.iter().skip(names.len() / 2) {
        let title = track_title_for(name);
        if let Some(word) = title.split(' ').find(|word| return word.chars().count() >= 8) {
            return word.chars().take(8).collect();
        }
    }
    return "qzxjvkqz".to_string();
}

//region Parts search: the same matching and ordering across immutable 65,536-track parts
#[derive(Clone, Copy)]
struct GlobalCandidate {
    part: usize,
    ranked: Ranked,
}

struct KeyedGlobal {
    part: usize,
    ranked: Ranked,
    key: String,
    sort_path: String,
    is_track: bool,
    global_position: Option<u32>,
}

fn ordering_key(name: &str) -> String {
    if name.is_ascii() {
        return name.to_ascii_lowercase();
    }
    return collation_key(name);
}

fn candidate_name_path(parts: &[SearchIndex], candidate: GlobalCandidate) -> (String, String) {
    let part = &parts[candidate.part];
    let id = candidate.ranked.id;
    if id & FOLDER_BIT == 0 {
        let path = part.path(id as usize);
        return (track_title_for(path), path.to_string());
    }
    let slot = id & !FOLDER_BIT;
    let name = if slot == ROOT_FOLDER_SLOT {
        UNFILED.to_string()
    } else {
        match part.folder(slot as usize) {
            Some(record) => record.name.clone(),
            None => String::new(),
        }
    };
    return (name.clone(), name);
}

fn keyed_global(parts: &[SearchIndex], bases: &[u32], candidate: GlobalCandidate) -> KeyedGlobal {
    let (name, sort_path) = candidate_name_path(parts, candidate);
    let is_track = candidate.ranked.id & FOLDER_BIT == 0;
    let global_position = is_track.then_some(bases[candidate.part] + candidate.ranked.id);
    return KeyedGlobal {
        part: candidate.part,
        ranked: candidate.ranked,
        key: ordering_key(&name),
        sort_path,
        is_track,
        global_position,
    };
}

fn full_order_global(left: &KeyedGlobal, right: &KeyedGlobal) -> std::cmp::Ordering {
    let left_kind: bool = left.is_track;
    let right_kind: bool = right.is_track;
    let by_tier = left.ranked.tier.cmp(&right.ranked.tier);
    if by_tier != std::cmp::Ordering::Equal {
        return by_tier;
    }
    let by_length = left.ranked.nlen.cmp(&right.ranked.nlen);
    if by_length != std::cmp::Ordering::Equal {
        return by_length;
    }
    let by_key = left.key.cmp(&right.key);
    if by_key != std::cmp::Ordering::Equal {
        return by_key;
    }
    let by_path = left.sort_path.cmp(&right.sort_path);
    if by_path != std::cmp::Ordering::Equal {
        return by_path;
    }
    let by_kind = left_kind.cmp(&right_kind);
    if by_kind != std::cmp::Ordering::Equal {
        return by_kind;
    }
    return left.global_position.cmp(&right.global_position);
}

fn select_best_global(
    parts: &[SearchIndex],
    bases: &[u32],
    mut matched: Vec<GlobalCandidate>,
    keep: usize,
) -> Vec<GlobalCandidate> {
    if keep == 0 {
        return Vec::new();
    }
    let mut survivors: Vec<KeyedGlobal> = if matched.len() > keep {
        matched.select_nth_unstable_by_key(keep - 1, |c| (c.ranked.tier, c.ranked.nlen));
        let cut = (matched[keep - 1].ranked.tier, matched[keep - 1].ranked.nlen);
        let mut better: Vec<KeyedGlobal> = Vec::with_capacity(keep);
        let mut tied: Vec<KeyedGlobal> = Vec::new();
        for candidate in matched {
            let pair = (candidate.ranked.tier, candidate.ranked.nlen);
            if pair < cut {
                better.push(keyed_global(parts, bases, candidate));
            } else if pair == cut {
                tied.push(keyed_global(parts, bases, candidate));
            }
        }
        let places = keep - better.len();
        tied.sort_by(full_order_global);
        tied.truncate(places);
        better.extend(tied);
        better
    } else {
        let mut converted: Vec<KeyedGlobal> = Vec::with_capacity(matched.len());
        for candidate in matched {
            converted.push(keyed_global(parts, bases, candidate));
        }
        converted
    };
    survivors.sort_by(full_order_global);
    let mut best: Vec<GlobalCandidate> = Vec::with_capacity(survivors.len());
    for entry in survivors {
        best.push(GlobalCandidate {
            part: entry.part,
            ranked: entry.ranked,
        });
    }
    return best;
}

fn parent_context_for(display_path: &str) -> Option<String> {
    let parent: &str = match display_path.rsplit_once('/') {
        Some((parent_path, _file_name)) => parent_path,
        None => "",
    };
    if parent.is_empty() {
        return None;
    }
    return Some(parent.to_string());
}

fn result_for_global(
    parts: &[SearchIndex],
    bases: &[u32],
    candidate: GlobalCandidate,
    terms: &[String],
) -> SearchResult {
    let tier = i32::from(candidate.ranked.tier);
    let id = candidate.ranked.id;
    if id & FOLDER_BIT != 0 {
        let slot = id & !FOLDER_BIT;
        let name: String = if slot == ROOT_FOLDER_SLOT {
            UNFILED.to_string()
        } else {
            match parts[candidate.part].folder(slot as usize) {
                Some(record) => record.name.clone(),
                None => UNFILED.to_string(),
            }
        };
        return SearchResult {
            kind: SearchResultKind::Folder,
            name_highlights: highlight_ranges_for_terms(&name, terms),
            folder_name: name.clone(),
            name,
            parent_context: None,
            index_in_library: None,
            tier,
            parent_highlights: Vec::new(),
        };
    }
    let part = &parts[candidate.part];
    let path = part.path(id as usize);
    let title = track_title_for(path);
    let parent_context = parent_context_for(path);
    let parent_highlights = match &parent_context {
        Some(parent_path) => highlight_ranges_for_terms(parent_path, terms),
        None => Vec::new(),
    };
    let (top_folder, segments) = folder_of(path);
    let folder_name = match top_folder {
        Some(name) if segments >= 2 => name.to_string(),
        _ => root_level_folder_label(path),
    };
    let position = bases[candidate.part] as usize + id as usize;
    return SearchResult {
        kind: SearchResultKind::Track,
        name_highlights: highlight_ranges_for_terms(&title, terms),
        name: title,
        parent_context,
        index_in_library: Some(position),
        folder_name,
        tier,
        parent_highlights,
    };
}

fn bucket_chunk(term: &str) -> Vec<char> {
    let mut chunk: Vec<char> = Vec::new();
    for character in term.chars() {
        if WORD_SEPARATORS.contains(&character) || chunk.len() == 2 {
            break;
        }
        chunk.push(character);
    }
    return chunk;
}

fn parts_search(parts: &[SearchIndex], bases: &[u32], query: &str) -> SearchState {
    return parts_search_with(parts, bases, query, false);
}

fn parts_search_parallel(parts: &[SearchIndex], bases: &[u32], query: &str) -> SearchState {
    return parts_search_with(parts, bases, query, true);
}

fn parts_search_with(
    parts: &[SearchIndex],
    bases: &[u32],
    query: &str,
    parallel: bool,
) -> SearchState {
    let terms: Vec<String> = search_terms(query);
    if terms.is_empty() {
        return SearchState::EmptyQuery;
    }
    let total_tracks: usize = parts.iter().map(SearchIndex::track_count).sum();
    if total_tracks == 0 {
        return SearchState::EmptyInventory;
    }
    let joined: String = terms.join(" ");
    let mut candidates: Vec<GlobalCandidate> = Vec::new();
    let track_total: usize;
    let single_character = match terms.as_slice() {
        [only] => {
            let mut chars = only.chars();
            match (chars.next(), chars.next()) {
                (Some(character), None) if !WORD_SEPARATORS.contains(&character) => Some(character),
                _ => None,
            }
        }
        _ => None,
    };
    if let Some(character) = single_character {
        let mut matched_total: usize = 0;
        for (part_index, part) in parts.iter().enumerate() {
            let (best, matched) = single_character_tracks(part, character);
            matched_total += matched;
            for ranked in best {
                candidates.push(GlobalCandidate { part: part_index, ranked });
            }
        }
        track_total = matched_total;
    } else {
        let mut best_bucket: Option<(Vec<char>, usize)> = None;
        for term in &terms {
            let chunk = bucket_chunk(term);
            if chunk.is_empty() {
                continue;
            }
            let length: usize = parts
                .iter()
                .map(|part| match chunk.as_slice() {
                    [only] => part.bucket_first(*only).len(),
                    [first, second, ..] => part.bucket_pair((*first, *second)).len(),
                    [] => 0,
                })
                .sum();
            let shorter = match &best_bucket {
                Some((_, current)) => length < *current,
                None => true,
            };
            if shorter {
                best_bucket = Some((chunk, length));
            }
        }
        let mut matched_total: usize = 0;
        match best_bucket {
            Some((chunk, bucket_len)) => {
                if parallel && bucket_len >= PARALLEL_SCAN_FROM {
                    let workers: usize = 4.min(parts.len().max(1));
                    let group_size: usize = parts.len().div_ceil(workers).max(1);
                    let mut partials: Vec<(Vec<GlobalCandidate>, usize)> = Vec::new();
                    thread::scope(|scope| {
                        let mut handles: Vec<std::thread::ScopedJoinHandle<'_, (Vec<GlobalCandidate>, usize)>> = Vec::new();
                        for part_start in (0..parts.len()).step_by(group_size) {
                            let part_end: usize = (part_start + group_size).min(parts.len());
                            let chunk_ref: &[char] = chunk.as_slice();
                            let terms_ref: &[String] = terms.as_slice();
                            let joined_ref: &str = joined.as_str();
                            let parts_ref: &[SearchIndex] = parts;
                            handles.push(scope.spawn(move || -> (Vec<GlobalCandidate>, usize) {
                                let mut local: Vec<GlobalCandidate> = Vec::new();
                                let mut local_matched: usize = 0;
                                for part_index in part_start..part_end {
                                    let part: &SearchIndex = &parts_ref[part_index];
                                    let members: &[u32] = match chunk_ref {
                                        [only] => part.bucket_first(*only),
                                        [first, second, ..] => part.bucket_pair((*first, *second)),
                                        [] => &[],
                                    };
                                    for member in members {
                                        let position = *member as usize;
                                        if let Some(tier) = fast_tier(part.norm(position), terms_ref, joined_ref) {
                                            local.push(GlobalCandidate {
                                                part: part_index,
                                                ranked: Ranked {
                                                    tier,
                                                    nlen: part.nlen(position),
                                                    id: *member,
                                                },
                                            });
                                            local_matched += 1;
                                        }
                                    }
                                }
                                return (local, local_matched);
                            }));
                        }
                        for handle in handles {
                            partials.push(handle.join().expect("part scan worker joins"));
                        }
                    });
                    for (mut local, local_matched) in partials {
                        candidates.append(&mut local);
                        matched_total += local_matched;
                    }
                } else {
                    for (part_index, part) in parts.iter().enumerate() {
                        let members: &[u32] = match chunk.as_slice() {
                            [only] => part.bucket_first(*only),
                            [first, second, ..] => part.bucket_pair((*first, *second)),
                            [] => &[],
                        };
                        for member in members {
                            let position = *member as usize;
                            if let Some(tier) = fast_tier(part.norm(position), &terms, &joined) {
                                candidates.push(GlobalCandidate {
                                    part: part_index,
                                    ranked: Ranked {
                                        tier,
                                        nlen: part.nlen(position),
                                        id: *member,
                                    },
                                });
                                matched_total += 1;
                            }
                        }
                    }
                }
            }
            None => {
                for (part_index, part) in parts.iter().enumerate() {
                    for position in 0..part.track_count() {
                        if let Some(tier) = fast_tier(part.norm(position), &terms, &joined) {
                            candidates.push(GlobalCandidate {
                                part: part_index,
                                ranked: Ranked {
                                    tier,
                                    nlen: part.nlen(position),
                                    id: position as u32,
                                },
                            });
                            matched_total += 1;
                        }
                    }
                }
            }
        }
        track_total = matched_total;
    }
    let mut seen_folders: HashSet<String> = HashSet::new();
    let mut folder_candidates: Vec<GlobalCandidate> = Vec::new();
    let mut root_group_added = false;
    for (part_index, part) in parts.iter().enumerate() {
        for slot in part.listed_folders() {
            let Some(record) = part.folder(slot) else { continue };
            if seen_folders.contains(&record.name) {
                continue;
            }
            seen_folders.insert(record.name.clone());
            if let Some(tier) = fast_tier(&record.norm, &terms, &joined) {
                folder_candidates.push(GlobalCandidate {
                    part: part_index,
                    ranked: Ranked {
                        tier,
                        nlen: record.nlen,
                        id: FOLDER_BIT | slot as u32,
                    },
                });
            }
        }
        if part.root_group_listed() && !root_group_added {
            root_group_added = true;
            if let Some(tier) = fast_tier("unfiled", &terms, &joined) {
                folder_candidates.push(GlobalCandidate {
                    part: part_index,
                    ranked: Ranked {
                        tier,
                        nlen: 7,
                        id: FOLDER_BIT | ROOT_FOLDER_SLOT,
                    },
                });
            }
        }
    }
    let folder_total = folder_candidates.len();
    let total = track_total + folder_total;
    if total == 0 {
        return SearchState::NoMatch(trim_kotlin_whitespace(query).to_string());
    }
    candidates.extend(folder_candidates);
    let best = select_best_global(parts, bases, candidates, SEARCH_RESULT_LIMIT);
    let mut items: Vec<SearchResult> = Vec::with_capacity(best.len());
    for candidate in best {
        items.push(result_for_global(parts, bases, candidate, &terms));
    }
    return SearchState::Results {
        items,
        truncated: total > SEARCH_RESULT_LIMIT,
    };
}
//endregion

fn result_count(state: &SearchState) -> usize {
    return match state {
        SearchState::Results { items, .. } => items.len(),
        _ => 0,
    };
}

fn build_parts_with_batch(names: &[String], batch: usize) -> (Vec<SearchIndex>, Vec<u32>) {
    let mut parts: Vec<SearchIndex> = Vec::new();
    let mut bases: Vec<u32> = Vec::new();
    let mut base: u32 = 0;
    for chunk in names.chunks(batch) {
        let mut part = SearchIndex::new(1);
        let path_bytes: usize = chunk.iter().map(String::len).sum();
        part.reserve(chunk.len(), path_bytes, path_bytes / 2);
        part.append(prepare_batch(chunk));
        parts.push(part);
        bases.push(base);
        base += chunk.len() as u32;
    }
    return (parts, bases);
}

fn build_parts(names: &[String]) -> (Vec<SearchIndex>, Vec<u32>) {
    return build_parts_with_batch(names, BATCH);
}

fn parts_heap_bytes(parts: &[SearchIndex]) -> usize {
    return parts.iter().map(SearchIndex::heap_bytes).sum();
}

fn merge_parts(parts: &[SearchIndex]) -> (SearchIndex, Duration) {
    let started = Instant::now();
    let total_tracks: usize = parts.iter().map(SearchIndex::track_count).sum();
    let total_path_bytes: usize = parts
        .iter()
        .map(|part| {
            let mut bytes: usize = 0;
            for position in 0..part.track_count() {
                bytes += part.path(position).len();
            }
            return bytes;
        })
        .sum();
    let mut merged = SearchIndex::new(1);
    merged.reserve(total_tracks, total_path_bytes, total_path_bytes / 2);
    let mut chunk: Vec<String> = Vec::with_capacity(BATCH);
    for part in parts {
        for position in 0..part.track_count() {
            chunk.push(part.path(position).to_string());
            if chunk.len() == BATCH {
                merged.append(prepare_batch(&chunk));
                chunk.clear();
            }
        }
    }
    if !chunk.is_empty() {
        merged.append(prepare_batch(&chunk));
    }
    return (merged, started.elapsed());
}

fn measure_index_search(
    prefix: &str,
    index: &SearchIndex,
    queries: &[(&str, &str)],
) {
    let cold_started = Instant::now();
    let cold_state = index.search("k");
    println!(
        "COLD\t{prefix}_search_k_ms={:.3}\trows={}",
        millis(cold_started.elapsed()),
        result_count(&cold_state)
    );
    black_box(cold_state);
    let mut k_warm: Vec<Duration> = Vec::new();
    for _ in 0..REPEATS {
        let started = Instant::now();
        let state = index.search("k");
        k_warm.push(started.elapsed());
        black_box(state);
    }
    print_ms(&format!("{}_SEARCH_K_WARM_MS", prefix.to_uppercase()), &k_warm);
    print_summary(&format!("{prefix}_search_k_warm"), &k_warm);
    for (label, query) in queries {
        let mut samples: Vec<Duration> = Vec::new();
        let mut last_state: Option<SearchState> = None;
        for _ in 0..REPEATS {
            let started = Instant::now();
            let state = index.search(query);
            samples.push(started.elapsed());
            last_state = Some(black_box(state));
        }
        print_ms(
            &format!("{}_SEARCH_{}_MS", prefix.to_uppercase(), label.to_uppercase()),
            &samples,
        );
        print_summary(&format!("{prefix}_search_{label}"), &samples);
        println!(
            "INFO\t{prefix}_search_{label}_rows={}",
            last_state.as_ref().map_or(0, result_count)
        );
    }
}

enum OwnerCommand {
    Search { query: String, reply: mpsc::Sender<(Duration, SearchState)> },
    Stop,
}

fn start_owner(
    index: SearchIndex,
    ready: mpsc::Sender<()>,
) -> (mpsc::Sender<OwnerCommand>, thread::JoinHandle<SearchIndex>) {
    let (sender, receiver) = mpsc::channel::<OwnerCommand>();
    let handle = thread::spawn(move || {
        let mut index = index;
        let _ = ready.send(());
        while let Ok(command) = receiver.recv() {
            match command {
                OwnerCommand::Search { query, reply } => {
                    let compute_started = Instant::now();
                    let state = index.search(&query);
                    let compute = compute_started.elapsed();
                    let _ = reply.send((compute, state));
                }
                OwnerCommand::Stop => break,
            }
        }
        return index;
    });
    return (sender, handle);
}

fn owner_search(
    sender: &mpsc::Sender<OwnerCommand>,
    query: &str,
) -> (Duration, Duration, SearchState) {
    let started = Instant::now();
    let (reply_sender, reply_receiver) = mpsc::channel::<(Duration, SearchState)>();
    sender
        .send(OwnerCommand::Search {
            query: query.to_string(),
            reply: reply_sender,
        })
        .expect("owner receives search");
    let (compute, state) = reply_receiver.recv().expect("owner replies");
    return (started.elapsed(), compute, state);
}

fn stop_owner(
    sender: mpsc::Sender<OwnerCommand>,
    handle: thread::JoinHandle<SearchIndex>,
) -> SearchIndex {
    sender.send(OwnerCommand::Stop).expect("owner stops");
    return handle.join().expect("owner joins");
}

fn warm_one_step(index: &SearchIndex) -> bool {
    return match warm_characters(index).first() {
        Some(character) => {
            index.warm(*character);
            true
        }
        None => false,
    };
}

fn timed<T>(mut run: impl FnMut() -> T) -> Duration {
    let started = Instant::now();
    let value = run();
    let elapsed = started.elapsed();
    black_box(value);
    return elapsed;
}

fn print_pair(
    control_tag: &str,
    test_tag: &str,
    control: &[Duration],
    test: &[Duration],
) {
    print_ms(control_tag, control);
    print_summary(control_tag, control);
    print_ms(test_tag, test);
    print_summary(test_tag, test);
    let ratios: Vec<String> = control
        .iter()
        .zip(test.iter())
        .map(|(c, t)| format!("{:.4}", t.as_secs_f64() / c.as_secs_f64()))
        .collect();
    println!("RATIO\t{test_tag}_over_{control_tag}\t{}", ratios.join(","));
    let diffs: Vec<String> = control
        .iter()
        .zip(test.iter())
        .map(|(c, t)| format!("{:.3}", millis(*t) - millis(*c)))
        .collect();
    println!("DIFF\t{test_tag}_minus_{control_tag}\t{}", diffs.join(","));
}

fn measure_parts_pair(
    prefix: &str,
    whole: &SearchIndex,
    parts: &[SearchIndex],
    bases: &[u32],
    queries: &[(&str, &str)],
) {
    for (label, query) in queries {
        let mut control: Vec<Duration> = Vec::new();
        let mut test: Vec<Duration> = Vec::new();
        for repeat in 0..REPEATS {
            if repeat % 2 == 0 {
                control.push(timed(|| whole.search(query)));
                test.push(timed(|| parts_search_parallel(parts, bases, query)));
            } else {
                test.push(timed(|| parts_search_parallel(parts, bases, query)));
                control.push(timed(|| whole.search(query)));
            }
        }
        print_pair(
            &format!("{prefix}_CONTROL_{}_MS", label.to_uppercase()),
            &format!("{prefix}_{}_MS", label.to_uppercase()),
            &control,
            &test,
        );
    }
}

fn measure_merged_pair(
    prefix: &str,
    whole: &SearchIndex,
    merged: &SearchIndex,
    queries: &[(&str, &str)],
) {
    for (label, query) in queries {
        let mut control: Vec<Duration> = Vec::new();
        let mut test: Vec<Duration> = Vec::new();
        for repeat in 0..REPEATS {
            if repeat % 2 == 0 {
                control.push(timed(|| whole.search(query)));
                test.push(timed(|| merged.search(query)));
            } else {
                test.push(timed(|| merged.search(query)));
                control.push(timed(|| whole.search(query)));
            }
        }
        print_pair(
            &format!("{prefix}_CONTROL_{}_MS", label.to_uppercase()),
            &format!("{prefix}_{}_MS", label.to_uppercase()),
            &control,
            &test,
        );
    }
}

fn main() {
    let started_all = Instant::now();
    let library = library();
    let names: &[String] = &library.names;
    let eight = eight_char_query(names);
    println!("INFO\tnames={}\teight_char_query={eight}", names.len());

    let (whole, _pushes, _remainder) = build_whole(names, false);
    println!("INFO\twhole_heap_bytes={}\twhole_track_count={}", whole.heap_bytes(), whole.track_count());

    // The first unchanged arm: run-to-run spread of the whole index against itself for `ka`.
    let mut baseline: Vec<Duration> = Vec::new();
    for _ in 0..REPEATS {
        baseline.push(timed(|| whole.search("ka")));
    }
    print_ms("RESUME_BASELINE_WHOLE_KA_MS", &baseline);
    print_summary("resume_baseline_whole_ka", &baseline);

    let queries: Vec<(&str, &str)> = vec![
        ("k", "k"),
        ("ka", "ka"),
        ("kal", "kal"),
        ("eight", eight.as_str()),
        ("no_match", "qzxjvk"),
    ];

    // Parts parallel: 16 parts of 65,536 names.
    let (parts16, bases16) = build_parts_with_batch(names, BATCH);
    let cold_control = timed(|| whole.search("k"));
    let cold_test = timed(|| parts_search_parallel(&parts16, &bases16, "k"));
    println!("COLD2\twhole_for_parts16_k_ms={:.3}", millis(cold_control));
    println!("COLD2\tparts16_k_ms={:.3}", millis(cold_test));
    measure_parts_pair("PARTS16", &whole, &parts16, &bases16, &queries);
    let parts16_heap = parts_heap_bytes(&parts16);
    println!("INFO\tparts16_count={}\tparts16_heap_bytes={parts16_heap}", parts16.len());

    // Merge 16 parts into one whole index while both exist.
    let mut merge16_times: Vec<Duration> = Vec::new();
    let mut merged16_option: Option<SearchIndex> = None;
    for _ in 0..MERGE_REPEATS {
        let (fresh, elapsed) = merge_parts(&parts16);
        merge16_times.push(elapsed);
        merged16_option = Some(fresh);
    }
    print_ms("MERGE16_TIME_MS", &merge16_times);
    print_summary("merge16_time", &merge16_times);
    let merged16 = merged16_option.expect("merged16 built");
    let merged16_heap = merged16.heap_bytes();
    println!(
        "MERGE\tlabel=merge16\tparts_count={}\tparts_heap_bytes={}\tmerged_heap_bytes={}\tboth_heap_bytes={}",
        parts16.len(),
        parts16_heap,
        merged16_heap,
        parts16_heap + merged16_heap
    );
    let merged16_cold = timed(|| merged16.search("k"));
    println!("COLD2\tmerged16_k_ms={:.3}", millis(merged16_cold));
    measure_merged_pair("MERGED16", &whole, &merged16, &queries);
    drop(merged16);
    drop(parts16);

    // Parts at the desktop feed batch size: 10,000 names, 100 parts.
    let (whole_cold100, _p2, _r2) = build_whole(names, false);
    let (parts100, bases100) = build_parts_with_batch(names, DESKTOP_BATCH);
    let cold100_control = timed(|| whole_cold100.search("k"));
    let cold100_test = timed(|| parts_search_parallel(&parts100, &bases100, "k"));
    println!("COLD2\twhole_for_parts100_k_ms={:.3}", millis(cold100_control));
    println!("COLD2\tparts100_k_ms={:.3}", millis(cold100_test));
    drop(whole_cold100);
    measure_parts_pair("PARTS100", &whole, &parts100, &bases100, &queries);
    let parts100_heap = parts_heap_bytes(&parts100);
    println!("INFO\tparts100_count={}\tparts100_heap_bytes={parts100_heap}", parts100.len());

    // Merge 100 parts into one whole index while both exist.
    let mut merge100_times: Vec<Duration> = Vec::new();
    let mut merged100_option: Option<SearchIndex> = None;
    for _ in 0..MERGE_REPEATS {
        let (fresh, elapsed) = merge_parts(&parts100);
        merge100_times.push(elapsed);
        merged100_option = Some(fresh);
    }
    print_ms("MERGE100_TIME_MS", &merge100_times);
    print_summary("merge100_time", &merge100_times);
    let merged100 = merged100_option.expect("merged100 built");
    let merged100_heap = merged100.heap_bytes();
    println!(
        "MERGE\tlabel=merge100\tparts_count={}\tparts_heap_bytes={}\tmerged_heap_bytes={}\tboth_heap_bytes={}",
        parts100.len(),
        parts100_heap,
        merged100_heap,
        parts100_heap + merged100_heap
    );
    let merged100_cold = timed(|| merged100.search("k"));
    println!("COLD2\tmerged100_k_ms={:.3}", millis(merged100_cold));
    measure_merged_pair("MERGED100", &whole, &merged100, &queries);
    drop(merged100);
    drop(parts100);

    // Owner-thread message round trip against direct calls on the same whole index.
    for (label, query) in &queries {
        let mut samples: Vec<Duration> = Vec::new();
        for _ in 0..REPEATS {
            samples.push(timed(|| whole.search(query)));
        }
        print_ms(&format!("OWNER_DIRECT_BEFORE_{}_MS", label.to_uppercase()), &samples);
        print_summary(&format!("owner_direct_before_{label}"), &samples);
    }
    let (ready_tx, ready_rx) = mpsc::channel::<()>();
    let (owner_tx, owner_handle) = start_owner(whole, ready_tx);
    let _ = ready_rx.recv();
    for (label, query) in &queries {
        let mut roundtrips: Vec<Duration> = Vec::new();
        let mut computes: Vec<Duration> = Vec::new();
        let mut overheads: Vec<Duration> = Vec::new();
        for _ in 0..REPEATS {
            let (roundtrip, compute, state) = owner_search(&owner_tx, query);
            black_box(state);
            roundtrips.push(roundtrip);
            computes.push(compute);
            overheads.push(roundtrip.saturating_sub(compute));
        }
        print_ms(&format!("OWNER_REMOTE_ROUNDTRIP_{}_MS", label.to_uppercase()), &roundtrips);
        print_summary(&format!("owner_remote_roundtrip_{label}"), &roundtrips);
        print_ms(&format!("OWNER_OWNER_COMPUTE_{}_MS", label.to_uppercase()), &computes);
        print_summary(&format!("owner_owner_compute_{label}"), &computes);
        print_ms(&format!("OWNER_OVERHEAD_{}_MS", label.to_uppercase()), &overheads);
        print_summary(&format!("owner_overhead_{label}"), &overheads);
        let ratios: Vec<String> = roundtrips
            .iter()
            .zip(computes.iter())
            .map(|(r, c)| format!("{:.4}", r.as_secs_f64() / c.as_secs_f64()))
            .collect();
        println!(
            "RATIO\tOWNER_REMOTE_ROUNDTRIP_{}_MS_over_OWNER_OWNER_COMPUTE_{}_MS\t{}",
            label.to_uppercase(),
            label.to_uppercase(),
            ratios.join(",")
        );
    }
    let whole = stop_owner(owner_tx, owner_handle);
    for (label, query) in &queries {
        let mut samples: Vec<Duration> = Vec::new();
        for _ in 0..REPEATS {
            samples.push(timed(|| whole.search(query)));
        }
        print_ms(&format!("OWNER_DIRECT_AFTER_{}_MS", label.to_uppercase()), &samples);
        print_summary(&format!("owner_direct_after_{label}"), &samples);
    }
    drop(whole);

    // Cold single-character owner round trip on two fresh indexes built the same way.
    let (cold_direct_index, _p4, _r4) = build_whole(names, false);
    let (cold_remote_index, _p5, _r5) = build_whole(names, false);
    let cold_direct = timed(|| cold_direct_index.search("k"));
    let (ready_tx, ready_rx) = mpsc::channel::<()>();
    let (owner_tx, owner_handle) = start_owner(cold_remote_index, ready_tx);
    let _ = ready_rx.recv();
    let (cold_remote, cold_compute, cold_state) = owner_search(&owner_tx, "k");
    black_box(cold_state);
    let _returned = stop_owner(owner_tx, owner_handle);
    println!("COLD2\towner_direct_k_ms={:.3}", millis(cold_direct));
    println!("COLD2\towner_remote_k_ms={:.3}", millis(cold_remote));
    println!("COLD2\towner_remote_compute_k_ms={:.3}", millis(cold_compute));

    println!("INFO\ttotal_wall_ms={:.3}", millis(started_all.elapsed()));
}
