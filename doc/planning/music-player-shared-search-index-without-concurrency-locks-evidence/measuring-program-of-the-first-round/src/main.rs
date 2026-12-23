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
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/non_spacing_mark.rs"]
mod non_spacing_mark;
/// Provides the ICU4X root-order collation key names sort by across the folder rail and this harness.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/folder_rail.rs"]
mod folder_rail;
/// Names the virtual root-level folder a loose track sits in.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/pagination.rs"]
mod pagination;
/// Normalizes query text and computes terms,
/// tiers and highlight ranges for the parts search.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/search_matcher.rs"]
mod search_matcher;
/// Holds the result value,
/// result kind,
/// result limit and search state the parts search returns.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/search_results.rs"]
mod search_results;
/// Prepares a batch of display paths outside the index lock and splits a path into its folder.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/search_index_batch.rs"]
mod search_index_batch;
/// Stores normalized titles and paths in arenas for one index part.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/search_index_text.rs"]
mod search_index_text;
/// Caches single-character answers and lists the characters to warm on a part.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/search_index_top.rs"]
mod search_index_top;
/// Ranks a matching track by relevance tier and normalized length.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/search_index_rank.rs"]
mod search_index_rank;
/// Holds the whole in-memory index,
/// its folder slots and its track identifiers.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/search_index.rs"]
mod search_index;
/// Answers a query against a whole index.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/search_index_query.rs"]
mod search_index_query;
/// Builds the deterministic synthetic library the million-name timings measure.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/scale_library_tests.rs"]
mod scale_library_tests;
/// Names the stream request type the today-shape worker uses.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/search_stream.rs"]
mod search_stream;
/// Provides the today-shape shared worker state and its read and write lock helpers.
#[path = "/home/user/Monochromatic/.claude/worktrees/pi-shared-search-index-without-concurrency-locks-shapes-measured/package/music-player/desktop-app/src/search_worker.rs"]
mod search_worker;

/// Stand-in for `track::Track`:
/// only the field `search_results::search_library` reads.
mod track;

/// `track_title_for` and `file_name_of` copied verbatim from the worktree track_entries.rs.
mod track_entries;

/// Keeps folder names already offered as candidates so a folder appears once.
use std::collections::HashSet;
/// Keeps measured search and append results from being optimized away.
use std::hint::black_box;
/// Shares the scan-done flag and writer generation between the today-shape threads.
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
/// Creates the channels that carry today-shape requests,
/// warm signals and stream messages.
use std::sync::mpsc;
/// Shares the today-shape index,
/// append order and read-write lock across its threads.
use std::sync::{Arc, Mutex, RwLock};
/// Spawns the writer and search threads that overlap during the scan timing.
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
/// Provides the today-shape shared state,
/// message type and lock helpers the overlap timing uses.
use crate::search_worker::{Request, Shared, read_index, write_when_free};
/// Derives a track title from its path for eight-character query selection.
use crate::track_entries::track_title_for;

/// The 65,536-track batch size each index part and append uses.
const BATCH: usize = 65_536;
/// The one million generated tracks every whole-index timing builds.
const TRACKS: usize = 1_000_000;
/// How many samples each baseline and search measurement collects.
const REPEATS: usize = 5;

/// Provides the timing,
/// printing and index-building helpers the harness calls.
mod harness;
/// Provides the parts-search candidate types and query function.
mod parts_candidates;
/// Imports the helpers the harness uses from its helper module.
use harness::*;
/// Imports the unlocked parts query the harness measures.
use parts_candidates::parts_search::parts_search;

/// Runs the round-one timings and prints their tagged timing lines.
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
