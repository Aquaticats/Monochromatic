//! Prototype snapshot value shared by the one-character answer and merging choices.

/// Import an item used by this module.
use std::collections::HashMap;
/// Import an item used by this module.
use std::sync::Arc;

/// Import an item used by this module.
use crate::search_index::{ListedFolders, listed_folders_of};
/// Import an item used by this module.
use crate::search_index_records::FolderRecord;
/// Import an item used by this module.
use crate::search_index_view::ResultView;
/// Import an item used by this module.
pub use crate::one_character_cache::{
    CachedTopEntry, CacheMap, SearchCache, compute_global_answer, ensure_cache_answer,
    first_characters_by_size, search_with_cache, warm_characters, warm_one,
};
/// Import an item used by this module.
pub use crate::one_character_parts::{
    PartAnswer, PartResultView, ProtoPart, compute_part_answers, part_answer_for,
    search_part_carried, search_uncached, single_character_of,
};
/// Import an item used by this module.
pub use crate::part_holders::{CachedParts, PartCarriedParts, UncachedParts};

/// One immutable view of the library as contiguous parts.
#[derive(Debug)]
pub struct ProtoSnapshot {
    /// Library number.
    pub generation: u64,
    /// Cache lineage;
    /// appends keep it,
    /// merges advance it.
    pub lineage: u64,
    /// Publish counter used to observe which snapshot a search saw.
    pub epoch: u64,
    /// Total tracks in the snapshot.
    pub track_count: usize,
    /// Contiguous immutable parts in library order.
    pub parts: Vec<Arc<ProtoPart>>,
    /// Merged folder table in whole-index order.
    pub folders: Vec<FolderRecord>,
    /// Folder name to slot in `folders`.
    pub folder_slots: HashMap<String, usize>,
    /// Whether some track is root-level.
    pub has_root_track: bool,
    /// Whether a root-level track starts with `Unfiled/`.
    pub root_prefixed: bool,
}

/// Methods or trait implementation of the prototype value.
impl ProtoSnapshot {
    /// Empty snapshot for a generation.
    pub fn empty(generation: u64) -> ProtoSnapshot {
        return ProtoSnapshot {
            generation,
            lineage: 1,
            epoch: 1,
            track_count: 0,
            parts: Vec::new(),
            folders: Vec::new(),
            folder_slots: HashMap::new(),
            has_root_track: false,
            root_prefixed: false,
        };
    }

    /// New snapshot sharing old parts and appending one part.
    pub fn with_part(
        &self,
        part: Arc<ProtoPart>,
    ) -> ProtoSnapshot {
        let mut parts: Vec<Arc<ProtoPart>> = self.parts.clone();
        let start: usize = self.track_count;
        assert_eq!(part.start, start, "part starts at the current library count");
        parts.push(Arc::clone(&part));
        let mut folders: Vec<FolderRecord> = self.folders.clone();
        let mut folder_slots: HashMap<String, usize> = self.folder_slots.clone();
        for record in &part.storage.folders {
            match folder_slots.get(&record.name) {
                Some(slot) => folders[*slot].nested_or_prefixed |= record.nested_or_prefixed,
                None => {
                    folder_slots.insert(record.name.clone(), folders.len());
                    folders.push(record.clone());
                }
            }
        }
        return ProtoSnapshot {
            generation: self.generation,
            lineage: self.lineage,
            epoch: self.epoch + 1,
            track_count: self.track_count + part.track_count(),
            parts,
            folders,
            folder_slots,
            has_root_track: self.has_root_track || part.storage.has_root_track,
            root_prefixed: self.root_prefixed || part.storage.root_prefixed,
        };
    }

    /// New snapshot over a whole replacement part list,
    /// rebuilding the merged folder table.
    pub fn from_parts(
        generation: u64,
        lineage: u64,
        epoch: u64,
        parts: Vec<Arc<ProtoPart>>,
    ) -> ProtoSnapshot {
        let mut track_count: usize = 0;
        let mut folders: Vec<FolderRecord> = Vec::new();
        let mut folder_slots: HashMap<String, usize> = HashMap::new();
        let mut has_root_track: bool = false;
        let mut root_prefixed: bool = false;
        for part in &parts {
            assert_eq!(part.start, track_count, "parts must be contiguous and ordered");
            track_count += part.track_count();
            for record in &part.storage.folders {
                match folder_slots.get(&record.name) {
                    Some(slot) => folders[*slot].nested_or_prefixed |= record.nested_or_prefixed,
                    None => {
                        folder_slots.insert(record.name.clone(), folders.len());
                        folders.push(record.clone());
                    }
                }
            }
            has_root_track |= part.storage.has_root_track;
            root_prefixed |= part.storage.root_prefixed;
        }
        assert_eq!(folder_slots.len(), folders.len(), "every folder has one slot");
        for (name, slot) in folder_slots.iter() {
            assert_eq!(&folders[*slot].name, name, "folder slot points at its record");
        }
        return ProtoSnapshot {
            generation,
            lineage,
            epoch,
            track_count,
            parts,
            folders,
            folder_slots,
            has_root_track,
            root_prefixed,
        };
    }

    /// Copy the snapshot metadata while sharing the same immutable parts.
    pub fn share(&self) -> ProtoSnapshot {
        return ProtoSnapshot {
            generation: self.generation,
            lineage: self.lineage,
            epoch: self.epoch,
            track_count: self.track_count,
            parts: self.parts.clone(),
            folders: self.folders.clone(),
            folder_slots: self.folder_slots.clone(),
            has_root_track: self.has_root_track,
            root_prefixed: self.root_prefixed,
        };
    }

    /// Find the part and local position holding one global library position.
    pub fn part_for_position(
        &self,
        position: usize,
    ) -> Option<(&ProtoPart, usize)> {
        let mut low: usize = 0;
        let mut high: usize = self.parts.len();
        while low < high {
            let middle: usize = low + (high - low) / 2;
            let part: &ProtoPart = &self.parts[middle];
            let end: usize = part.start + part.track_count();
            if position < part.start {
                high = middle;
            } else if position >= end {
                low = middle + 1;
            } else {
                return Some((part, position - part.start));
            }
        }
        return None;
    }
}

/// Methods or trait implementation of the prototype value.
impl ResultView for ProtoSnapshot {
    /// Method `path` of the result view.
    fn path(
        &self,
        position: usize,
    ) -> &str {
        return match self.part_for_position(position) {
            Some((part, local)) => part.storage.path(local),
            None => "",
        };
    }

    /// Method `folder` of the result view.
    fn folder(
        &self,
        slot: usize,
    ) -> Option<&FolderRecord> {
        return self.folders.get(slot);
    }

    /// Method `listed_folders` of the result view.
    fn listed_folders(&self) -> ListedFolders<'_> {
        return listed_folders_of(&self.folders);
    }

    /// Method `root_group_listed` of the result view.
    fn root_group_listed(&self) -> bool {
        return self.has_root_track && self.root_prefixed;
    }
}

/// Folder table equality between two snapshots,
/// used after merges.
pub fn folders_equal(
    left: &ProtoSnapshot,
    right: &ProtoSnapshot,
) -> bool {
    if left.folders.len() != right.folders.len() {
        return false;
    }
    for (a, b) in left.folders.iter().zip(right.folders.iter()) {
        if a.name != b.name || a.norm != b.norm || a.nlen != b.nlen || a.nested_or_prefixed != b.nested_or_prefixed {
            return false;
        }
    }
    return true;
}
