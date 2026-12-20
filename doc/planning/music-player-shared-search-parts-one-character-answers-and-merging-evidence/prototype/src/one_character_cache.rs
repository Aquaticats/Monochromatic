//! Atomic cache beside the parts snapshot,
//! with search-published answers.

/// Import an item used by this module.
use std::collections::HashMap;
/// Import an item used by this module.
use std::sync::Arc;
/// Import an item used by this module.
use std::sync::atomic::{AtomicUsize, Ordering};

/// Import an item used by this module.
use arc_swap::ArcSwap;

/// Import an item used by this module.
use crate::search_index_query::{QueryStart, finish_track_query, start_query};
/// Import an item used by this module.
use crate::search_index_rank::{Ranked, select_best};
/// Import an item used by this module.
use crate::search_index_top::{TRACK_KEEP, single_character_matches_uncached};
/// Import an item used by this module.
use crate::search_results::SearchState;
/// Import an item used by this module.
use crate::variants::ProtoSnapshot;
/// Import an item used by this module.
use crate::variants::single_character_of;
/// Import an item used by this module.
use crate::one_character_parts::search_uncached;

/// Best global tracks for one first character,
/// with global library ids.
#[derive(Debug)]
pub struct CachedTopEntry {
    /// Snapshot lineage this answer belongs to.
    pub lineage: u64,
    /// Number of leading parts this answer covers.
    pub parts_covered: usize,
    /// Number of matching tracks among the covered parts.
    pub matched: usize,
    /// Best `TRACK_KEEP` global ranked tracks in result order.
    pub best: Vec<Ranked>,
}

/// Immutable cache map published by atomic swap.
#[derive(Debug, Default)]
pub struct CacheMap {
    /// Answers by first character.
    pub entries: HashMap<char, Arc<CachedTopEntry>>,
}

/// Atomic cache beside a snapshot,
/// with no mutex.
#[derive(Debug, Default)]
pub struct SearchCache {
    /// Current cache map pointer.
    pub map: ArcSwap<CacheMap>,
    /// Number of answers computed by searches,
    /// for the race measurement.
    pub computes: AtomicUsize,
    /// Number of compare-and-swap publishes that won.
    pub publish_wins: AtomicUsize,
    /// Number of compare-and-swap publishes that lost to a covered answer.
    pub publish_losses: AtomicUsize,
}

/// Methods or trait implementation of the prototype value.
impl SearchCache {
    /// New empty cache.
    pub fn new() -> SearchCache {
        return SearchCache {
            map: ArcSwap::from_pointee(CacheMap::default()),
            computes: AtomicUsize::new(0),
            publish_wins: AtomicUsize::new(0),
            publish_losses: AtomicUsize::new(0),
        };
    }

    /// Clear the cache map by storing an empty map.
    pub fn clear(&self) {
        self.map.store(Arc::new(CacheMap::default()));
    }

    /// Copy the current cache map into a second independent cache holder.
    pub fn clone_map(&self) -> SearchCache {
        let current = self.map.load();
        return SearchCache {
            map: ArcSwap::from_pointee(CacheMap {
                entries: current.entries.clone(),
            }),
            computes: AtomicUsize::new(0),
            publish_wins: AtomicUsize::new(0),
            publish_losses: AtomicUsize::new(0),
        };
    }

    /// Current entry for a character,
    /// if any.
    pub fn get(&self, character: char) -> Option<Arc<CachedTopEntry>> {
        let current = self.map.load();
        return current.entries.get(&character).cloned();
    }

    /// Publish one answer by compare-and-swap;
    /// one racing search wins for the same coverage.
    pub fn publish(
        &self,
        character: char,
        entry: Arc<CachedTopEntry>,
    ) -> bool {
        let mut current = self.map.load();
        loop {
            if let Some(existing) = current.entries.get(&character) {
                if existing.lineage > entry.lineage {
                    self.publish_losses.fetch_add(1, Ordering::SeqCst);
                    return false;
                }
                if existing.lineage == entry.lineage && existing.parts_covered >= entry.parts_covered {
                    self.publish_losses.fetch_add(1, Ordering::SeqCst);
                    return false;
                }
            }
            let mut entries: HashMap<char, Arc<CachedTopEntry>> = current.entries.clone();
            entries.insert(character, Arc::clone(&entry));
            let next: Arc<CacheMap> = Arc::new(CacheMap { entries });
            let previous = self.map.compare_and_swap(&*current, next);
            if Arc::ptr_eq(&*current, &*previous) {
                self.publish_wins.fetch_add(1, Ordering::SeqCst);
                return true;
            }
            current = previous;
        }
    }
}

/// Compute or refresh the global best answer for one character and publish it.
pub fn ensure_cache_answer(
    snapshot: &ProtoSnapshot,
    cache: &SearchCache,
    character: char,
) -> Arc<CachedTopEntry> {
    loop {
        let existing: Option<Arc<CachedTopEntry>> = cache.get(character);
        if let Some(entry) = existing {
            if entry.lineage == snapshot.lineage && entry.parts_covered == snapshot.parts.len() {
                return entry;
            }
            if entry.lineage == snapshot.lineage && entry.parts_covered < snapshot.parts.len() {
                cache.computes.fetch_add(1, Ordering::SeqCst);
                let computed: Arc<CachedTopEntry> = compute_global_answer(snapshot, character, Some(&entry));
                if cache.publish(character, Arc::clone(&computed)) {
                    return computed;
                }
                continue;
            }
        }
        cache.computes.fetch_add(1, Ordering::SeqCst);
        let computed: Arc<CachedTopEntry> = compute_global_answer(snapshot, character, None);
        if cache.publish(character, Arc::clone(&computed)) {
            return computed;
        }
    }
}

/// Compute one global best answer over all parts or the delta parts after a cached prefix.
pub fn compute_global_answer(
    snapshot: &ProtoSnapshot,
    character: char,
    base: Option<&CachedTopEntry>,
) -> Arc<CachedTopEntry> {
    let mut candidates: Vec<Ranked> = Vec::new();
    let mut matched: usize = 0;
    let start_part: usize = match base {
        Some(entry) => {
            candidates.extend(entry.best.iter().copied());
            matched = entry.matched;
            entry.parts_covered
        }
        None => 0,
    };
    for part in &snapshot.parts[start_part..] {
        let (mut part_ranked, part_total): (Vec<Ranked>, usize) =
            single_character_matches_uncached(&part.storage, character);
        matched += part_total;
        for candidate in &mut part_ranked {
            candidate.id = u32::try_from(part.start + candidate.id as usize)
                .expect("a library holds under four billion tracks");
        }
        candidates.extend(part_ranked);
    }
    let best: Vec<Ranked> = select_best(snapshot, candidates, TRACK_KEEP);
    return Arc::new(CachedTopEntry {
        lineage: snapshot.lineage,
        parts_covered: snapshot.parts.len(),
        matched,
        best,
    });
}

/// Search using a snapshot and its atomic cache beside it.
pub fn search_with_cache(
    snapshot: &ProtoSnapshot,
    cache: &SearchCache,
    query: &str,
) -> SearchState {
    let (terms, joined): (Vec<String>, String) = match start_query(query, snapshot.track_count) {
        QueryStart::Finished(state) => return state,
        QueryStart::Ready(terms, joined) => (terms, joined),
    };
    if let Some(character) = single_character_of(&terms) {
        let entry: Arc<CachedTopEntry> = ensure_cache_answer(snapshot, cache, character);
        let candidates: Vec<Ranked> = entry.best.clone();
        return finish_track_query(snapshot, query, &terms, &joined, candidates, entry.matched);
    }
    return search_uncached(snapshot, query);
}

/// Order characters by bucket size descending then character ascending.
fn by_bucket_size_desc(left: &(char, usize), right: &(char, usize)) -> std::cmp::Ordering {
    return right.1.cmp(&left.1).then(left.0.cmp(&right.0));
}

/// First characters present in a snapshot with their total bucket size,
/// largest first.
pub fn first_characters_by_size(snapshot: &ProtoSnapshot) -> Vec<(char, usize)> {
    let mut sizes: HashMap<char, usize> = HashMap::new();
    for part in &snapshot.parts {
        for (character, list) in &part.storage.by_first {
            let entry = sizes.entry(*character).or_insert(0);
            *entry += list.len();
        }
    }
    let mut list: Vec<(char, usize)> = sizes.into_iter().collect();
    list.sort_by(by_bucket_size_desc);
    return list;
}

/// First characters whose cached answer is missing or behind,
/// largest bucket first.
pub fn warm_characters(
    snapshot: &ProtoSnapshot,
    cache: &SearchCache,
) -> Vec<char> {
    let mut behind: Vec<char> = Vec::new();
    for (character, size) in first_characters_by_size(snapshot) {
        if size == 0 {
            continue;
        }
        let covered_enough: bool = match cache.get(character) {
            Some(entry) => entry.lineage == snapshot.lineage
                && entry.parts_covered >= snapshot.parts.len(),
            None => false,
        };
        if !covered_enough {
            behind.push(character);
        }
    }
    return behind;
}

/// Warm one character's answer into the cache,
/// returning true when work was done.
pub fn warm_one(
    snapshot: &ProtoSnapshot,
    cache: &SearchCache,
) -> bool {
    let behind: Vec<char> = warm_characters(snapshot, cache);
    match behind.first() {
        Some(character) => {
            let _answer: Arc<CachedTopEntry> = ensure_cache_answer(snapshot, cache, *character);
            return true;
        }
        None => return false,
    }
}
