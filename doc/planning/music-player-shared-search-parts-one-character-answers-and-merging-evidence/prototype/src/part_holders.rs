//! Snapshot holders for the one-character answer choices.

/// Import an item used by this module.
use std::sync::Arc;

/// Import an item used by this module.
use arc_swap::ArcSwap;

/// Import an item used by this module.
use crate::one_character_cache::{SearchCache, search_with_cache};
/// Import an item used by this module.
use crate::one_character_parts::{ProtoPart, search_part_carried, search_uncached};
/// Import an item used by this module.
use crate::search_index_batch::PreparedBatch;
/// Import an item used by this module.
use crate::search_results::SearchState;
/// Import an item used by this module.
use crate::variants::ProtoSnapshot;

/// Snapshot holder with an atomic cache beside it and a flag for clearing that cache on append.
pub struct CachedParts {
    /// Current snapshot pointer.
    pub snapshot: ArcSwap<ProtoSnapshot>,
    /// Cache beside the snapshot.
    pub cache: SearchCache,
    /// Whether an append publishes an empty cache instead of keeping entries for delta merges.
    pub clear_cache_on_append: bool,
}

/// Methods or trait implementation of the prototype value.
impl CachedParts {
    /// New empty cached parts.
    pub fn new(
        generation: u64,
        clear_cache_on_append: bool,
    ) -> CachedParts {
        return CachedParts {
            snapshot: ArcSwap::from_pointee(ProtoSnapshot::empty(generation)),
            cache: SearchCache::new(),
            clear_cache_on_append,
        };
    }

    /// Append one prepared batch as one part,
    /// using the crate's expected-count CAS rule.
    pub fn append(
        &self,
        expected_tracks: usize,
        batch: PreparedBatch,
    ) -> bool {
        let mut current = self.snapshot.load();
        if current.track_count != expected_tracks {
            return false;
        }
        let part: Arc<ProtoPart> = Arc::new(ProtoPart::from_batch(expected_tracks, batch, false));
        loop {
            if current.track_count != expected_tracks {
                return false;
            }
            let next: Arc<ProtoSnapshot> = Arc::new(current.with_part(Arc::clone(&part)));
            let previous = self.snapshot.compare_and_swap(&*current, next);
            if Arc::ptr_eq(&*current, &*previous) {
                if self.clear_cache_on_append {
                    self.cache.clear();
                }
                return true;
            }
            current = previous;
        }
    }

    /// Search the loaded snapshot through the cache.
    pub fn search(
        &self,
        query: &str,
    ) -> SearchState {
        let snapshot = self.snapshot.load();
        return search_with_cache(&snapshot, &self.cache, query);
    }

    /// Current snapshot loaded for direct inspection.
    pub fn load(&self) -> arc_swap::Guard<Arc<ProtoSnapshot>> {
        return self.snapshot.load();
    }
}

/// Snapshot holder whose parts carry their one-character answers when published.
pub struct PartCarriedParts {
    /// Current snapshot pointer.
    pub snapshot: ArcSwap<ProtoSnapshot>,
}

/// Methods or trait implementation of the prototype value.
impl PartCarriedParts {
    /// New empty part-carried parts.
    pub fn new(generation: u64) -> PartCarriedParts {
        return PartCarriedParts {
            snapshot: ArcSwap::from_pointee(ProtoSnapshot::empty(generation)),
        };
    }

    /// Append one prepared batch,
    /// computing the part's answers before the swap.
    pub fn append(
        &self,
        expected_tracks: usize,
        batch: PreparedBatch,
    ) -> bool {
        let mut current = self.snapshot.load();
        if current.track_count != expected_tracks {
            return false;
        }
        let part: Arc<ProtoPart> = Arc::new(ProtoPart::from_batch(expected_tracks, batch, true));
        loop {
            if current.track_count != expected_tracks {
                return false;
            }
            let next: Arc<ProtoSnapshot> = Arc::new(current.with_part(Arc::clone(&part)));
            let previous = self.snapshot.compare_and_swap(&*current, next);
            if Arc::ptr_eq(&*current, &*previous) {
                return true;
            }
            current = previous;
        }
    }

    /// Search the loaded snapshot through the carried part answers.
    pub fn search(
        &self,
        query: &str,
    ) -> SearchState {
        let snapshot = self.snapshot.load();
        return search_part_carried(&snapshot, query);
    }

    /// Current snapshot loaded for direct inspection.
    pub fn load(&self) -> arc_swap::Guard<Arc<ProtoSnapshot>> {
        return self.snapshot.load();
    }
}

/// Snapshot holder with no answers,
/// matching today's crate parts search.
pub struct UncachedParts {
    /// Current snapshot pointer.
    pub snapshot: ArcSwap<ProtoSnapshot>,
}

/// Methods or trait implementation of the prototype value.
impl UncachedParts {
    /// New empty uncached parts.
    pub fn new(generation: u64) -> UncachedParts {
        return UncachedParts {
            snapshot: ArcSwap::from_pointee(ProtoSnapshot::empty(generation)),
        };
    }

    /// Append one prepared batch as one part.
    pub fn append(
        &self,
        expected_tracks: usize,
        batch: PreparedBatch,
    ) -> bool {
        let mut current = self.snapshot.load();
        if current.track_count != expected_tracks {
            return false;
        }
        let part: Arc<ProtoPart> = Arc::new(ProtoPart::from_batch(expected_tracks, batch, false));
        loop {
            if current.track_count != expected_tracks {
                return false;
            }
            let next: Arc<ProtoSnapshot> = Arc::new(current.with_part(Arc::clone(&part)));
            let previous = self.snapshot.compare_and_swap(&*current, next);
            if Arc::ptr_eq(&*current, &*previous) {
                return true;
            }
            current = previous;
        }
    }

    /// Search the loaded snapshot without answers.
    pub fn search(
        &self,
        query: &str,
    ) -> SearchState {
        let snapshot = self.snapshot.load();
        return search_uncached(&snapshot, query);
    }

    /// Current snapshot loaded for direct inspection.
    pub fn load(&self) -> arc_swap::Guard<Arc<ProtoSnapshot>> {
        return self.snapshot.load();
    }
}
