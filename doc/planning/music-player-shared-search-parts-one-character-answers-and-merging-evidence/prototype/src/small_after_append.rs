//! The first keystroke after one added part at owner size.

/// Import an item used by this module.
use std::sync::Arc;
/// Import an item used by this module.
use std::time::Instant;

/// Import an item used by this module.
use crate::helpers::SMALL_TRACKS;
/// Import an item used by this module.
use crate::reporting::{fmt_ms, line};
/// Import an item used by this module.
use crate::search_index::SearchIndex;
/// Import an item used by this module.
use crate::search_index_batch::prepare_batch;
/// Import an item used by this module.
use crate::search_results::SearchState;
/// Import an item used by this module.
use crate::variants::{
    ProtoPart, ProtoSnapshot, SearchCache, search_part_carried, search_uncached, search_with_cache,
};
/// Import an item used by this module.
use crate::small_support::{part_from_batch, warm_all};

/// Measure what one added part costs the first keystroke at owner size.
pub fn measure_small_after_append(
    run: usize,
    baseline_snapshot: &ProtoSnapshot,
    carried_snapshot: &ProtoSnapshot,
    warm_cache_map: &SearchCache,
    extra_batch_names: &[String],
    whole_with_extra: &SearchIndex,
    expected_after_k: &SearchState,
) {
    let after_snapshot_uncached: ProtoSnapshot = {
        let batch = prepare_batch(extra_batch_names);
        let part: Arc<ProtoPart> = part_from_batch(SMALL_TRACKS, batch, false);
        baseline_snapshot.with_part(part)
    };
    let after_snapshot_carried: ProtoSnapshot = {
        let batch = prepare_batch(extra_batch_names);
        let part: Arc<ProtoPart> = part_from_batch(SMALL_TRACKS, batch, true);
        carried_snapshot.with_part(part)
    };
    for (arm_index, arm) in ["uncached", "part_carried", "cache_cleared", "cache_carried", "warm_up"].iter().enumerate() {
        for repeat in 0..3 {
            let ctrl_first: bool = (repeat + arm_index + run) % 2 == 0;
            let order: &str = if ctrl_first { "control-first" } else { "arm-first" };
            let warm_cache: SearchCache = warm_cache_map.clone_map();
            let (arm_ms, arm_state, ctrl_ms, ctrl_state) = match *arm {
                "uncached" => {
                    let snapshot_after: ProtoSnapshot = after_snapshot_uncached.share();
                    if ctrl_first {
                        let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_with_extra.search("k"));
                        let (arm_ms, arm_state) = crate::timed_search!(search_uncached(&snapshot_after, "k"));
                        (arm_ms, arm_state, ctrl_ms, ctrl_state)
                    } else {
                        let (arm_ms, arm_state) = crate::timed_search!(search_uncached(&snapshot_after, "k"));
                        let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_with_extra.search("k"));
                        (arm_ms, arm_state, ctrl_ms, ctrl_state)
                    }
                }
                "part_carried" => {
                    let snapshot_after: ProtoSnapshot = after_snapshot_carried.share();
                    if ctrl_first {
                        let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_with_extra.search("k"));
                        let (arm_ms, arm_state) = crate::timed_search!(search_part_carried(&snapshot_after, "k"));
                        (arm_ms, arm_state, ctrl_ms, ctrl_state)
                    } else {
                        let (arm_ms, arm_state) = crate::timed_search!(search_part_carried(&snapshot_after, "k"));
                        let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_with_extra.search("k"));
                        (arm_ms, arm_state, ctrl_ms, ctrl_state)
                    }
                }
                "cache_cleared" => {
                    let snapshot_after: ProtoSnapshot = after_snapshot_uncached.share();
                    let cache: SearchCache = SearchCache::new();
                    if ctrl_first {
                        let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_with_extra.search("k"));
                        let (arm_ms, arm_state) = crate::timed_search!(search_with_cache(&snapshot_after, &cache, "k"));
                        (arm_ms, arm_state, ctrl_ms, ctrl_state)
                    } else {
                        let (arm_ms, arm_state) = crate::timed_search!(search_with_cache(&snapshot_after, &cache, "k"));
                        let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_with_extra.search("k"));
                        (arm_ms, arm_state, ctrl_ms, ctrl_state)
                    }
                }
                "cache_carried" => {
                    let snapshot_after: ProtoSnapshot = after_snapshot_uncached.share();
                    if ctrl_first {
                        let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_with_extra.search("k"));
                        let (arm_ms, arm_state) = crate::timed_search!(search_with_cache(&snapshot_after, &warm_cache, "k"));
                        (arm_ms, arm_state, ctrl_ms, ctrl_state)
                    } else {
                        let (arm_ms, arm_state) = crate::timed_search!(search_with_cache(&snapshot_after, &warm_cache, "k"));
                        let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_with_extra.search("k"));
                        (arm_ms, arm_state, ctrl_ms, ctrl_state)
                    }
                }
                "warm_up" => {
                    let snapshot_after: ProtoSnapshot = after_snapshot_uncached.share();
                    let warm_started: Instant = Instant::now();
                    let (_steps, _times) = warm_all(&snapshot_after, &warm_cache);
                    let warm_delta_ms: f64 = warm_started.elapsed().as_secs_f64() * 1000.0;
                    if repeat == 0 {
                        line( "WARM_DELTA", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("parts", "1".to_string()), ("arm", "warm_up".to_string()), ("total_ms", fmt_ms(warm_delta_ms)), ], );
                    }
                    if ctrl_first {
                        let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_with_extra.search("k"));
                        let (arm_ms, arm_state) = crate::timed_search!(search_with_cache(&snapshot_after, &warm_cache, "k"));
                        (arm_ms, arm_state, ctrl_ms, ctrl_state)
                    } else {
                        let (arm_ms, arm_state) = crate::timed_search!(search_with_cache(&snapshot_after, &warm_cache, "k"));
                        let (ctrl_ms, ctrl_state) = crate::timed_search!(whole_with_extra.search("k"));
                        (arm_ms, arm_state, ctrl_ms, ctrl_state)
                    }
                }
                other => panic!("unknown owner after-append arm {other}"),
            };
            assert_eq!(&ctrl_state, expected_after_k, "whole after-append k equals whole index");
            assert_eq!(&arm_state, expected_after_k, "after-append {arm} k equals whole index");
            line( "PAIR", &[ ("mode", "small".to_string()), ("run", run.to_string()), ("parts", "1".to_string()), ("arm", arm.to_string()), ("query", "k".to_string()), ("kind", "after_append_search".to_string()), ("order", order.to_string()), ("repeat", repeat.to_string()), ("ctrl_ms", fmt_ms(ctrl_ms)), ("arm_ms", fmt_ms(arm_ms)), ], );
        }
    }


}
