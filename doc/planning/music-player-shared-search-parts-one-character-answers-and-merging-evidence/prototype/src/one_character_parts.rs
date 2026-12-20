//! Parts that carry their one-character answers and the uncached parts search.

/// Import an item used by this module.
use std::collections::HashMap;
/// Import an item used by this module.
use std::sync::Arc;

/// Import an item used by this module.
use crate::search_index::{ListedFolders, listed_folders_of};
/// Import an item used by this module.
use crate::search_index_batch::PreparedBatch;
/// Import an item used by this module.
use crate::search_index_query::{PARALLEL_SCAN_FROM, QueryStart, finish_track_query, start_query};
/// Import an item used by this module.
use crate::search_index_query_scan::track_matches;
/// Import an item used by this module.
use crate::search_index_rank::{Ranked, select_best};
/// Import an item used by this module.
use crate::search_index_records::FolderRecord;
/// Import an item used by this module.
use crate::search_index_storage::PartStorage;
/// Import an item used by this module.
use crate::search_index_top::{TRACK_KEEP, rank_members, single_character_matches_uncached};
/// Import an item used by this module.
use crate::search_index_view::{ResultView, TrackView};
/// Import an item used by this module.
use crate::search_matcher::WORD_SEPARATORS;
/// Import an item used by this module.
use crate::search_results::SearchState;
/// Import an item used by this module.
use crate::variants::ProtoSnapshot;

/// Best tracks of one part for one first character,
/// with local track ids.
#[derive(Debug)]
pub struct PartAnswer {
    /// Number of tracks in the part that matched the character.
    pub matched: usize,
    /// Best `TRACK_KEEP` local ranked tracks in result order.
    pub best: Vec<Ranked>,
}

/// One immutable part with its storage and optional carried answers.
#[derive(Debug)]
pub struct ProtoPart {
    /// Library position of the part's first track.
    pub start: usize,
    /// Text and buckets of the part with local track ids.
    pub storage: PartStorage,
    /// Carried best answers for every first character in this part,
    /// empty when not used.
    pub answers: HashMap<char, PartAnswer>,
}

/// Methods or trait implementation of the prototype value.
impl ProtoPart {
    /// Build one part from a prepared batch,
    /// optionally carrying its first-character answers.
    pub fn from_batch(
        start: usize,
        batch: PreparedBatch,
        with_answers: bool,
    ) -> ProtoPart {
        let storage: PartStorage = PartStorage::from_batch(batch);
        let answers: HashMap<char, PartAnswer> = if with_answers {
            compute_part_answers(&storage)
        } else {
            HashMap::new()
        };
        return ProtoPart {
            start,
            storage,
            answers,
        };
    }

    /// Number of tracks the part holds.
    pub fn track_count(&self) -> usize {
        return self.storage.track_count();
    }
}

/// Result view over one part's storage,
/// for selecting a part's best tracks.
pub struct PartResultView<'part> {
    /// Storage whose paths are read by the tie order.
    pub storage: &'part PartStorage,
}

/// Methods or trait implementation of the prototype value.
impl ResultView for PartResultView<'_> {
    /// Method `path` of the result view.
    fn path(
        &self,
        position: usize,
    ) -> &str {
        return self.storage.path(position);
    }

    /// Method `folder` of the result view.
    fn folder(
        &self,
        slot: usize,
    ) -> Option<&FolderRecord> {
        return self.storage.folders.get(slot);
    }

    /// Method `listed_folders` of the result view.
    fn listed_folders(&self) -> ListedFolders<'_> {
        return listed_folders_of(&self.storage.folders);
    }

    /// Method `root_group_listed` of the result view.
    fn root_group_listed(&self) -> bool {
        return self.storage.has_root_track && self.storage.root_prefixed;
    }
}

/// Compute one part's best answer for one character.
pub fn part_answer_for(
    storage: &PartStorage,
    character: char,
) -> PartAnswer {
    let terms: Vec<String> = vec![character.to_string()];
    let joined: String = character.to_string();
    let ranked: Vec<Ranked> = rank_members(storage, storage.bucket_first(character), &terms, &joined);
    let matched: usize = ranked.len();
    let view: PartResultView<'_> = PartResultView { storage };
    let best: Vec<Ranked> = select_best(&view, ranked, TRACK_KEEP);
    return PartAnswer { matched, best };
}

/// Compute answers for every first character the part holds.
pub fn compute_part_answers(storage: &PartStorage) -> HashMap<char, PartAnswer> {
    let mut keys: Vec<char> = storage.by_first.keys().copied().collect();
    keys.sort_unstable();
    let mut answers: HashMap<char, PartAnswer> = HashMap::with_capacity(keys.len());
    for character in keys {
        answers.insert(character, part_answer_for(storage, character));
    }
    return answers;
}

/// A character for a one-term query that has a dedicated one-character answer.
pub fn single_character_of(terms: &[String]) -> Option<char> {
    if let [only] = terms {
        let mut characters = only.chars();
        if let (Some(character), None) = (characters.next(), characters.next())
            && !WORD_SEPARATORS.contains(&character)
        {
            return Some(character);
        }
    }
    return None;
}

/// Search a snapshot without any cache,
/// matching the crate's parts search.
pub fn search_uncached(
    snapshot: &ProtoSnapshot,
    query: &str,
) -> SearchState {
    let (terms, joined): (Vec<String>, String) = match start_query(query, snapshot.track_count) {
        QueryStart::Finished(state) => return state,
        QueryStart::Ready(terms, joined) => (terms, joined),
    };
    let mut candidates: Vec<Ranked> = Vec::new();
    let mut track_total: usize = 0;
    for part in &snapshot.parts {
        let (mut part_ranked, part_total): (Vec<Ranked>, usize) =
            track_matches(&part.storage, &terms, &joined, PARALLEL_SCAN_FROM);
        track_total += part_total;
        for candidate in &mut part_ranked {
            candidate.id = u32::try_from(part.start + candidate.id as usize)
                .expect("a library holds under four billion tracks");
        }
        candidates.extend(part_ranked);
    }
    return finish_track_query(snapshot, query, &terms, &joined, candidates, track_total);
}

/// Search using the best answers carried by each part.
pub fn search_part_carried(
    snapshot: &ProtoSnapshot,
    query: &str,
) -> SearchState {
    let (terms, joined): (Vec<String>, String) = match start_query(query, snapshot.track_count) {
        QueryStart::Finished(state) => return state,
        QueryStart::Ready(terms, joined) => (terms, joined),
    };
    if let Some(character) = single_character_of(&terms) {
        let mut candidates: Vec<Ranked> = Vec::new();
        let mut track_total: usize = 0;
        for part in &snapshot.parts {
            if let Some(answer) = part.answers.get(&character) {
                track_total += answer.matched;
                for ranked in &answer.best {
                    let mut shifted: Ranked = *ranked;
                    shifted.id = u32::try_from(part.start + shifted.id as usize)
                        .expect("a library holds under four billion tracks");
                    candidates.push(shifted);
                }
            }
        }
        return finish_track_query(snapshot, query, &terms, &joined, candidates, track_total);
    }
    return search_uncached(snapshot, query);
}
