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

#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/non_spacing_mark.rs"]
mod non_spacing_mark;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/folder_rail.rs"]
mod folder_rail;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/pagination.rs"]
mod pagination;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/search_matcher.rs"]
mod search_matcher;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/search_results.rs"]
mod search_results;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/search_index_batch.rs"]
mod search_index_batch;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/search_index_text.rs"]
mod search_index_text;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/search_index_top.rs"]
mod search_index_top;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/search_index_rank.rs"]
mod search_index_rank;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/search_index.rs"]
mod search_index;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/search_index_query.rs"]
mod search_index_query;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/scale_library_tests.rs"]
mod scale_library_tests;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/search_stream.rs"]
mod search_stream;
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/search_worker.rs"]
mod search_worker;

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
use crate::search_worker::{Request, Shared, read_index, write_when_free};
use crate::track_entries::track_title_for;

const BATCH: usize = 65_536;
const TRACKS: usize = 1_000_000;
const REPEATS: usize = 5;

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
            Some((chunk, _)) => {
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

fn build_parts(names: &[String]) -> (Vec<SearchIndex>, Vec<u32>) {
    let mut parts: Vec<SearchIndex> = Vec::new();
    let mut bases: Vec<u32> = Vec::new();
    let mut base: u32 = 0;
    for chunk in names.chunks(BATCH) {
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

fn warm_one_step(index: &SearchIndex) -> bool {
    return match warm_characters(index).first() {
        Some(character) => {
            index.warm(*character);
            true
        }
        None => false,
    };
}

fn main() {
    let started_all = Instant::now();
    let library = library();
    let names: &[String] = &library.names;
    println!("INFO\tnames={}\tparts={}", names.len(), names.len().div_ceil(BATCH));

    // Build the whole index, timing each prepared batch push.
    let (index, full_pushes, remainder_pushes) = build_whole(names, true);
    print_ms("PUSH_BATCH_65536_MS", &full_pushes);
    print_summary("push_batch_65536", &full_pushes);
    print_ms("PUSH_BATCH_REMAINDER_MS", &remainder_pushes);
    print_summary("push_batch_remainder", &remainder_pushes);
    println!("INFO\tindex_track_count={}\theap_bytes={}", index.track_count(), index.heap_bytes());

    // Baseline spread on one unchanged arm, before any warm-up.
    let mut baseline: Vec<Duration> = Vec::new();
    for _ in 0..REPEATS {
        let started = Instant::now();
        let state = index.search("ka");
        baseline.push(started.elapsed());
        black_box(state);
    }
    print_ms("BASELINE_WHOLE_SEARCH_KA_MS", &baseline);
    print_summary("baseline_whole_search_ka", &baseline);

    // Whole-index searches: cold and warm single character, then other queries.
    let cold_started = Instant::now();
    let cold_state = index.search("k");
    let cold_single = cold_started.elapsed();
    println!("COLD\twhole_search_k_ms={:.3}\trows={}", millis(cold_single), result_count(&cold_state));
    black_box(cold_state);
    let mut whole_k_warm: Vec<Duration> = Vec::new();
    for _ in 0..REPEATS {
        let started = Instant::now();
        let state = index.search("k");
        whole_k_warm.push(started.elapsed());
        black_box(state);
    }
    print_ms("WHOLE_SEARCH_K_WARM_MS", &whole_k_warm);
    print_summary("whole_search_k_warm", &whole_k_warm);

    let eight = eight_char_query(names);
    println!("INFO\teight_char_query={eight}");
    let whole_queries: Vec<(&str, &str)> = vec![
        ("ka", "ka"),
        ("kal", "kal"),
        ("eight", eight.as_str()),
        ("no_match", "qzxjvk"),
    ];
    let mut whole_other: Vec<(String, Vec<Duration>)> = Vec::new();
    for (label, query) in &whole_queries {
        let mut samples: Vec<Duration> = Vec::new();
        let mut last_state: Option<SearchState> = None;
        for _ in 0..REPEATS {
            let started = Instant::now();
            let state = index.search(query);
            samples.push(started.elapsed());
            last_state = Some(black_box(state));
        }
        print_ms(&format!("WHOLE_SEARCH_{}_MS", label.to_uppercase()), &samples);
        print_summary(&format!("whole_search_{label}"), &samples);
        println!("INFO\twhole_search_{label}_rows={}", last_state.as_ref().map_or(0, result_count));
        whole_other.push(((*label).to_string(), samples));
    }

    // Build immutable 65,536-track parts and measure the same searches across them.
    let (parts, bases) = build_parts(names);
    let parts_cold_started = Instant::now();
    let parts_cold_state = parts_search(&parts, &bases, "k");
    let parts_cold = parts_cold_started.elapsed();
    println!("COLD\tparts_search_k_ms={:.3}\trows={}", millis(parts_cold), result_count(&parts_cold_state));
    black_box(parts_cold_state);
    let mut parts_k_warm: Vec<Duration> = Vec::new();
    for _ in 0..REPEATS {
        let started = Instant::now();
        let state = parts_search(&parts, &bases, "k");
        parts_k_warm.push(started.elapsed());
        black_box(state);
    }
    print_ms("PARTS_SEARCH_K_WARM_MS", &parts_k_warm);
    print_summary("parts_search_k_warm", &parts_k_warm);

    for (label, query) in &whole_queries {
        let mut samples: Vec<Duration> = Vec::new();
        let mut last_state: Option<SearchState> = None;
        for _ in 0..REPEATS {
            let started = Instant::now();
            let state = parts_search(&parts, &bases, query);
            samples.push(started.elapsed());
            last_state = Some(black_box(state));
        }
        print_ms(&format!("PARTS_SEARCH_{}_MS", label.to_uppercase()), &samples);
        print_summary(&format!("parts_search_{label}"), &samples);
        println!("INFO\tparts_search_{label}_rows={}", last_state.as_ref().map_or(0, result_count));
    }

    // Copy price: rebuild an identical whole index from the same names, timing append calls only.
    let mut copy_pushes: Vec<Duration> = Vec::new();
    let mut copied = SearchIndex::new(1);
    let path_bytes: usize = names.iter().map(String::len).sum();
    copied.reserve(names.len(), path_bytes, path_bytes / 2);
    for chunk in names.chunks(BATCH) {
        let prepared = prepare_batch(chunk);
        let started = Instant::now();
        copied.append(prepared);
        copy_pushes.push(started.elapsed());
    }
    print_ms("COPY_APPEND_BATCH_MS", &copy_pushes);
    let copy_total: Duration = copy_pushes.iter().copied().sum();
    println!("COPY\twhole_index_rebuild_append_total_ms={:.3}\theap_bytes={}", millis(copy_total), copied.heap_bytes());
    println!("INFO\tcopy_index_track_count={}", copied.track_count());

    // Warm-up steps on the freshly built 1,000,000-track index, one character per step as the worker does.
    let mut warm_steps: Vec<Duration> = Vec::new();
    loop {
        let started = Instant::now();
        let did = warm_one_step(&copied);
        let elapsed = started.elapsed();
        if !did {
            break;
        }
        warm_steps.push(elapsed);
    }
    print_ms("WARM_STEP_MS", &warm_steps);
    print_summary("warm_step", &warm_steps);

    // One append after the copy: copy price plus one 65,536-name push, with room reserved outside the push.
    let extra_chunk = &names[..BATCH];
    let extra_path_bytes: usize = extra_chunk.iter().map(String::len).sum();
    copied.reserve(extra_chunk.len(), extra_path_bytes, extra_path_bytes / 2);
    let extra_prepared = prepare_batch(extra_chunk);
    let extra_started = Instant::now();
    copied.append(extra_prepared);
    let extra_push = extra_started.elapsed();
    println!("COPY\tpush_after_copy_ms={:.3}\tcopy_plus_push_ms={:.3}", millis(extra_push), millis(copy_total + extra_push));
    drop(copied);
    drop(parts);

    // Today's shape: RwLock<SearchIndex> with write_when_free, using the worktree's own helpers.
    let (requests, _receiver) = mpsc::channel::<Request>();
    let (warm_signals, _warm_receiver) = mpsc::channel::<Request>();
    let (stream, _stream_receiver) = mpsc::channel::<crate::search_stream::StreamRequest>();
    let shared = Arc::new(Shared {
        index: RwLock::new(index),
        append_order: Mutex::new(()),
        generation: AtomicU64::new(1),
        complete: AtomicBool::new(true),
        requests,
        warm_signals,
        feed_epoch: AtomicU64::new(0),
        stream,
    });

    // Direct overlap: writer holds the write lock and pushes one batch while a search arrives.
    let mut overlap_waits: Vec<Duration> = Vec::new();
    let mut overlap_totals: Vec<Duration> = Vec::new();
    let mut overlap_holds: Vec<Duration> = Vec::new();
    for trial in 0..REPEATS {
        let chunk = &names[(trial % 15) * BATCH..(trial % 15 + 1) * BATCH];
        let prepared = prepare_batch(chunk);
        let (ready_tx, ready_rx) = mpsc::channel::<()>();
        let worker_shared = Arc::clone(&shared);
        let writer = thread::spawn(move || -> Duration {
            let mut guard = write_when_free(&worker_shared);
            let _ = ready_tx.send(());
            let started = Instant::now();
            guard.append(prepared);
            let hold = started.elapsed();
            drop(guard);
            return hold;
        });
        let _ = ready_rx.recv();
        let started = Instant::now();
        let guard = read_index(&shared);
        let wait = started.elapsed();
        let state = guard.search("ka");
        let total = started.elapsed();
        drop(guard);
        black_box(state);
        let hold = writer.join().expect("writer joins");
        overlap_waits.push(wait);
        overlap_totals.push(total);
        overlap_holds.push(hold);
    }
    print_ms("TODAY_OVERLAP_READ_WAIT_MS", &overlap_waits);
    print_summary("today_overlap_read_wait", &overlap_waits);
    print_ms("TODAY_OVERLAP_SEARCH_TOTAL_MS", &overlap_totals);
    print_summary("today_overlap_search_total", &overlap_totals);
    print_ms("TODAY_OVERLAP_WRITE_HOLD_MS", &overlap_holds);
    print_summary("today_overlap_write_hold", &overlap_holds);

    // Background scan: writer prepares and pushes batches; searches run continuously.
    let done = Arc::new(AtomicBool::new(false));
    let writer_done = Arc::clone(&done);
    let writer_shared = Arc::clone(&shared);
    let writer_names = names.to_vec();
    let writer = thread::spawn(move || -> (Vec<Duration>, Vec<Duration>) {
        let mut write_waits: Vec<Duration> = Vec::new();
        let mut holds: Vec<Duration> = Vec::new();
        for chunk in writer_names.chunks(BATCH) {
            let prepared = prepare_batch(chunk);
            let wait_started = Instant::now();
            let mut guard = write_when_free(&writer_shared);
            write_waits.push(wait_started.elapsed());
            let hold_started = Instant::now();
            guard.append(prepared);
            holds.push(hold_started.elapsed());
            drop(guard);
        }
        writer_done.store(true, Ordering::Release);
        return (write_waits, holds);
    });
    let mut scan_waits: Vec<Duration> = Vec::new();
    let mut scan_totals: Vec<Duration> = Vec::new();
    let mut scan_compute: Vec<Duration> = Vec::new();
    let mut seen = 0usize;
    while !done.load(Ordering::Acquire) || seen == 0 {
        let started = Instant::now();
        let guard = read_index(&shared);
        let waited = started.elapsed();
        let compute_started = Instant::now();
        let state = guard.search("ka");
        let compute = compute_started.elapsed();
        let total = started.elapsed();
        drop(guard);
        black_box(state);
        scan_waits.push(waited);
        scan_compute.push(compute);
        scan_totals.push(total);
        seen += 1;
        if seen >= 400 {
            break;
        }
    }
    let (write_waits, writer_holds) = writer.join().expect("writer joins");
    print_ms("TODAY_SCAN_READ_WAIT_MS", &scan_waits);
    print_summary("today_scan_read_wait", &scan_waits);
    print_ms("TODAY_SCAN_SEARCH_TOTAL_MS", &scan_totals);
    print_summary("today_scan_search_total", &scan_totals);
    print_ms("TODAY_SCAN_SEARCH_COMPUTE_MS", &scan_compute);
    print_summary("today_scan_search_compute", &scan_compute);
    print_ms("TODAY_SCAN_WRITE_WAIT_MS", &write_waits);
    print_summary("today_scan_write_wait", &write_waits);
    print_ms("TODAY_SCAN_WRITE_HOLD_MS", &writer_holds);
    print_summary("today_scan_write_hold", &writer_holds);
    println!("INFO\ttoday_scan_searches={} total_wall_ms={:.3}", scan_waits.len(), millis(started_all.elapsed()));
}
