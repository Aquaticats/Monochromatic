//! Memory accounting helpers for prototype values.

/// Import an item used by this module.
use std::collections::HashMap;
/// Import an item used by this module.
use std::mem::size_of;
/// Import an item used by this module.
use std::sync::Arc;

/// Import an item used by this module.
use crate::search_index_rank::Ranked;
/// Import an item used by this module.
use crate::search_index_records::FolderRecord;
/// Import an item used by this module.
use crate::search_index_storage::PartStorage;
/// Import an item used by this module.
use crate::variants::{
    CachedTopEntry,
    CacheMap,
    PartAnswer,
    ProtoPart,
    ProtoSnapshot,
};

/// Approximation of one map table bucket,
/// matching the crate's own heap estimate style.
fn map_slot(key_bytes: usize, value_bytes: usize) -> usize {
    return key_bytes + value_bytes + 1;
}

/// Heap bytes of one part's storage fields.
pub fn storage_heap_bytes(storage: &PartStorage) -> usize {
    let mut total: usize = storage.paths.heap_bytes() + storage.norm.heap_bytes();
    total += storage.nlen.capacity() * size_of::<u32>();
    for list in storage.by_first.values() {
        total += list.capacity() * size_of::<u32>();
    }
    for list in storage.by_pair.values() {
        total += list.capacity() * size_of::<u32>();
    }
    total += storage.by_first.capacity()
        * map_slot(size_of::<char>(), size_of::<Vec<u32>>());
    total += storage.by_pair.capacity()
        * map_slot(size_of::<(char, char)>(), size_of::<Vec<u32>>());
    total += storage.folders.capacity() * size_of::<FolderRecord>();
    for folder in &storage.folders {
        total += folder.name.capacity() + folder.norm.capacity();
    }
    total += storage.folder_slots.capacity()
        * map_slot(size_of::<String>(), size_of::<usize>());
    for name in storage.folder_slots.keys() {
        total += name.capacity();
    }
    return total;
}

/// Heap bytes of one part's carried answers.
pub fn part_answers_heap_bytes(answers: &HashMap<char, PartAnswer>) -> usize {
    let mut total: usize = answers.capacity() * map_slot(size_of::<char>(), size_of::<PartAnswer>());
    for answer in answers.values() {
        total += answer.best.capacity() * size_of::<Ranked>();
    }
    return total;
}

/// Heap bytes of one prototype part including its `Arc` allocation and storage.
pub fn part_heap_bytes(part: &ProtoPart) -> usize {
    return size_of::<ProtoPart>()
        + storage_heap_bytes(&part.storage)
        + part_answers_heap_bytes(&part.answers);
}

/// Heap bytes of a snapshot including shared parts and its folded folder table.
pub fn snapshot_heap_bytes(snapshot: &ProtoSnapshot) -> usize {
    let mut total: usize = snapshot.parts.capacity() * size_of::<Arc<ProtoPart>>();
    for part in &snapshot.parts {
        total += part_heap_bytes(part);
    }
    total += snapshot.folders.capacity() * size_of::<FolderRecord>();
    for folder in &snapshot.folders {
        total += folder.name.capacity() + folder.norm.capacity();
    }
    total += snapshot.folder_slots.capacity()
        * map_slot(size_of::<String>(), size_of::<usize>());
    for name in snapshot.folder_slots.keys() {
        total += name.capacity();
    }
    return total;
}

/// Heap bytes of a cache map,
/// counting each answer once.
pub fn cache_map_heap_bytes(map: &CacheMap) -> usize {
    let mut total: usize = map.entries.capacity()
        * map_slot(size_of::<char>(), size_of::<Arc<CachedTopEntry>>());
    for entry in map.entries.values() {
        total += size_of::<CachedTopEntry>() + entry.best.capacity() * size_of::<Ranked>();
    }
    return total;
}

/// Heap bytes of the current cache snapshot.
pub fn cache_heap_bytes(cache: &crate::variants::SearchCache) -> usize {
    let current = cache.map.load();
    return cache_map_heap_bytes(&current);
}
