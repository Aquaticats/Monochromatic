//! Measurement of the three merging choices at one,
//! four,
//! sixteen and hundred parts.

/// Import an item used by this module.
use std::collections::HashMap;
/// Import an item used by this module.
use std::sync::Arc;
/// Import an item used by this module.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// Import an item used by this module.
use std::thread;
/// Import an item used by this module.
use std::time::Instant;

/// Import an item used by this module.
use arc_swap::ArcSwap;

/// Import an item used by this module.
use crate::alloc::{
    live_bytes,
    peak_bytes,
    reset_peak,
};
/// Import an item used by this module.
use crate::helpers::{
    REPEATS,
    TIER_FANOUT,
    expected_states,
    million_names,
    query_list,
    snapshot_with_parts,
    whole_index_of,
};
/// Import an item used by this module.
use crate::memory::snapshot_heap_bytes;
/// Import an item used by this module.
use crate::merge::{
    SizeTierBuilder,
    merge_parts,
};
/// Import an item used by this module.
use crate::reporting::{
    fmt_ms,
    line,
    stats,
};
/// Import an item used by this module.
use crate::search_index_batch::prepare_batch;
/// Import an item used by this module.
use crate::search_index::SearchIndex;
/// Import an item used by this module.
use crate::search_results::SearchState;
/// Import an item used by this module.
use crate::variants::{
    ProtoPart,
    ProtoSnapshot,
    folders_equal,
    search_part_carried,
};

/// Time paired searches of one snapshot arm against the whole index control.
fn measure_snapshot_pairs(
    run: usize,
    nominal_parts: usize,
    actual_parts: usize,
    arm: &str,
    snapshot: &ProtoSnapshot,
    whole: &SearchIndex,
    queries: &[String],
    expected: &HashMap<String, SearchState>,
    arm_offset: usize,
) {
    let parts_text: String = nominal_parts.to_string();
    let actual_text: String = actual_parts.to_string();
    for (query_index, query) in queries.iter().enumerate() {
        for repeat in 0..REPEATS {
            let ctrl_first: bool = (repeat + query_index + arm_offset + run + nominal_parts) % 2 == 0;
            let order_text: &str = if ctrl_first { "control-first" } else { "arm-first" };
            let (ctrl_ms, ctrl_state, arm_ms, arm_state) = if ctrl_first {
                let (ctrl_ms, ctrl_state) = crate::timed_search!(whole.search(query));
                let (arm_ms, arm_state) = crate::timed_search!(search_part_carried(snapshot, query));
                (ctrl_ms, ctrl_state, arm_ms, arm_state)
            } else {
                let (arm_ms, arm_state) = crate::timed_search!(search_part_carried(snapshot, query));
                let (ctrl_ms, ctrl_state) = crate::timed_search!(whole.search(query));
                (ctrl_ms, ctrl_state, arm_ms, arm_state)
            };
            assert_eq!(&ctrl_state, &expected[query], "whole state for {query:?}");
            assert_eq!(&arm_state, &expected[query], "{arm} state for {query:?}");
            line( "PAIR", &[ ("mode", "merge".to_string()), ("run", run.to_string()), ("arm", arm.to_string()), ("nominal_parts", parts_text.clone()), ("actual_parts", actual_text.clone()), ("query", query.clone()), ("kind", "search".to_string()), ("order", order_text.to_string()), ("repeat", repeat.to_string()), ("ctrl_ms", fmt_ms(ctrl_ms)), ("arm_ms", fmt_ms(arm_ms)), ], );
        }
    }
    line( "EQUALITY_ARM", &[ ("mode", "merge".to_string()), ("run", run.to_string()), ("arm", arm.to_string()), ("nominal_parts", parts_text), ("actual_parts", actual_text), ("queries", queries.join(",")), ("ok", "true".to_string()), ], );
}

/// Measure what searches see while a merge runs in a background thread.
fn measure_search_during_merge(
    run: usize,
    nominal_parts: usize,
    arm_label: &str,
    snapshot: &ProtoSnapshot,
    whole: &SearchIndex,
    queries: &[String],
    expected: &HashMap<String, SearchState>,
) {
    let holder: Arc<ArcSwap<ProtoSnapshot>> = Arc::new(ArcSwap::from_pointee(snapshot.share()));
    let parts: Vec<Arc<ProtoPart>> = snapshot.parts.clone();
    let generation: u64 = snapshot.generation;
    let lineage: u64 = snapshot.lineage;
    let epoch: u64 = snapshot.epoch;
    let done: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let thread_done: Arc<AtomicBool> = Arc::clone(&done);
    let thread_holder: Arc<ArcSwap<ProtoSnapshot>> = Arc::clone(&holder);
    let handle = thread::spawn(move || {
        let (merged, _times) = merge_parts(&parts, true);
        let next: Arc<ProtoSnapshot> = Arc::new(ProtoSnapshot::from_parts(
            generation,
            lineage + 1,
            epoch + 1,
            vec![merged],
        ));
        thread_holder.store(next);
        thread_done.store(true, Ordering::SeqCst);
    });
    let mut during_ms: Vec<f64> = Vec::new();
    let mut epochs: Vec<u64> = Vec::new();
    let mut query_index: usize = 0;
    while !done.load(Ordering::SeqCst) {
        let query: &String = &queries[query_index % queries.len()];
        query_index += 1;
        let snapshot_loaded = holder.load();
        let seen_epoch: u64 = snapshot_loaded.epoch;
        let (ms, state) = crate::timed_search!(search_part_carried(&snapshot_loaded, query));
        assert_eq!(&state, &expected[query], "search during merge answers whole index for {query:?}");
        during_ms.push(ms);
        if !epochs.contains(&seen_epoch) {
            epochs.push(seen_epoch);
        }
    }
    handle.join().expect("merge thread finishes");
    let after_snapshot = holder.load();
    let after_epoch: u64 = after_snapshot.epoch;
    let query: &String = &queries[0];
    let (after_ms, after_state) = crate::timed_search!(search_part_carried(&after_snapshot, query));
    assert_eq!(&after_state, &expected[query], "search after merge answers whole index");
    let (min, median, max) = if during_ms.is_empty() {
        (0.0, 0.0, 0.0)
    } else {
        stats(&during_ms)
    };
    line( "SEES", &[ ("mode", "merge".to_string()), ("run", run.to_string()), ("arm", arm_label.to_string()), ("nominal_parts", nominal_parts.to_string()), ("searches_during", during_ms.len().to_string()), ("epochs_during", format!("{:?}", epochs)), ("epoch_before", epoch.to_string()), ("epoch_after", after_epoch.to_string()), ("search_min_ms", fmt_ms(min)), ("search_median_ms", fmt_ms(median)), ("search_max_ms", fmt_ms(max)), ("after_merge_search_ms", fmt_ms(after_ms)), ("whole_control_ms", fmt_ms({ let (ms, _state) = crate::timed_search!(whole.search(query)); ms })), ("ok", "true".to_string()), ], );
}

/// Measure the three merging choices for one run at the million-track scale.
pub fn run_merge(run: usize) {
    let names: Vec<String> = million_names();
    let queries: Vec<String> = query_list(&names);
    line( "INFO", &[ ("mode", "merge".to_string()), ("run", run.to_string()), ("tracks", names.len().to_string()), ("tier_fanout", TIER_FANOUT.to_string()), ("queries", queries.join(",")), ], );
    let whole: SearchIndex = whole_index_of(&names);
    let whole_heap_text: String = whole.heap_bytes().to_string();
    let expected: HashMap<String, SearchState> = expected_states(&whole, &queries);

    for parts_count in [1_usize, 4, 16, 100] {
        let chunk_size: usize = names.len().div_ceil(parts_count);
        let (never_snapshot, _append_ms, part_sizes): (ProtoSnapshot, Vec<f64>, Vec<usize>) =
            snapshot_with_parts(&names, parts_count, true, 1);
        assert_eq!(never_snapshot.parts.len(), parts_count, "never arm has nominal part count");
        line( "PARTS", &[ ("mode", "merge".to_string()), ("run", run.to_string()), ("arm", "never".to_string()), ("nominal_parts", parts_count.to_string()), ("actual_parts", never_snapshot.parts.len().to_string()), ("part_sizes", format!("{:?}", part_sizes)), ("whole_heap_bytes", whole_heap_text.clone()), ("snapshot_heap_bytes", snapshot_heap_bytes(&never_snapshot).to_string()), ], );
        measure_snapshot_pairs(
            run,
            parts_count,
            parts_count,
            "never",
            &never_snapshot,
            &whole,
            &queries,
            &expected,
            0,
        );
        if parts_count == 16 {
            measure_search_during_merge(run, parts_count, "merge_all", &never_snapshot, &whole, &queries, &expected);
        }
        if parts_count == 4 {
            measure_search_during_merge(run, parts_count, "size_tier_merge", &never_snapshot, &whole, &queries, &expected);
        }

        // Merge everything into one part at the end, measuring time and peak memory.
        let parts: Vec<Arc<ProtoPart>> = never_snapshot.parts.clone();
        let live_before: usize = live_bytes();
        reset_peak();
        let merge_started: Instant = Instant::now();
        let (merged, times) = merge_parts(&parts, true);
        let total_ms: f64 = merge_started.elapsed().as_secs_f64() * 1000.0;
        let peak: usize = peak_bytes();
        let live_after: usize = live_bytes();
        let tracks_after: usize = merged.track_count();
        line( "MERGE", &[ ("mode", "merge".to_string()), ("run", run.to_string()), ("arm", "merge_all".to_string()), ("nominal_parts", parts_count.to_string()), ("parts_merged", parts.len().to_string()), ("tracks_after", tracks_after.to_string()), ("total_ms", fmt_ms(total_ms)), ("storage_ms", fmt_ms(times.storage_ms)), ("answers_ms", fmt_ms(times.answers_ms)), ("live_before", live_before.to_string()), ("peak", peak.to_string()), ("live_after", live_after.to_string()), ("peak_added", peak.saturating_sub(live_before).to_string()), ], );
        let merged_snapshot: ProtoSnapshot = ProtoSnapshot::from_parts(
            1,
            never_snapshot.lineage + 1,
            never_snapshot.epoch + 1,
            vec![merged],
        );
        let folders_ok: bool = folders_equal(&never_snapshot, &merged_snapshot);
        assert!(folders_ok, "merged folder table equals the pre-merge folder table");
        line( "FOLDERS", &[ ("mode", "merge".to_string()), ("run", run.to_string()), ("arm", "merge_all".to_string()), ("nominal_parts", parts_count.to_string()), ("folders", merged_snapshot.folders.len().to_string()), ("equal_pre_merge", "true".to_string()), ], );
        measure_snapshot_pairs(
            run,
            parts_count,
            1,
            "merge_all",
            &merged_snapshot,
            &whole,
            &queries,
            &expected,
            1,
        );
        drop(merged_snapshot);

        // Size-tier merges as parts arrive, publishing snapshots while merges run.
        let mut builder: SizeTierBuilder = SizeTierBuilder::new(1, TIER_FANOUT, true);
        reset_peak();
        let load_started: Instant = Instant::now();
        let mut append_times: Vec<f64> = Vec::new();
        let mut position: usize = 0;
        for chunk in names.chunks(chunk_size) {
            if position >= names.len() {
                break;
            }
            let batch = prepare_batch(chunk);
            let append_ms: f64 = builder.append_batch(position, batch);
            append_times.push(append_ms);
            position += chunk.len();
        }
        let load_total_ms: f64 = load_started.elapsed().as_secs_f64() * 1000.0;
        let load_peak: usize = peak_bytes();
        assert_eq!(position, names.len(), "size-tier load covers all names");
        assert_eq!(builder.snapshot.load().track_count, names.len(), "size-tier snapshot holds all tracks");
        let actual_parts: usize = builder.live_part_count();
        let final_snapshot: Arc<ProtoSnapshot> = builder.snapshot.load_full();
        let folders_ok: bool = folders_equal(&never_snapshot, &final_snapshot);
        assert!(folders_ok, "size-tier folder table equals the pre-merge folder table");
        line( "FOLDERS", &[ ("mode", "merge".to_string()), ("run", run.to_string()), ("arm", "size_tier".to_string()), ("nominal_parts", parts_count.to_string()), ("folders", final_snapshot.folders.len().to_string()), ("equal_pre_merge", "true".to_string()), ], );
        let mut merge_total_ms: f64 = 0.0;
        let mut merge_max_ms: f64 = 0.0;
        let mut max_tracks_after: usize = 0;
        let mut max_peak_added: usize = 0;
        for record in &builder.merges {
            merge_total_ms += record.total_ms;
            if record.total_ms > merge_max_ms {
                merge_max_ms = record.total_ms;
            }
            if record.tracks_after > max_tracks_after {
                max_tracks_after = record.tracks_after;
            }
            let added: usize = record.peak.saturating_sub(record.live_before);
            if added > max_peak_added {
                max_peak_added = added;
            }
            line( "MERGE_RECORD", &[ ("mode", "merge".to_string()), ("run", run.to_string()), ("nominal_parts", parts_count.to_string()), ("parts_merged", record.parts_merged.to_string()), ("tracks_after", record.tracks_after.to_string()), ("total_ms", fmt_ms(record.total_ms)), ("storage_ms", fmt_ms(record.storage_ms)), ("answers_ms", fmt_ms(record.answers_ms)), ("live_before", record.live_before.to_string()), ("peak", record.peak.to_string()), ("live_after", record.live_after.to_string()), ("peak_added", added.to_string()), ], );
        }
        let (append_min, append_median, append_max) = stats(&append_times);
        line( "MERGE_STATS", &[ ("mode", "merge".to_string()), ("run", run.to_string()), ("arm", "size_tier".to_string()), ("nominal_parts", parts_count.to_string()), ("actual_parts", actual_parts.to_string()), ("append_min_ms", fmt_ms(append_min)), ("append_median_ms", fmt_ms(append_median)), ("append_max_ms", fmt_ms(append_max)), ("load_total_ms", fmt_ms(load_total_ms)), ("load_peak", load_peak.to_string()), ("merge_count", builder.merges.len().to_string()), ("merge_total_ms", fmt_ms(merge_total_ms)), ("merge_max_ms", fmt_ms(merge_max_ms)), ("max_tracks_after", max_tracks_after.to_string()), ("max_peak_added", max_peak_added.to_string()), ("snapshot_heap_bytes", snapshot_heap_bytes(&final_snapshot).to_string()), ], );
        measure_snapshot_pairs(
            run,
            parts_count,
            actual_parts,
            "size_tier",
            &final_snapshot,
            &whole,
            &queries,
            &expected,
            2,
        );
    }
}
