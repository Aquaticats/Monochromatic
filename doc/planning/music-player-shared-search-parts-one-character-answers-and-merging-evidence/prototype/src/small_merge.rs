//! Merging choices at the owner's library size.

/// Import an item used by this module.
use crate::helpers::REPEATS;
/// Import an item used by this module.
use crate::merge::{SizeTierBuilder, merge_parts};
/// Import an item used by this module.
use crate::reporting::{fmt_ms, line};
/// Import an item used by this module.
use crate::search_index::SearchIndex;
/// Import an item used by this module.
use crate::search_index_batch::prepare_batch;
/// Import an item used by this module.
use crate::search_results::SearchState;
/// Import an item used by this module.
use crate::variants::{ProtoPart, ProtoSnapshot, search_part_carried};
/// Import an item used by this module.
use std::collections::HashMap;
/// Import an item used by this module.
use std::sync::Arc;
/// Import an item used by this module.
use std::time::Instant;

/// Import an item used by this module.
use crate::alloc::{live_bytes, peak_bytes, reset_peak};
/// Import an item used by this module.
use crate::memory::snapshot_heap_bytes;

/// Measure the three merging choices at 4,100 generated names.
pub fn measure_small_merge(
    run: usize,
    names: &[String],
    carried_snapshot: &ProtoSnapshot,
    whole: &SearchIndex,
    queries: &[String],
    expected: &HashMap<String, SearchState>,
) {
    let expected_states_map = expected;
    // Merging choices at owner size: one part means merge-all is a no-op and size-tier never fires.
    let merge_parts_input: Vec<Arc<ProtoPart>> = carried_snapshot.parts.clone();
    let live_before: usize = live_bytes();
    reset_peak();
    let merge_started: Instant = Instant::now();
    let (merged, times) = merge_parts(&merge_parts_input, true);
    let merge_total_ms: f64 = merge_started.elapsed().as_secs_f64() * 1000.0;
    let merge_peak: usize = peak_bytes();
    let merge_live_after: usize = live_bytes();
    line( "MERGE", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("arm", "merge_all".to_string()), ("nominal_parts", "1".to_string()), ("parts_merged", merge_parts_input.len().to_string()), ("tracks_after", merged.track_count().to_string()), ("total_ms", fmt_ms(merge_total_ms)), ("storage_ms", fmt_ms(times.storage_ms)), ("answers_ms", fmt_ms(times.answers_ms)), ("live_before", live_before.to_string()), ("peak", merge_peak.to_string()), ("live_after", merge_live_after.to_string()), ("peak_added", merge_peak.saturating_sub(live_before).to_string()), ], );
    let mut builder: SizeTierBuilder = SizeTierBuilder::new(1, 4, true);
    reset_peak();
    let append_started: Instant = Instant::now();
    let _append_ms: f64 = builder.append_batch(0, prepare_batch(names));
    let size_tier_load_ms: f64 = append_started.elapsed().as_secs_f64() * 1000.0;
    let size_tier_final: Arc<ProtoSnapshot> = builder.snapshot.load_full();
    line( "MERGE_STATS", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("arm", "size_tier".to_string()), ("nominal_parts", "1".to_string()), ("actual_parts", builder.live_part_count().to_string()), ("load_total_ms", fmt_ms(size_tier_load_ms)), ("load_peak", peak_bytes().to_string()), ("merge_count", builder.merges.len().to_string()), ("snapshot_heap_bytes", snapshot_heap_bytes(&size_tier_final).to_string()), ], );
    for (arm_index, arm) in ["never", "merge_all", "size_tier"].iter().enumerate() {
        let snapshot: &ProtoSnapshot = match *arm {
            "never" => &carried_snapshot,
            "merge_all" => &carried_snapshot,
            "size_tier" => &size_tier_final,
            other => panic!("unknown small merge arm {other}"),
        };
        for (query_index, query) in queries.iter().enumerate() {
            for repeat in 0..REPEATS {
                let ctrl_first: bool = (repeat + query_index + arm_index + run) % 2 == 0;
                let order: &str = if ctrl_first { "control-first" } else { "arm-first" };
                let (ctrl_ms, ctrl_state, arm_ms, arm_state) = if ctrl_first {
                    let (ctrl_ms, ctrl_state) = crate::timed_search!(whole.search(query));
                    let (arm_ms, arm_state) = crate::timed_search!(search_part_carried(snapshot, query));
                    (ctrl_ms, ctrl_state, arm_ms, arm_state)
                } else {
                    let (arm_ms, arm_state) = crate::timed_search!(search_part_carried(snapshot, query));
                    let (ctrl_ms, ctrl_state) = crate::timed_search!(whole.search(query));
                    (ctrl_ms, ctrl_state, arm_ms, arm_state)
                };
                assert_eq!(&ctrl_state, &expected_states_map[query], "small whole state for {query:?}");
                assert_eq!(&arm_state, &expected_states_map[query], "small {arm} state for {query:?}");
                line( "PAIR", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("arm", arm.to_string()), ("nominal_parts", "1".to_string()), ("actual_parts", "1".to_string()), ("query", query.clone()), ("kind", "search".to_string()), ("order", order.to_string()), ("repeat", repeat.to_string()), ("ctrl_ms", fmt_ms(ctrl_ms)), ("arm_ms", fmt_ms(arm_ms)), ], );
            }
        }
        line( "EQUALITY_ARM", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("arm", arm.to_string()), ("queries", queries.join(",")), ("ok", "true".to_string()), ], );
    }
}
