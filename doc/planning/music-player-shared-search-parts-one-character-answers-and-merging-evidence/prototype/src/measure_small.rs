//! Cost of each choice at the owner's library size:
//! 4,100 generated names in one part.

/// Import an item used by this module.
use std::collections::HashMap;
/// Import an item used by this module.
use std::sync::Arc;
/// Import an item used by this module.
use std::time::Instant;

/// Import an item used by this module.
use arc_swap::ArcSwap;

/// Import an item used by this module.
use crate::helpers::{
    REPEATS,
    SMALL_TRACKS,
    expected_states,
    small_names,
    warm_whole_characters,
    whole_index_of,
};
/// Import an item used by this module.
use crate::small_after_append::measure_small_after_append;
/// Import an item used by this module.
use crate::small_merge::measure_small_merge;
/// Import an item used by this module.
use crate::small_support::{part_from_batch, small_queries, warm_all};
/// Import an item used by this module.
use crate::memory::{
    cache_heap_bytes,
    snapshot_heap_bytes,
};
/// Import an item used by this module.
use crate::merge::{
};
/// Import an item used by this module.
use crate::reporting::{
    fmt_ms,
    line,
    stats,
};
/// Import an item used by this module.
use crate::search_index::SearchIndex;
/// Import an item used by this module.
use crate::search_index_batch::prepare_batch;
/// Import an item used by this module.
use crate::search_results::SearchState;
/// Import an item used by this module.
use crate::variants::{
    CachedParts,
    PartCarriedParts,
    ProtoPart,
    ProtoSnapshot,
    SearchCache,
    UncachedParts,
    first_characters_by_size,
};

/// Build a cached holder sharing the owner-size baseline snapshot.
fn make_cached_small(base: &ProtoSnapshot, clear: bool) -> CachedParts {
    return CachedParts {
        snapshot: ArcSwap::from_pointee(base.share()),
        cache: SearchCache::new(),
        clear_cache_on_append: clear,
    };
}

/// Search one named owner-size one-character arm.
fn search_small_arm(
    uncached: &UncachedParts,
    carried: &PartCarriedParts,
    cache_cleared: &CachedParts,
    cache_carried: &CachedParts,
    warm_after_cold: &CachedParts,
    warm_filled: &CachedParts,
    arm: &str,
    query: &str,
) -> SearchState {
    return match arm {
        "uncached" => uncached.search(query),
        "part_carried" => carried.search(query),
        "cache_cleared" => cache_cleared.search(query),
        "cache_carried" => cache_carried.search(query),
        "warm_up" => warm_after_cold.search(query),
        "warm_filled" => warm_filled.search(query),
        other => panic!("unknown small arm {other}"),
    };
}

/// Time one owner-size baseline append with a prepared extra batch.
fn time_owner_baseline(extra_batch_names: &[String], baseline_snapshot: &ProtoSnapshot) -> f64 {
    let batch = prepare_batch(extra_batch_names);
    let started: Instant = Instant::now();
    let part: Arc<ProtoPart> = part_from_batch(SMALL_TRACKS, batch, false);
    let next: ProtoSnapshot = baseline_snapshot.with_part(part);
    let ms: f64 = started.elapsed().as_secs_f64() * 1000.0;
    drop(std::hint::black_box(next));
    return ms;
}

/// Time one owner-size arm append with a prepared extra batch.
fn time_owner_arm(
    arm: &str,
    extra_batch_names: &[String],
    baseline_snapshot: &ProtoSnapshot,
    carried_snapshot: &ProtoSnapshot,
    warm_cache: &SearchCache,
) -> f64 {
    return match arm {
        "part_carried" => {
            let batch = prepare_batch(extra_batch_names);
            let started: Instant = Instant::now();
            let part: Arc<ProtoPart> = part_from_batch(SMALL_TRACKS, batch, true);
            let next: ProtoSnapshot = carried_snapshot.with_part(part);
            let ms: f64 = started.elapsed().as_secs_f64() * 1000.0;
            drop(std::hint::black_box(next));
            ms
        }
        "cache_cleared" | "cache_carried" | "warm_up" => {
            let wrapper: CachedParts = CachedParts {
                snapshot: ArcSwap::from_pointee(baseline_snapshot.share()),
                cache: warm_cache.clone_map(),
                clear_cache_on_append: arm == "cache_cleared",
            };
            let batch = prepare_batch(extra_batch_names);
            let started: Instant = Instant::now();
            let accepted: bool = wrapper.append(SMALL_TRACKS, batch);
            let ms: f64 = started.elapsed().as_secs_f64() * 1000.0;
            assert!(accepted);
            drop(std::hint::black_box(wrapper));
            ms
        }
        other => panic!("unknown owner append arm {other}"),
    };
}

/// Measure each choice at 4,100 generated names.
pub fn run_small(run: usize) {
    let names: Vec<String> = small_names();
    let extra: Vec<String> = small_names();
    let queries: Vec<String> = small_queries(&names);
    line( "INFO", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("tracks", names.len().to_string()), ("queries", queries.join(",")), ], );
    let whole: SearchIndex = whole_index_of(&names);
    let expected: HashMap<String, SearchState> = expected_states(&whole, &queries);

    // One part snapshots for each one-character holder.
    let batch_baseline = prepare_batch(&names);
    let mut baseline_snapshot: ProtoSnapshot = ProtoSnapshot::empty(1);
    let started_baseline: Instant = Instant::now();
    let baseline_part: Arc<ProtoPart> = part_from_batch(0, batch_baseline, false);
    baseline_snapshot = baseline_snapshot.with_part(baseline_part);
    let baseline_build_ms: f64 = started_baseline.elapsed().as_secs_f64() * 1000.0;

    let batch_carried = prepare_batch(&names);
    let mut carried_snapshot: ProtoSnapshot = ProtoSnapshot::empty(1);
    let started_carried: Instant = Instant::now();
    let carried_part: Arc<ProtoPart> = part_from_batch(0, batch_carried, true);
    carried_snapshot = carried_snapshot.with_part(carried_part);
    let carried_build_ms: f64 = started_carried.elapsed().as_secs_f64() * 1000.0;

    let uncached: UncachedParts = UncachedParts {
        snapshot: ArcSwap::from_pointee(baseline_snapshot.share()),
    };
    let carried: PartCarriedParts = PartCarriedParts {
        snapshot: ArcSwap::from_pointee(carried_snapshot.share()),
    };
    let cache_cleared: CachedParts = make_cached_small(&baseline_snapshot, true);
    let cache_carried: CachedParts = make_cached_small(&baseline_snapshot, false);
    let warm_after_cold: CachedParts = make_cached_small(&baseline_snapshot, false);
    let warm_filled: CachedParts = make_cached_small(&baseline_snapshot, false);

    line( "BUILD", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("arm", "uncached".to_string()), ("prepared_part_append_ms", fmt_ms(baseline_build_ms)), ("snapshot_heap_bytes", snapshot_heap_bytes(&baseline_snapshot).to_string()), ], );
    line( "BUILD", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("arm", "part_carried".to_string()), ("prepared_part_append_ms", fmt_ms(carried_build_ms)), ("snapshot_heap_bytes", snapshot_heap_bytes(&carried_snapshot).to_string()), ], );
    line( "BUILD_COST", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("arms_delta_ms", fmt_ms(carried_build_ms - baseline_build_ms)), ("answers_bytes", (snapshot_heap_bytes(&carried_snapshot) - snapshot_heap_bytes(&baseline_snapshot)).to_string()), ], );
    line( "HEAP", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("whole_heap_bytes", whole.heap_bytes().to_string()), ("snapshot_heap_bytes", snapshot_heap_bytes(&baseline_snapshot).to_string()), ], );


    // Cold first keystroke paired with a fresh whole index.
    let mut whole_cold: SearchIndex = whole_index_of(&names);
    let arm_names: [&str; 5] = [
        "uncached",
        "part_carried",
        "cache_cleared",
        "cache_carried",
        "warm_up",
    ];
    let whole_first: bool = run % 2 == 0;
    let order_text: &str = if whole_first { "control-first" } else { "arm-first" };
    let mut whole_cold_ms: f64 = 0.0;
    let mut whole_cold_state: Option<SearchState> = None;
    let mut cold_arms: Vec<(&str, f64, SearchState)> = Vec::new();
    if whole_first {
        let (ms, state) = crate::timed_search!(whole_cold.search("k"));
        whole_cold_ms = ms;
        whole_cold_state = Some(state);
    }
    for arm in arm_names {
        let (ms, state) = crate::timed_search!(search_small_arm(&uncached, &carried, &cache_cleared, &cache_carried, &warm_after_cold, &warm_filled, arm, "k"));
        cold_arms.push((arm, ms, state));
    }
    if !whole_first {
        let (ms, state) = crate::timed_search!(whole_cold.search("k"));
        whole_cold_ms = ms;
        whole_cold_state = Some(state);
    }
    let expected_cold: SearchState = expected["k"].clone();
    assert_eq!(whole_cold_state.as_ref(), Some(&expected_cold), "whole cold k equals expected");
    for (arm, arm_ms, state) in &cold_arms {
        assert_eq!(state, &expected_cold, "cold {arm} k equals whole index");
        line( "PAIR", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("parts", "1".to_string()), ("arm", arm.to_string()), ("query", "k".to_string()), ("kind", "cold".to_string()), ("order", order_text.to_string()), ("repeat", "0".to_string()), ("ctrl_ms", fmt_ms(whole_cold_ms)), ("arm_ms", fmt_ms(*arm_ms)), ], );
    }

    // Warm-up fill from empty cache paired with warming every character on the whole control.
    let mut warm_chars: Vec<char> = Vec::new();
    for (character, _size) in first_characters_by_size(&baseline_snapshot) {
        warm_chars.push(character);
    }
    let warm_snapshot: Arc<ProtoSnapshot> = warm_filled.snapshot.load_full();
    let warm_ctrl_first: bool = run % 2 == 1;
    let warm_pair_order: &str = if warm_ctrl_first { "control-first" } else { "arm-first" };
    let (whole_all_ms, warm_steps, warm_times) = if warm_ctrl_first {
        let whole_ms: f64 = warm_whole_characters(&whole_cold, &warm_chars);
        let (steps, times) = warm_all(&warm_snapshot, &warm_filled.cache);
        (whole_ms, steps, times)
    } else {
        let (steps, times) = warm_all(&warm_snapshot, &warm_filled.cache);
        let whole_ms: f64 = warm_whole_characters(&whole_cold, &warm_chars);
        (whole_ms, steps, times)
    };
    let warm_total_ms: f64 = warm_times.iter().sum::<f64>();
    let (warm_min, warm_median, warm_max) = if warm_times.is_empty() {
        (0.0, 0.0, 0.0)
    } else {
        stats(&warm_times)
    };
    line( "WARMUP_PAIR", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("parts", "1".to_string()), ("arm", "warm_up".to_string()), ("order", warm_pair_order.to_string()), ("ctrl_ms", fmt_ms(whole_all_ms)), ("arm_ms", fmt_ms(warm_total_ms)), ], );
    line( "WARMUP", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("parts", "1".to_string()), ("arm", "warm_up".to_string()), ("steps", warm_steps.to_string()), ("total_ms", fmt_ms(warm_total_ms)), ("step_min_ms", fmt_ms(warm_min)), ("step_median_ms", fmt_ms(warm_median)), ("step_max_ms", fmt_ms(warm_max)), ("cache_heap_bytes", cache_heap_bytes(&warm_filled.cache).to_string()), ], );
    let (warm_filled_ms, warm_state) = crate::timed_search!(search_small_arm(&uncached, &carried, &cache_cleared, &cache_carried, &warm_after_cold, &warm_filled, "warm_filled", "k"));
    assert_eq!(&warm_state, &expected_cold, "warm-filled k equals whole index");
    let warm_order: &str = if run % 2 == 0 { "arm-first" } else { "control-first" };
    let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_cold.search("k"));
    assert_eq!(&ctrl_state, &expected_cold, "whole warm k equals expected");
    line( "PAIR", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("parts", "1".to_string()), ("arm", "warm_filled".to_string()), ("query", "k".to_string()), ("kind", "warm_filled".to_string()), ("order", warm_order.to_string()), ("repeat", "0".to_string()), ("ctrl_ms", fmt_ms(ctrl_ms)), ("arm_ms", fmt_ms(warm_filled_ms)), ], );

    // Memory figures.
    line( "MEM", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("arm", "uncached".to_string()), ("label", "snapshot".to_string()), ("bytes", snapshot_heap_bytes(&baseline_snapshot).to_string()), ], );
    line( "MEM", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("arm", "part_carried".to_string()), ("label", "snapshot".to_string()), ("bytes", snapshot_heap_bytes(&carried_snapshot).to_string()), ], );
    line( "MEM", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("arm", "search_cache".to_string()), ("label", "one_char".to_string()), ("bytes", cache_heap_bytes(&cache_carried.cache).to_string()), ], );
    line( "MEM", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("arm", "search_cache".to_string()), ("label", "warmed_all".to_string()), ("bytes", cache_heap_bytes(&warm_filled.cache).to_string()), ], );

    // Repeated first keystroke pairs at the owner's size.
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
            let ctrl_first: bool = (repeat + arm_index + run) % 2 == 0;
            let order: &str = if ctrl_first { "control-first" } else { "arm-first" };
            let (ctrl_ms, ctrl_state, arm_ms, arm_state) = if ctrl_first {
                let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_cold.search("k"));
                let (arm_ms, arm_state) = crate::timed_search!(search_small_arm(&uncached, &carried, &cache_cleared, &cache_carried, &warm_after_cold, &warm_filled, arm, "k"));
                (ctrl_ms, ctrl_state, arm_ms, arm_state)
            } else {
                let (arm_ms, arm_state) = crate::timed_search!(search_small_arm(&uncached, &carried, &cache_cleared, &cache_carried, &warm_after_cold, &warm_filled, arm, "k"));
                let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_cold.search("k"));
                (ctrl_ms, ctrl_state, arm_ms, arm_state)
            };
            assert_eq!(&ctrl_state, &expected_cold, "whole repeated k equals expected");
            assert_eq!(&arm_state, &expected_cold, "repeated {arm} k equals whole index");
            line( "PAIR", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("parts", "1".to_string()), ("arm", arm.to_string()), ("query", "k".to_string()), ("kind", "repeated".to_string()), ("order", order.to_string()), ("repeat", repeat.to_string()), ("ctrl_ms", fmt_ms(ctrl_ms)), ("arm_ms", fmt_ms(arm_ms)), ], );
        }
    }

    // Equality for all queries across every arm.
    for arm in [
        "uncached",
        "part_carried",
        "cache_cleared",
        "cache_carried",
        "warm_up",
        "warm_filled",
    ] {
        for query in &queries {
            let state: SearchState = search_small_arm(&uncached, &carried, &cache_cleared, &cache_carried, &warm_after_cold, &warm_filled, arm, query);
            assert_eq!(&state, &expected[query], "small equality for {arm} and {query:?}");
        }
        line( "EQUALITY_ARM", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("parts", "1".to_string()), ("arm", arm.to_string()), ("queries", queries.join(",")), ("ok", "true".to_string()), ], );
    }

    // Append of one part at owner size, prepared outside the timed append.
    let extra_batch_names: &[String] = extra.as_slice();
    let mut whole_append = whole_index_of(&names);
    let extra_batch = prepare_batch(extra_batch_names);
    let whole_append_started: Instant = Instant::now();
    whole_append.append(extra_batch);
    let whole_append_ms: f64 = whole_append_started.elapsed().as_secs_f64() * 1000.0;
    line( "APPEND_OWNER", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("arm", "whole_index".to_string()), ("append_ms", fmt_ms(whole_append_ms)), ], );
    for arm in ["part_carried", "cache_cleared", "cache_carried", "warm_up"] {
        for repeat in 0..3 {
            let ctrl_first: bool = (repeat + run) % 2 == 0;
            let order: &str = if ctrl_first { "control-first" } else { "arm-first" };
            let (ctrl_ms, arm_ms) = if ctrl_first {
                (time_owner_baseline(extra_batch_names, &baseline_snapshot), time_owner_arm(arm, extra_batch_names, &baseline_snapshot, &carried_snapshot, &warm_filled.cache))
            } else {
                let arm_ms = time_owner_arm(arm, extra_batch_names, &baseline_snapshot, &carried_snapshot, &warm_filled.cache);
                let ctrl_ms = time_owner_baseline(extra_batch_names, &baseline_snapshot);
                (ctrl_ms, arm_ms)
            };
            line( "PAIR", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("parts", "1".to_string()), ("arm", arm.to_string()), ("query", "append".to_string()), ("kind", "append".to_string()), ("order", order.to_string()), ("repeat", repeat.to_string()), ("ctrl_ms", fmt_ms(ctrl_ms)), ("arm_ms", fmt_ms(arm_ms)), ], );
        }
    }

    let mut whole_with_extra: SearchIndex = whole_index_of(&names);
    whole_with_extra.append(prepare_batch(&extra));
    let expected_after_k: SearchState = whole_with_extra.search("k");
    let extra_batch_names: &[String] = extra.as_slice();
    let warm_cache_map: SearchCache = warm_filled.cache.clone_map();
    measure_small_after_append(run, &baseline_snapshot, &carried_snapshot, &warm_cache_map, extra_batch_names, &whole_with_extra, &expected_after_k);
    measure_small_merge(run, &names, &carried_snapshot, &whole, &queries, &expected);
}
