//! Support values and the publish race for the one-character measurements.

/// Import an item used by this module.
use std::collections::HashMap;
/// Import an item used by this module.
use std::sync::Arc;
/// Import an item used by this module.
use std::sync::Barrier;
/// Import an item used by this module.
use std::thread;
/// Import an item used by this module.
use std::time::Instant;

/// Import an item used by this module.
use arc_swap::ArcSwap;

/// Import an item used by this module.
use crate::helpers::{query_list, snapshot_with_parts};
/// Import an item used by this module.
use crate::reporting::{fmt_ms, line};
/// Import an item used by this module.
use crate::search_index_batch::PreparedBatch;
/// Import an item used by this module.
use crate::search_results::SearchState;
/// Import an item used by this module.
use crate::variants::{
    CachedParts, CachedTopEntry, PartCarriedParts, ProtoPart, ProtoSnapshot, SearchCache,
    UncachedParts, compute_global_answer, ensure_cache_answer, first_characters_by_size,
    search_with_cache, warm_characters,
};

/// One-character queries checked for equality beyond the timed `k`.
pub fn one_char_equality_queries(names: &[String]) -> Vec<String> {
    let mut queries: Vec<String> = vec![
        "k".to_string(),
        "a".to_string(),
        "c".to_string(),
        "m".to_string(),
        "z".to_string(),
    ];
    for query in query_list(names) {
        if !queries.contains(&query) {
            queries.push(query);
        }
    }
    return queries;
}

/// Warm every missing character answer into the cache and return step timings.
pub fn warm_all(
    snapshot: &ProtoSnapshot,
    cache: &SearchCache,
) -> (usize, Vec<f64>) {
    let mut times: Vec<f64> = Vec::new();
    loop {
        let behind: Vec<char> = warm_characters(snapshot, cache);
        let Some(character) = behind.first() else {
            break;
        };
        let started: Instant = Instant::now();
        let _answer = ensure_cache_answer(snapshot, cache, *character);
        times.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    let steps: usize = times.len();
    return (steps, times);
}

/// Prove that two searches racing on an empty cache compute twice and one publish wins.
pub fn measure_race(
    run: usize,
    parts_count: usize,
    snapshot: &ProtoSnapshot,
    expected_k: &SearchState,
) {
    let character: char = 'k';
    let sequential_cache: SearchCache = SearchCache::new();
    let first = compute_global_answer(snapshot, character, None);
    let second = compute_global_answer(snapshot, character, None);
    let first_won: bool = sequential_cache.publish(character, first);
    let second_won: bool = sequential_cache.publish(character, second);
    assert!(first_won, "the first computed answer wins the publish");
    assert!(!second_won, "the second computed answer loses the publish");
    let state: SearchState = search_with_cache(snapshot, &sequential_cache, "k");
    assert_eq!(&state, expected_k, "raced cache answers the whole index");
    line( "RACE_PUBLISH", &[ ("mode", "onechar".to_string()), ("run", run.to_string()), ("parts", parts_count.to_string()), ("computes", "2".to_string()), ("wins", "1".to_string()), ("losses", "1".to_string()), ("ok", "true".to_string()), ], );
    for trial in 0..3 {
        let shared: Arc<CachedParts> = Arc::new(CachedParts {
            snapshot: ArcSwap::from_pointee(snapshot.share()),
            cache: SearchCache::new(),
            clear_cache_on_append: false,
        });
        let barrier: Arc<Barrier> = Arc::new(Barrier::new(2));
        let left_parts: Arc<CachedParts> = Arc::clone(&shared);
        let left_barrier: Arc<Barrier> = Arc::clone(&barrier);
        let left_handle = thread::spawn(move || {
            left_barrier.wait();
            return left_parts.search("k");
        });
        let right_parts: Arc<CachedParts> = Arc::clone(&shared);
        let right_barrier: Arc<Barrier> = Arc::clone(&barrier);
        let right_handle = thread::spawn(move || {
            right_barrier.wait();
            return right_parts.search("k");
        });
        let right: SearchState = right_handle.join().expect("right search finishes");
        let left: SearchState = left_handle.join().expect("left search finishes");
        assert_eq!(&left, expected_k, "left racing search equals whole index");
        assert_eq!(&right, expected_k, "right racing search equals whole index");
        let computes: usize = shared.cache.computes.load(std::sync::atomic::Ordering::SeqCst);
        let wins: usize = shared.cache.publish_wins.load(std::sync::atomic::Ordering::SeqCst);
        let losses: usize = shared.cache.publish_losses.load(std::sync::atomic::Ordering::SeqCst);
        assert_eq!(wins, 1, "exactly one publish wins the race");
        assert!(computes >= 1, "at least one search computed the answer");
        line( "RACE_THREADS", &[ ("mode", "onechar".to_string()), ("run", run.to_string()), ("parts", parts_count.to_string()), ("trial", trial.to_string()), ("computes", computes.to_string()), ("wins", wins.to_string()), ("losses", losses.to_string()), ("ok", "true".to_string()), ], );
    }
}

/// Build a cached holder sharing the base snapshot.
pub fn make_cached(base: &ProtoSnapshot, clear: bool) -> CachedParts {
    return CachedParts {
        snapshot: ArcSwap::from_pointee(base.share()),
        cache: SearchCache::new(),
        clear_cache_on_append: clear,
    };
}

/// A holder pair for the five one-character arms at one part count.
pub struct OneCharHolders {
    /// Uncached parts holder.
    pub uncached: UncachedParts,
    /// Part-carried parts holder.
    pub carried: PartCarriedParts,
    /// Cache holder clearing on append.
    pub cache_cleared: CachedParts,
    /// Cache holder carrying entries across appends.
    pub cache_carried: CachedParts,
    /// Cache holder warmed after a cold query.
    pub warm_after_cold: CachedParts,
    /// Cache holder warmed from empty before a query.
    pub warm_filled: CachedParts,
}

/// Methods or trait implementation of the prototype value.
impl OneCharHolders {
    /// Build the two snapshots from names and wrap the arm holders around them.
    pub fn build(
        names: &[String],
        parts_count: usize,
    ) -> (OneCharHolders, ProtoSnapshot, ProtoSnapshot, Vec<f64>, Vec<f64>, Vec<usize>) {
        let (uncached_snapshot, uncached_append_ms, part_sizes): (ProtoSnapshot, Vec<f64>, Vec<usize>) =
            snapshot_with_parts(names, parts_count, false, 1);
        let (carried_snapshot, carried_append_ms, _sizes): (ProtoSnapshot, Vec<f64>, Vec<usize>) =
            snapshot_with_parts(names, parts_count, true, 1);
        let holders: OneCharHolders = OneCharHolders {
            uncached: UncachedParts {
                snapshot: ArcSwap::from_pointee(uncached_snapshot.share()),
            },
            carried: PartCarriedParts {
                snapshot: ArcSwap::from_pointee(carried_snapshot.share()),
            },
            cache_cleared: make_cached(&uncached_snapshot, true),
            cache_carried: make_cached(&uncached_snapshot, false),
            warm_after_cold: make_cached(&uncached_snapshot, false),
            warm_filled: make_cached(&uncached_snapshot, false),
        };
        return (
            holders,
            uncached_snapshot,
            carried_snapshot,
            uncached_append_ms,
            carried_append_ms,
            part_sizes,
        );
    }

    /// Search the arm named by the string.
    pub fn search(
        &self,
        arm: &str,
        query: &str,
    ) -> SearchState {
        return match arm {
            "uncached" => self.uncached.search(query),
            "part_carried" => self.carried.search(query),
            "cache_cleared" => self.cache_cleared.search(query),
            "cache_carried" => self.cache_carried.search(query),
            "warm_up" => self.warm_after_cold.search(query),
            "warm_filled" => self.warm_filled.search(query),
            other => panic!("unknown one-character arm {other}"),
        };
    }
}

/// Build one extra part from a batch.
pub fn extra_part(
    start: usize,
    batch: crate::search_index_batch::PreparedBatch,
    with_answers: bool,
) -> Arc<ProtoPart> {
    return Arc::new(ProtoPart::from_batch(start, batch, with_answers));
}
