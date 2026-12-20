//! Measurement of the three one-character answer choices at one,
//! sixteen and hundred parts.

/// Import an item used by this module.
use std::collections::HashMap;
/// Import an item used by this module.
use std::sync::Arc;
/// Import an item used by this module.
use std::time::Instant;

/// Import an item used by this module.
use crate::onechar_append::measure_onechar_append;
/// Import an item used by this module.
use crate::onechar_support::{
    OneCharHolders, measure_race, one_char_equality_queries, warm_all,
};

/// Import an item used by this module.
use crate::helpers::{
    REPEATS,
    extra_names,
    expected_states,
    million_names,
    warm_whole_characters,
    whole_index_of,
};
/// Import an item used by this module.
use crate::memory::{
    cache_heap_bytes,
    snapshot_heap_bytes,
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
use crate::search_results::SearchState;
/// Import an item used by this module.
use crate::variants::{
    ProtoSnapshot,
    SearchCache,
    first_characters_by_size,
};

/// Measure one-character answer choices for one run at the million-track scale.
pub fn run_onechar(run: usize) {
    let names: Vec<String> = million_names();
    let extra: Vec<String> = extra_names();
    let queries: Vec<String> = one_char_equality_queries(&names);
    line( "INFO", &[ ("mode", "onechar".to_string()), ("run", run.to_string()), ("tracks", names.len().to_string()), ("extra", extra.len().to_string()), ("queries", queries.join(",")), ], );
    let extra_batch_names: &[String] = extra.as_slice();
    let mut whole_with_extra = whole_index_of(&names);
    whole_with_extra.append(prepare_batch(extra_batch_names));
    let expected_after_k: SearchState = whole_with_extra.search("k");

    for parts_count in [1_usize, 16, 100] {
        let (mut holders, uncached_snapshot, carried_snapshot, uncached_append_ms, carried_append_ms, part_sizes) =
            OneCharHolders::build(&names, parts_count);
        let part_count_text: String = parts_count.to_string();
        line( "PARTS", &[ ("mode", "onechar".to_string()), ("run", run.to_string()), ("parts", part_count_text.clone()), ("part_sizes", format!("{:?}", part_sizes)), ("uncached_append_median_ms", fmt_ms(stats(&uncached_append_ms).1)), ("carried_append_median_ms", fmt_ms(stats(&carried_append_ms).1)), ("snapshot_heap_bytes", snapshot_heap_bytes(&uncached_snapshot).to_string()), ("carried_snapshot_heap_bytes", snapshot_heap_bytes(&carried_snapshot).to_string()), ], );

        let whole_cold = whole_index_of(&names);
        let arm_names: [&str; 5] = [
            "uncached",
            "part_carried",
            "cache_cleared",
            "cache_carried",
            "warm_up",
        ];
        let whole_first: bool = (run + parts_count) % 2 == 0;
        let order: &str = if whole_first { "control-first" } else { "arm-first" };
        let mut whole_cold_ms: f64 = 0.0;
        let mut whole_cold_state: Option<SearchState> = None;
        let mut cold_arms: Vec<(&str, f64, SearchState)> = Vec::new();
        if whole_first {
            let (ms, state) = crate::timed_search!(whole_cold.search("k"));
            whole_cold_ms = ms;
            whole_cold_state = Some(state);
        }
        for arm in arm_names {
            let (ms, state) = crate::timed_search!(holders.search(arm, "k"));
            cold_arms.push((arm, ms, state));
        }
        if !whole_first {
            let (ms, state) = crate::timed_search!(whole_cold.search("k"));
            whole_cold_ms = ms;
            whole_cold_state = Some(state);
        }
        line( "HEAP", &[ ("mode", "onechar".to_string()), ("run", run.to_string()), ("parts", part_count_text.clone()), ("whole_heap_bytes", whole_cold.heap_bytes().to_string()), ("snapshot_heap_bytes", snapshot_heap_bytes(&uncached_snapshot).to_string()), ], );
        // Warm every character on the parts holder and on the whole control in alternating order.
        let mut warm_chars: Vec<char> = Vec::new();
        for (character, _size) in first_characters_by_size(&uncached_snapshot) {
            warm_chars.push(character);
        }
        let warm_snapshot: Arc<ProtoSnapshot> = holders.warm_filled.snapshot.load_full();
        let warm_ctrl_first: bool = (run + parts_count) % 2 == 1;
        let warm_pair_order: &str = if warm_ctrl_first { "control-first" } else { "arm-first" };
        let (whole_all_ms, warm_steps, warm_times) = if warm_ctrl_first {
            let whole_ms: f64 = warm_whole_characters(&whole_cold, &warm_chars);
            let (steps, times) = warm_all(&warm_snapshot, &holders.warm_filled.cache);
            (whole_ms, steps, times)
        } else {
            let (steps, times) = warm_all(&warm_snapshot, &holders.warm_filled.cache);
            let whole_ms: f64 = warm_whole_characters(&whole_cold, &warm_chars);
            (whole_ms, steps, times)
        };
        let warm_total_ms: f64 = warm_times.iter().sum::<f64>();
        let (warm_min, warm_median, warm_max) = if warm_times.is_empty() {
            (0.0, 0.0, 0.0)
        } else {
            stats(&warm_times)
        };
        line( "WARMUP_PAIR", &[ ("mode", "onechar".to_string()), ("run", run.to_string()), ("parts", part_count_text.clone()), ("arm", "warm_up".to_string()), ("order", warm_pair_order.to_string()), ("ctrl_ms", fmt_ms(whole_all_ms)), ("arm_ms", fmt_ms(warm_total_ms)), ], );
        let expected: HashMap<String, SearchState> = expected_states(&whole_cold, &queries);
        let expected_k: &SearchState = &expected["k"];
        assert_eq!(whole_cold_state.as_ref(), Some(expected_k), "whole cold k equals whole k");
        for (arm, arm_ms, state) in &cold_arms {
            assert_eq!(state, expected_k, "cold {arm} k equals whole index");
            line( "PAIR", &[ ("mode", "onechar".to_string()), ("run", run.to_string()), ("parts", part_count_text.clone()), ("arm", arm.to_string()), ("query", "k".to_string()), ("kind", "cold".to_string()), ("order", order.to_string()), ("repeat", "0".to_string()), ("ctrl_ms", fmt_ms(whole_cold_ms)), ("arm_ms", fmt_ms(*arm_ms)), ], );
        }
        line( "WARMUP", &[ ("mode", "onechar".to_string()), ("run", run.to_string()), ("parts", part_count_text.clone()), ("arm", "warm_up".to_string()), ("steps", warm_steps.to_string()), ("total_ms", fmt_ms(warm_total_ms)), ("step_min_ms", fmt_ms(warm_min)), ("step_median_ms", fmt_ms(warm_median)), ("step_max_ms", fmt_ms(warm_max)), ("cache_heap_bytes", cache_heap_bytes(&holders.warm_filled.cache).to_string()), ], );
        let (warm_filled_ms, warm_filled_state) = crate::timed_search!(holders.search("warm_filled", "k"));
        assert_eq!(&warm_filled_state, expected_k, "warm-filled k equals whole index");
        let warm_order: &str = if (run + parts_count) % 2 == 0 { "arm-first" } else { "control-first" };
        let (ctrl_side_ms, ctrl_side_state) = crate::timed_search!(whole_cold.search("k"));
        assert_eq!(&ctrl_side_state, expected_k, "whole warm k equals whole k");
        line( "PAIR", &[ ("mode", "onechar".to_string()), ("run", run.to_string()), ("parts", part_count_text.clone()), ("arm", "warm_filled".to_string()), ("query", "k".to_string()), ("kind", "warm_filled".to_string()), ("order", warm_order.to_string()), ("repeat", "0".to_string()), ("ctrl_ms", fmt_ms(ctrl_side_ms)), ("arm_ms", fmt_ms(warm_filled_ms)), ], );

        // Memory after one query and after warming every character.
        line( "MEM", &[ ("mode", "onechar".to_string()), ("run", run.to_string()), ("parts", part_count_text.clone()), ("arm", "uncached".to_string()), ("label", "snapshot".to_string()), ("bytes", snapshot_heap_bytes(&uncached_snapshot).to_string()), ], );
        line( "MEM", &[ ("mode", "onechar".to_string()), ("run", run.to_string()), ("parts", part_count_text.clone()), ("arm", "part_carried".to_string()), ("label", "snapshot".to_string()), ("bytes", snapshot_heap_bytes(&carried_snapshot).to_string()), ], );
        line( "MEM", &[ ("mode", "onechar".to_string()), ("run", run.to_string()), ("parts", part_count_text.clone()), ("arm", "search_cache".to_string()), ("label", "one_char".to_string()), ("bytes", cache_heap_bytes(&holders.cache_carried.cache).to_string()), ], );
        line( "MEM", &[ ("mode", "onechar".to_string()), ("run", run.to_string()), ("parts", part_count_text.clone()), ("arm", "search_cache".to_string()), ("label", "warmed_all".to_string()), ("bytes", cache_heap_bytes(&holders.warm_filled.cache).to_string()), ], );

        // Repeated first keystroke pairs alternating control and arm order.
        let repeated_arms: [&str; 6] = [
            "uncached",
            "part_carried",
            "cache_cleared",
            "cache_carried",
            "warm_up",
            "warm_filled",
        ];
        for (arm_index, arm) in repeated_arms.iter().enumerate() {
            for repeat in 0..REPEATS {
                let ctrl_first: bool = (repeat + arm_index + run + parts_count) % 2 == 0;
                let order_text: &str = if ctrl_first { "control-first" } else { "arm-first" };
                let (ctrl_ms, ctrl_state, arm_ms, arm_state) = if ctrl_first {
                    let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_cold.search("k"));
                    let (arm_ms, arm_state) = crate::timed_search!(holders.search(arm, "k"));
                    (ctrl_ms, ctrl_state, arm_ms, arm_state)
                } else {
                    let (arm_ms, arm_state) = crate::timed_search!(holders.search(arm, "k"));
                    let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_cold.search("k"));
                    (ctrl_ms, ctrl_state, arm_ms, arm_state)
                };
                assert_eq!(&ctrl_state, expected_k, "control k equals whole index");
                assert_eq!(&arm_state, expected_k, "repeated {arm} k equals whole index");
                line( "PAIR", &[ ("mode", "onechar".to_string()), ("run", run.to_string()), ("parts", part_count_text.clone()), ("arm", arm.to_string()), ("query", "k".to_string()), ("kind", "repeated".to_string()), ("order", order_text.to_string()), ("repeat", repeat.to_string()), ("ctrl_ms", fmt_ms(ctrl_ms)), ("arm_ms", fmt_ms(arm_ms)), ], );
            }
        }

        // Equality for all queries across every arm.
        let equality_arms: [&str; 6] = [
            "uncached",
            "part_carried",
            "cache_cleared",
            "cache_carried",
            "warm_up",
            "warm_filled",
        ];
        for arm in equality_arms {
            for query in &queries {
                let state: SearchState = holders.search(arm, query);
                assert_eq!(&state, &expected[query], "equality for {arm} and {query:?}");
            }
            line( "EQUALITY_ARM", &[ ("mode", "onechar".to_string()), ("run", run.to_string()), ("parts", part_count_text.clone()), ("arm", arm.to_string()), ("queries", queries.join(",")), ("ok", "true".to_string()), ], );
        }
        if parts_count == 16 {
            measure_race(run, parts_count, &uncached_snapshot, expected_k);
        }

        let warm_cache_map: SearchCache = holders.warm_filled.cache.clone_map();
        measure_onechar_append(run, parts_count, &part_count_text, &uncached_snapshot, &carried_snapshot, &warm_cache_map, extra_batch_names, &whole_with_extra, &expected_after_k);
    }
}
