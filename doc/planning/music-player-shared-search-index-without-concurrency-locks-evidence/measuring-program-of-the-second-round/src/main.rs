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

/// Combines non-spacing marks with their base letters for search matching and label cuts.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/non_spacing_mark.rs"]
mod non_spacing_mark;
/// Provides the ICU4X root-order collation key names sort by across the folder rail and this harness.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/folder_rail.rs"]
mod folder_rail;
/// Names the virtual root-level folder a loose track sits in.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/pagination.rs"]
mod pagination;
/// Normalizes query text and computes terms,
/// tiers and highlight ranges for the parts search.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/search_matcher.rs"]
mod search_matcher;
/// Holds the result value,
/// result kind,
/// result limit and search state the parts search returns.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/search_results.rs"]
mod search_results;
/// Prepares a batch of display paths outside the index lock and splits a path into its folder.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/search_index_batch.rs"]
mod search_index_batch;
/// Stores normalized titles and paths in arenas for one index part.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/search_index_text.rs"]
mod search_index_text;
/// Caches single-character answers and lists the characters to warm on a part.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/search_index_top.rs"]
mod search_index_top;
/// Ranks a matching track by relevance tier and normalized length.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/search_index_rank.rs"]
mod search_index_rank;
/// Holds the whole in-memory index,
/// its folder slots and its track identifiers.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/search_index.rs"]
mod search_index;
/// Answers a query against a whole index.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/search-core/src/search_index_query.rs"]
mod search_index_query;
/// Builds the deterministic synthetic library the million-name timings measure.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/scale_library_tests.rs"]
mod scale_library_tests;

/// Stand-in for `track::Track`:
/// only the field `search_results::search_library` reads.
mod track;

/// `track_title_for` and `file_name_of` copied verbatim from the worktree track_entries.rs.
mod track_entries;

/// Keeps folder names already offered as candidates so a folder appears once.
use std::collections::HashSet;
/// Keeps measured search and paired results from being optimized away.
use std::hint::black_box;
/// Imports the atomic flag,
/// counter and ordering types used by the shared shapes.
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
/// Creates the channels that carry owner commands and readiness replies.
use std::sync::mpsc;
/// Imports shared ownership and lock wrappers kept for the owner and index helpers.
use std::sync::{Arc, Mutex, RwLock};
/// Spawns the owner thread and the parallel parts scan workers.
use std::thread;
/// Provides sample durations and the start times used to measure each operation.
use std::time::{Duration, Instant};

/// Gives non-ASCII names the same root-order key the folder rail sorts by.
use crate::folder_rail::collation_key;
/// Names a loose root track folder the same way pagination does.
use crate::pagination::root_level_folder_label;
/// Builds and holds the deterministic generated library the harness measures.
use crate::scale_library_tests::{SyntheticLibrary, build_library};
/// Names the index type and the folder and root sentinels used to decode candidate ids.
use crate::search_index::{
    FOLDER_BIT, ROOT_FOLDER_SLOT, SearchIndex, UNFILED,
};
/// Prepares each displayed path batch and finds a track path top folder.
use crate::search_index_batch::{PreparedBatch, folder_of, prepare_batch};
/// Marks the bucket length from which the parts scan splits work across worker threads.
use crate::search_index_query::PARALLEL_SCAN_FROM;
/// Gives candidates their relevance tier,
/// normalized length and part-local id.
use crate::search_index_rank::{Ranked, fast_tier};
/// Reads a part single-character answers and the characters left to warm.
use crate::search_index_top::{
    single_character_tracks, warm_characters,
};
/// Normalizes query terms and highlights matched names for result rows.
use crate::search_matcher::{
    WORD_SEPARATORS, highlight_ranges_for_terms, search_terms, trim_kotlin_whitespace,
};
/// Names the result,
/// result kind,
/// result limit and search state a parts query returns.
use crate::search_results::{
    SEARCH_RESULT_LIMIT, SearchResult, SearchResultKind, SearchState,
};
/// Derives a track title from its path for eight-character query selection.
use crate::track_entries::track_title_for;

/// The 65,536-track batch size each index part and append uses.
const BATCH: usize = 65_536;
/// The 10,000-track batch size each part uses in the desktop feed arm.
const DESKTOP_BATCH: usize = 10_000;
/// The one million generated tracks every whole-index timing builds.
const TRACKS: usize = 1_000_000;
/// How many samples each paired search measurement collects.
const REPEATS: usize = 5;
/// How many merged indexes the merge timing rebuilds before it times the result.
const MERGE_REPEATS: usize = 3;

/// Provides the timing,
/// printing and index-building helpers the harness calls.
mod measurement_support;
/// Provides the parts-search candidate types and query function.
mod parts_candidates;
/// Provides the owner thread that answers whole-index searches over a channel.
mod owner_thread;
/// Provides the paired timing helpers that interleave control and arm runs.
mod measurement_timing;
/// Imports the helpers the harness uses from its support module.
use measurement_support::*;
/// Imports the parallel parts query the harness measures.
use parts_candidates::parts_search::parts_search_parallel;
/// Imports the owner-thread start,
/// query and stop helpers the harness benchmarks.
use owner_thread::{owner_search, start_owner, stop_owner};
/// Imports the paired measurement helpers the harness calls.
use measurement_timing::{measure_merged_pair, measure_parts_pair, timed};

/// Runs the round-two timings and prints their tagged timing lines.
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
