//! Direct immutable-part merging and the size-tier rule that bounds the part count.

/// Import an item used by this module.
use std::collections::HashMap;
/// Import an item used by this module.
use std::sync::Arc;
/// Import an item used by this module.
use std::time::Instant;

/// Import an item used by this module.
use arc_swap::ArcSwap;

/// Import an item used by this module.
use crate::alloc::{
    live_bytes,
    peak_bytes,
    reset_peak,
};
/// Import an item used by this module.
use crate::search_index_batch::PreparedBatch;
/// Import an item used by this module.
use crate::search_index_rank::{
    Ranked,
    select_best,
};
/// Import an item used by this module.
use crate::search_index_records::FolderRecord;
/// Import an item used by this module.
use crate::search_index_storage::PartStorage;
/// Import an item used by this module.
use crate::search_index_text::TextArena;
/// Import an item used by this module.
use crate::search_index_top::TRACK_KEEP;
/// Import an item used by this module.
use crate::variants::{
    PartAnswer,
    PartResultView,
    ProtoPart,
    ProtoSnapshot,
};

/// Timings of one merge call.
pub struct MergeTimes {
    /// Milliseconds spent copying and rebuilding storage.
    pub storage_ms: f64,
    /// Milliseconds spent merging carried one-character answers.
    pub answers_ms: f64,
}

/// Empty answer accumulator for one character during a merge.
fn empty_answer_accumulator() -> (usize, Vec<Ranked>) {
    return (0, Vec::new());
}

/// Merge a contiguous list of parts into one part without re-normalizing text.
pub fn merge_parts(
    parts: &[Arc<ProtoPart>],
    merge_answers: bool,
) -> (Arc<ProtoPart>, MergeTimes) {
    assert!(!parts.is_empty(), "at least one part is merged");
    if parts.len() == 1 {
        return (
            Arc::clone(&parts[0]),
            MergeTimes {
                storage_ms: 0.0,
                answers_ms: 0.0,
            },
        );
    }
    let first_start: usize = parts[0].start;
    let mut total_tracks: usize = 0;
    let mut total_path_bytes: usize = 0;
    let mut total_norm_bytes: usize = 0;
    for part in parts {
        assert_eq!(part.start, first_start + total_tracks, "merged parts are contiguous and ordered");
        let count: usize = part.track_count();
        total_tracks += count;
        for local in 0..count {
            total_path_bytes += part.storage.paths.get(local).len();
            total_norm_bytes += part.storage.norm.get(local).len();
        }
    }
    let storage_started: Instant = Instant::now();
    let mut paths: TextArena = TextArena::new();
    paths.reserve(total_tracks, total_path_bytes);
    let mut norm: TextArena = TextArena::new();
    norm.reserve(total_tracks, total_norm_bytes);
    let mut nlen: Vec<u32> = Vec::with_capacity(total_tracks);
    let mut by_first: HashMap<char, Vec<u32>> = HashMap::new();
    let mut by_pair: HashMap<(char, char), Vec<u32>> = HashMap::new();
    let mut first_totals: HashMap<char, usize> = HashMap::new();
    let mut pair_totals: HashMap<(char, char), usize> = HashMap::new();
    for part in parts {
        for (key, list) in &part.storage.by_first {
            let entry = first_totals.entry(*key).or_insert(0);
            *entry += list.len();
        }
        for (key, list) in &part.storage.by_pair {
            let entry = pair_totals.entry(*key).or_insert(0);
            *entry += list.len();
        }
    }
    for (key, total) in first_totals {
        by_first.insert(key, Vec::with_capacity(total));
    }
    for (key, total) in pair_totals {
        by_pair.insert(key, Vec::with_capacity(total));
    }
    let mut folders: Vec<FolderRecord> = Vec::new();
    let mut folder_slots: HashMap<String, usize> = HashMap::new();
    let mut has_root_track: bool = false;
    let mut root_prefixed: bool = false;
    let mut base: u32 = 0;
    for part in parts {
        paths.append(&part.storage.paths);
        norm.append(&part.storage.norm);
        nlen.extend_from_slice(&part.storage.nlen);
        for (key, list) in &part.storage.by_first {
            let bucket = by_first
                .get_mut(key)
                .expect("bucket was pre-created for this key");
            for member in list {
                bucket.push(member + base);
            }
        }
        for (key, list) in &part.storage.by_pair {
            let bucket = by_pair
                .get_mut(key)
                .expect("pair bucket was pre-created for this key");
            for member in list {
                bucket.push(member + base);
            }
        }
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
        base += u32::try_from(part.track_count()).expect("a part holds under four billion tracks");
    }
    let storage: PartStorage = PartStorage {
        paths,
        norm,
        nlen,
        by_first,
        by_pair,
        folders,
        folder_slots,
        has_root_track,
        root_prefixed,
    };
    let storage_ms: f64 = storage_started.elapsed().as_secs_f64() * 1000.0;
    let answers_started: Instant = Instant::now();
    let mut answers: HashMap<char, PartAnswer> = HashMap::new();
    if merge_answers {
        let mut combined: HashMap<char, (usize, Vec<Ranked>)> = HashMap::new();
        for part in parts {
            let shift: u32 = u32::try_from(part.start - first_start)
                .expect("a library holds under four billion tracks");
            for (character, answer) in &part.answers {
                let entry = combined.entry(*character).or_insert_with(empty_answer_accumulator);
                entry.0 += answer.matched;
                entry.1.reserve(answer.best.len());
                for ranked in &answer.best {
                    let mut shifted: Ranked = *ranked;
                    shifted.id += shift;
                    entry.1.push(shifted);
                }
            }
        }
        answers.reserve(combined.len());
        let view: PartResultView<'_> = PartResultView { storage: &storage };
        for (character, (matched, candidates)) in combined {
            let best: Vec<Ranked> = select_best(&view, candidates, TRACK_KEEP);
            answers.insert(character, PartAnswer { matched, best });
        }
    }
    let answers_ms: f64 = answers_started.elapsed().as_secs_f64() * 1000.0;
    let merged: Arc<ProtoPart> = Arc::new(ProtoPart {
        start: first_start,
        storage,
        answers,
    });
    return (merged, MergeTimes { storage_ms, answers_ms });
}

/// One completed tier merge measured with the counting allocator.
pub struct MergeRecord {
    /// Tracks in the merged part after the merge.
    pub tracks_after: usize,
    /// Number of parts combined.
    pub parts_merged: usize,
    /// Total milliseconds of the merge.
    pub total_ms: f64,
    /// Storage milliseconds of the merge.
    pub storage_ms: f64,
    /// Answers milliseconds of the merge.
    pub answers_ms: f64,
    /// Live heap bytes before the merge.
    pub live_before: usize,
    /// Peak live heap bytes during the merge.
    pub peak: usize,
    /// Live heap bytes after the merge.
    pub live_after: usize,
}

/// Size-tier builder that merges the newest tier as parts arrive.
pub struct SizeTierBuilder {
    /// Current snapshot published atomically for searches.
    pub snapshot: ArcSwap<ProtoSnapshot>,
    /// Parts per size tier,
    /// smallest tier first.
    pub tiers: Vec<Vec<Arc<ProtoPart>>>,
    /// Parts allowed per tier before a merge into the next tier.
    pub fanout: usize,
    /// Library generation.
    pub generation: u64,
    /// Whether parts carry one-character answers.
    pub with_answers: bool,
    /// Every tier merge performed so far.
    pub merges: Vec<MergeRecord>,
}

/// Methods or trait implementation of the prototype value.
impl SizeTierBuilder {
    /// New empty builder with the requested fanout.
    pub fn new(
        generation: u64,
        fanout: usize,
        with_answers: bool,
    ) -> SizeTierBuilder {
        assert!(fanout >= 2, "fanout must be at least two");
        return SizeTierBuilder {
            snapshot: ArcSwap::from_pointee(ProtoSnapshot::empty(generation)),
            tiers: Vec::new(),
            fanout,
            generation,
            with_answers,
            merges: Vec::new(),
        };
    }

    /// Flatten tiers from largest to smallest into contiguous library order.
    pub fn flattened_parts(&self) -> Vec<Arc<ProtoPart>> {
        let mut parts: Vec<Arc<ProtoPart>> = Vec::new();
        for tier in self.tiers.iter().rev() {
            for part in tier {
                parts.push(Arc::clone(part));
            }
        }
        return parts;
    }

    /// Publish the current tiers as a new snapshot with the next epoch.
    pub fn publish_snapshot(&self) {
        let current = self.snapshot.load();
        let parts: Vec<Arc<ProtoPart>> = self.flattened_parts();
        let next: Arc<ProtoSnapshot> = Arc::new(ProtoSnapshot::from_parts(
            self.generation,
            current.lineage + 1,
            current.epoch + 1,
            parts,
        ));
        self.snapshot.store(next);
    }

    /// Append one prepared batch,
    /// publishing it first and then merging full tiers.
    pub fn append_batch(
        &mut self,
        expected_tracks: usize,
        batch: PreparedBatch,
    ) -> f64 {
        let append_started: Instant = Instant::now();
        let current = self.snapshot.load();
        assert_eq!(current.track_count, expected_tracks, "append expects the current track count");
        let part: Arc<ProtoPart> = Arc::new(ProtoPart::from_batch(expected_tracks, batch, self.with_answers));
        if self.tiers.is_empty() {
            self.tiers.push(Vec::new());
        }
        self.tiers[0].push(part);
        self.publish_snapshot();
        let mut tier_index: usize = 0;
        loop {
            if tier_index >= self.tiers.len() {
                break;
            }
            if self.tiers[tier_index].len() < self.fanout {
                break;
            }
            let group: Vec<Arc<ProtoPart>> = std::mem::take(&mut self.tiers[tier_index]);
            assert_eq!(group.len(), self.fanout, "a full tier holds the fanout count");
            let parts_merged: usize = group.len();
            let live_before: usize = live_bytes();
            reset_peak();
            let merge_started: Instant = Instant::now();
            let (merged, times): (Arc<ProtoPart>, MergeTimes) = merge_parts(&group, self.with_answers);
            let total_ms: f64 = merge_started.elapsed().as_secs_f64() * 1000.0;
            let peak: usize = peak_bytes();
            let live_after: usize = live_bytes();
            let tracks_after: usize = merged.track_count();
            self.merges.push(MergeRecord {
                tracks_after,
                parts_merged,
                total_ms,
                storage_ms: times.storage_ms,
                answers_ms: times.answers_ms,
                live_before,
                peak,
                live_after,
            });
            if tier_index + 1 >= self.tiers.len() {
                self.tiers.push(Vec::new());
            }
            self.tiers[tier_index + 1].push(merged);
            self.publish_snapshot();
            tier_index += 1;
        }
        return append_started.elapsed().as_secs_f64() * 1000.0;
    }

    /// Number of live parts in the current snapshot.
    pub fn live_part_count(&self) -> usize {
        let mut count: usize = 0;
        for tier in &self.tiers {
            count += tier.len();
        }
        return count;
    }
}
