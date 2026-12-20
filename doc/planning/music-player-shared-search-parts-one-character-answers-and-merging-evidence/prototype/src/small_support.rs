//! Shared helpers for the owner-scale measurement.

/// Import an item used by this module.
use std::sync::Arc;
/// Import an item used by this module.
use std::time::Instant;

/// Import an item used by this module.
use crate::helpers::query_list;
/// Import an item used by this module.
/// Import an item used by this module.
use crate::variants::{ProtoPart, ProtoSnapshot, SearchCache, ensure_cache_answer, warm_characters};

/// Queries for equality at the owner's size.
pub fn small_queries(names: &[String]) -> Vec<String> {
    let mut list: Vec<String> = vec![
        "k".to_string(),
        "a".to_string(),
        "c".to_string(),
    ];
    for query in query_list(names) {
        if !list.contains(&query) {
            list.push(query);
        }
    }
    return list;
}

/// Warm every character answer into a cache and return the step count and timings.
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

/// Build one part from a batch.
pub fn part_from_batch(
    start: usize,
    batch: crate::search_index_batch::PreparedBatch,
    with_answers: bool,
) -> Arc<ProtoPart> {
    return Arc::new(ProtoPart::from_batch(start, batch, with_answers));
}
