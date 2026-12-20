//! What one added part costs each one-character answer choice.

/// Import an item used by this module.
use std::sync::Arc;
/// Import an item used by this module.
use std::time::Instant;

/// Import an item used by this module.
use arc_swap::ArcSwap;

/// Import an item used by this module.
use crate::helpers::APPEND_REPEATS;
/// Import an item used by this module.
use crate::reporting::{fmt_ms, line, stats};
/// Import an item used by this module.
use crate::search_index::SearchIndex;
/// Import an item used by this module.
use crate::search_index_batch::prepare_batch;
/// Import an item used by this module.
use crate::search_results::SearchState;
/// Import an item used by this module.
use crate::variants::{
    CachedParts, ProtoPart, ProtoSnapshot, SearchCache, search_part_carried, search_uncached,
    search_with_cache,
};
/// Import an item used by this module.
use crate::onechar_support::{extra_part, warm_all};

/// Time one baseline parts append with a prepared extra batch.
fn time_baseline_append(
    extra_batch_names: &[String],
    base_tracks: usize,
    uncached_snapshot: &ProtoSnapshot,
) -> f64 {
    let batch = prepare_batch(extra_batch_names);
    let started: Instant = Instant::now();
    let part: Arc<ProtoPart> = extra_part(base_tracks, batch, false);
    let next: ProtoSnapshot = uncached_snapshot.with_part(part);
    let ms: f64 = started.elapsed().as_secs_f64() * 1000.0;
    drop(std::hint::black_box(next));
    return ms;
}

/// Time one answer-holder append with a prepared extra batch.
fn time_arm_append(
    arm: &str,
    extra_batch_names: &[String],
    base_tracks: usize,
    uncached_snapshot: &ProtoSnapshot,
    carried_snapshot: &ProtoSnapshot,
    warm_cache_map: &SearchCache,
) -> f64 {
    return match arm {
        "part_carried" => {
            let batch = prepare_batch(extra_batch_names);
            let started: Instant = Instant::now();
            let part: Arc<ProtoPart> = extra_part(base_tracks, batch, true);
            let next: ProtoSnapshot = carried_snapshot.with_part(part);
            let ms: f64 = started.elapsed().as_secs_f64() * 1000.0;
            drop(std::hint::black_box(next));
            ms
        }
        "cache_cleared" | "cache_carried" | "warm_up" => {
            let wrapper: CachedParts = CachedParts {
                snapshot: ArcSwap::from_pointee(uncached_snapshot.share()),
                cache: warm_cache_map.clone_map(),
                clear_cache_on_append: arm == "cache_cleared",
            };
            let batch = prepare_batch(extra_batch_names);
            let started: Instant = Instant::now();
            let accepted: bool = wrapper.append(base_tracks, batch);
            let ms: f64 = started.elapsed().as_secs_f64() * 1000.0;
            assert!(accepted, "append accepts the expected count");
            drop(std::hint::black_box(wrapper));
            ms
        }
        other => panic!("unknown append arm {other}"),
    };
}

/// Measure appending one extra part after the warmed cache and the next first keystroke.
pub fn measure_onechar_append(
    run: usize,
    parts_count: usize,
    part_count_text: &str,
    uncached_snapshot: &ProtoSnapshot,
    carried_snapshot: &ProtoSnapshot,
    warm_cache_map: &SearchCache,
    extra_batch_names: &[String],
    whole_with_extra: &SearchIndex,
    expected_after_k: &SearchState,
) {
    // Append cost pairs against the baseline parts append.
    let base_tracks: usize = uncached_snapshot.track_count;
        for (arm_index, arm) in ["part_carried", "cache_cleared", "cache_carried", "warm_up"].iter().enumerate() {
            for repeat in 0..APPEND_REPEATS {
                let ctrl_first: bool = (repeat + arm_index + run + parts_count) % 2 == 0;
                let order_text: &str = if ctrl_first { "control-first" } else { "arm-first" };
                let (ctrl_ms, arm_ms) = if ctrl_first {
                    let ctrl_ms = time_baseline_append(extra_batch_names, base_tracks, uncached_snapshot);
                    let arm_ms = time_arm_append(arm, extra_batch_names, base_tracks, uncached_snapshot, carried_snapshot, warm_cache_map);
                    (ctrl_ms, arm_ms)
                } else {
                    let arm_ms = time_arm_append(arm, extra_batch_names, base_tracks, uncached_snapshot, carried_snapshot, warm_cache_map);
                    let ctrl_ms = time_baseline_append(extra_batch_names, base_tracks, uncached_snapshot);
                    (ctrl_ms, arm_ms)
                };
                line( "PAIR", &[ ("mode", "onechar".to_string()), ("run", run.to_string()), ("parts", part_count_text.to_string()), ("arm", arm.to_string()), ("query", "append".to_string()), ("kind", "append".to_string()), ("order", order_text.to_string()), ("repeat", repeat.to_string()), ("ctrl_ms", fmt_ms(ctrl_ms)), ("arm_ms", fmt_ms(arm_ms)), ], );
            }
        }

        // What one added part costs the next first keystroke, and warm-up's delta time.
        let after_append_snapshot_uncached: ProtoSnapshot = {
            let batch = prepare_batch(extra_batch_names);
            let part: Arc<ProtoPart> = extra_part(base_tracks, batch, false);
            uncached_snapshot.with_part(part)
        };
        let after_append_snapshot_carried: ProtoSnapshot = {
            let batch = prepare_batch(extra_batch_names);
            let part: Arc<ProtoPart> = extra_part(base_tracks, batch, true);
            carried_snapshot.with_part(part)
        };
        let warm_cache_map: SearchCache = warm_cache_map.clone_map();
        for (arm_index, arm) in ["uncached", "part_carried", "cache_cleared", "cache_carried", "warm_up"].iter().enumerate() {
            let mut warm_delta_samples: Vec<f64> = Vec::new();
            let mut warm_delta_steps: usize = 0;
            for repeat in 0..APPEND_REPEATS {
                let ctrl_first: bool = (repeat + arm_index + run + parts_count) % 2 == 0;
                let order_text: &str = if ctrl_first { "control-first" } else { "arm-first" };
                let warm_cache: SearchCache = warm_cache_map.clone_map();
                let (arm_ms, arm_state, ctrl_ms, ctrl_state) = match *arm {
                    "uncached" => {
                        let snapshot_after: ProtoSnapshot = after_append_snapshot_uncached.share();
                        let (arm_ms, arm_state, ctrl_ms, ctrl_state) = if ctrl_first {
                            let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_with_extra.search("k"));
                            let (arm_ms, arm_state) = crate::timed_search!(search_uncached(&snapshot_after, "k"));
                            (arm_ms, arm_state, ctrl_ms, ctrl_state)
                        } else {
                            let (arm_ms, arm_state) = crate::timed_search!(search_uncached(&snapshot_after, "k"));
                            let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_with_extra.search("k"));
                            (arm_ms, arm_state, ctrl_ms, ctrl_state)
                        };
                        (arm_ms, arm_state, ctrl_ms, ctrl_state)
                    }
                    "part_carried" => {
                        let snapshot_after: ProtoSnapshot = after_append_snapshot_carried.share();
                        let (arm_ms, arm_state, ctrl_ms, ctrl_state) = if ctrl_first {
                            let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_with_extra.search("k"));
                            let (arm_ms, arm_state) = crate::timed_search!(search_part_carried(&snapshot_after, "k"));
                            (arm_ms, arm_state, ctrl_ms, ctrl_state)
                        } else {
                            let (arm_ms, arm_state) = crate::timed_search!(search_part_carried(&snapshot_after, "k"));
                            let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_with_extra.search("k"));
                            (arm_ms, arm_state, ctrl_ms, ctrl_state)
                        };
                        (arm_ms, arm_state, ctrl_ms, ctrl_state)
                    }
                    "cache_cleared" => {
                        let snapshot_after: ProtoSnapshot = after_append_snapshot_uncached.share();
                        let cache: SearchCache = SearchCache::new();
                        let (arm_ms, arm_state, ctrl_ms, ctrl_state) = if ctrl_first {
                            let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_with_extra.search("k"));
                            let (arm_ms, arm_state) = crate::timed_search!(search_with_cache(&snapshot_after, &cache, "k"));
                            (arm_ms, arm_state, ctrl_ms, ctrl_state)
                        } else {
                            let (arm_ms, arm_state) = crate::timed_search!(search_with_cache(&snapshot_after, &cache, "k"));
                            let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_with_extra.search("k"));
                            (arm_ms, arm_state, ctrl_ms, ctrl_state)
                        };
                        (arm_ms, arm_state, ctrl_ms, ctrl_state)
                    }
                    "cache_carried" => {
                        let snapshot_after: ProtoSnapshot = after_append_snapshot_uncached.share();
                        let (arm_ms, arm_state, ctrl_ms, ctrl_state) = if ctrl_first {
                            let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_with_extra.search("k"));
                            let (arm_ms, arm_state) = crate::timed_search!(search_with_cache(&snapshot_after, &warm_cache, "k"));
                            (arm_ms, arm_state, ctrl_ms, ctrl_state)
                        } else {
                            let (arm_ms, arm_state) = crate::timed_search!(search_with_cache(&snapshot_after, &warm_cache, "k"));
                            let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_with_extra.search("k"));
                            (arm_ms, arm_state, ctrl_ms, ctrl_state)
                        };
                        (arm_ms, arm_state, ctrl_ms, ctrl_state)
                    }
                    "warm_up" => {
                        let snapshot_after: ProtoSnapshot = after_append_snapshot_uncached.share();
                        let warm_started: Instant = Instant::now();
                        let (steps, _times) = warm_all(&snapshot_after, &warm_cache);
                        warm_delta_samples.push(warm_started.elapsed().as_secs_f64() * 1000.0);
                        warm_delta_steps = steps;
                        let (arm_ms, arm_state, ctrl_ms, ctrl_state) = if ctrl_first {
                            let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_with_extra.search("k"));
                            let (arm_ms, arm_state) = crate::timed_search!(search_with_cache(&snapshot_after, &warm_cache, "k"));
                            (arm_ms, arm_state, ctrl_ms, ctrl_state)
                        } else {
                            let (arm_ms, arm_state) = crate::timed_search!(search_with_cache(&snapshot_after, &warm_cache, "k"));
                            let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_with_extra.search("k"));
                            (arm_ms, arm_state, ctrl_ms, ctrl_state)
                        };
                        (arm_ms, arm_state, ctrl_ms, ctrl_state)
                    }
                    other => panic!("unknown after-append arm {other}"),
                };
                assert_eq!(&ctrl_state, expected_after_k, "whole after-append k equals whole index");
                assert_eq!(&arm_state, expected_after_k, "after-append {arm} k equals whole index");
                line( "PAIR", &[ ("mode", "onechar".to_string()), ("run", run.to_string()), ("parts", part_count_text.to_string()), ("arm", arm.to_string()), ("query", "k".to_string()), ("kind", "after_append_search".to_string()), ("order", order_text.to_string()), ("repeat", repeat.to_string()), ("ctrl_ms", fmt_ms(ctrl_ms)), ("arm_ms", fmt_ms(arm_ms)), ], );
            }
            if *arm == "warm_up" && !warm_delta_samples.is_empty() {
                let (min, median, max) = stats(&warm_delta_samples);
                line( "WARM_DELTA", &[ ("mode", "onechar".to_string()), ("run", run.to_string()), ("parts", part_count_text.to_string()), ("arm", "warm_up".to_string()), ("steps", warm_delta_steps.to_string()), ("min_ms", fmt_ms(min)), ("median_ms", fmt_ms(median)), ("max_ms", fmt_ms(max)), ], );
            }
        }

}
