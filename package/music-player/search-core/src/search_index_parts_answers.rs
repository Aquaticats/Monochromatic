//! One map of one-character answers held on each parts snapshot.
//!
//! What:
//! every parts snapshot carries one answer per first character that has a bucket:
//! how many tracks matched and the best `TRACK_KEEP` ranked tracks in library positions.
//! An append computes the new part's answers,
//! merges them with the answers the snapshot before it held,
//! and publishes the merged map in the same atomic compare-and-swap as the new part.
//! A replacement library or a path swap recomputes the answers from its new parts before publishing,
//! and a clear publishes an empty map.
//! A one-character search reads the loaded snapshot's answer and ranks nothing.
//! Why:
//! the owner accepted the slower one-character search of the parts shape as a cost to lower;
//! one map on the snapshot replaces ranking every part on every keystroke without a cache mutex,
//! because the map is immutable beside the parts it describes and has the same writer that builds the part.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type CharacterAnswer = { matched: number; best: Ranked[] };
//! type AnswerMap = Map<string, CharacterAnswer>;
//! function answersAfterPart(snapshot: IndexSnapshot, previous: AnswerMap, part: Part): AnswerMap { /* merge */ }
//! ```

/// Imports the map type that holds one answer per first character.
use std::collections::HashMap;
/// Imports the shared reference that lets a new snapshot share unchanged character answers with the old one.
use std::sync::Arc;

/// Imports the track view and result view fields that part answers and ranking read.
use crate::search_index_parts::{
    IndexSnapshot,
    Part,
};
/// Imports the ranked candidate type and the best-first selection.
use crate::search_index_rank::{
    Ranked,
    select_best,
};
/// Imports the kept track count of a one-character answer and the uncached ranking.
use crate::search_index_top::{
    TRACK_KEEP,
    rank_members,
    single_character_matches_uncached,
};

/// What:
/// `pub(crate) struct CharacterAnswer` is one first character's whole answer over a snapshot or one part.
/// Why:
/// `matched` supplies the truncation total and `best` supplies the best tracks to the final row selection,
/// so a search needs no other scan of the character's bucket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CharacterAnswer = { matched: number; best: Ranked[] };
/// ```
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct CharacterAnswer {
    /// Number of tracks in the covered scope that matched the character.
    pub(crate) matched: usize,
    /// Best `TRACK_KEEP` ranked candidate tracks in result order.
    pub(crate) best: Vec<Ranked>,
}

/// What:
/// `pub(crate) type AnswerMap` is a snapshot's or a part's character answers keyed by first character.
/// Why:
/// each snapshot holds one immutable map beside its parts and each character answer is shared
/// through an `Arc` with snapshots that did not change it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnswerMap = Map<string, Arc<CharacterAnswer>>;
/// ```
pub(crate) type AnswerMap = HashMap<char, Arc<CharacterAnswer>>;

/// What:
/// `part_answers` ranks every first-character bucket of one part and keeps its best tracks.
/// Why:
/// an append needs only the new part's answers to merge with the snapshot before it;
/// selecting the part's best `TRACK_KEEP` tracks is exact because no track outside that list can enter
/// the best `TRACK_KEEP` of a library that contains this part in full.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function partAnswers(part: Part): Map<string, CharacterAnswer> {
///   for (const character of part.byFirst.keys()) best.set(character, selectBest(part, rankMembers(part, character), 500));
/// }
/// ```
pub(crate) fn part_answers(part: &Part) -> HashMap<char, CharacterAnswer> {
    // One answer is built for every first character that has a bucket in this part.
    let mut answers: HashMap<char, CharacterAnswer> =
        HashMap::with_capacity(part.storage.shared.by_first.len());
    for character in part.storage.shared.by_first.keys().copied() {
        // Rank every member of this character's bucket and count its matches.
        let (ranked, matched): (Vec<Ranked>, usize) =
            single_character_matches_uncached(&part.storage, character);
        // Keep only the best tracks this part can contribute to a global answer.
        let best: Vec<Ranked> = select_best(&part.storage, ranked, TRACK_KEEP);
        // Store the part-local answer under its character.
        answers.insert(
            character,
            CharacterAnswer {
                matched,
                best,
            },
        );
    }
    return answers;
}

/// What:
/// `shift_answer_to_library` turns a part-local answer's track numbers into library positions.
/// Why:
/// a snapshot's answers carry library positions like the whole index's candidates,
/// so final selection and row building can read a snapshot's view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shiftAnswerToLibrary(partStart: number, answer: CharacterAnswer): CharacterAnswer {
///   return { matched: answer.matched, best: answer.best.map((c) => ({ ...c, id: partStart + c.id })) };
/// }
/// ```
fn shift_answer_to_library(
    part_start: usize,
    answer: &CharacterAnswer,
) -> CharacterAnswer {
    // Copy each ranked candidate with its library position.
    let mut best: Vec<Ranked> = Vec::with_capacity(answer.best.len());
    for candidate in &answer.best {
        // Convert the part-local track number to a library position.
        let shifted_id: u32 = u32::try_from(part_start + candidate.id as usize)
            .expect("a library holds under four billion tracks");
        // Keep the candidate's tier and length and replace only its track number.
        best.push(Ranked {
            tier: candidate.tier,
            nlen: candidate.nlen,
            id: shifted_id,
        });
    }
    // Return the shifted answer with the same match count.
    return CharacterAnswer {
        matched: answer.matched,
        best,
    };
}

/// What:
/// `merge_answer` combines the snapshot's old answer with the new part's answer for one character.
/// Why:
/// the old best tracks and the new part's best tracks contain every candidate that can be in the new best,
/// so one selection over both gives the exact new answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergeAnswer(snapshot: IndexSnapshot, previous: CharacterAnswer | undefined, next: CharacterAnswer): Arc<CharacterAnswer> {
///   if (!previous) return new Arc(next);
///   return new Arc({ matched: previous.matched + next.matched, best: selectBest(snapshot, [...previous.best, ...next.best], 500) });
/// }
/// ```
fn merge_answer(
    view: &IndexSnapshot,
    previous: Option<&Arc<CharacterAnswer>>,
    part_answer: &CharacterAnswer,
    part_start: usize,
) -> Arc<CharacterAnswer> {
    // A character that appeared first in this part needs no merge with an older answer.
    let Some(old_answer) = previous else {
        // Shift the part's local answer into library positions and wrap it for sharing.
        return Arc::new(shift_answer_to_library(part_start, part_answer));
    };
    // Start with every track the older snapshot offered for this character.
    let mut combined: Vec<Ranked> = Vec::with_capacity(old_answer.best.len() + part_answer.best.len());
    combined.extend_from_slice(&old_answer.best);
    // Add the new part's best tracks at their library positions.
    let shifted: CharacterAnswer = shift_answer_to_library(part_start, part_answer);
    combined.extend_from_slice(&shifted.best);
    // Select the best tracks of both together in the new snapshot's path order.
    let best: Vec<Ranked> = select_best(view, combined, TRACK_KEEP);
    // Sum the match counts and share the merged answer.
    return Arc::new(CharacterAnswer {
        matched: old_answer.matched + part_answer.matched,
        best,
    });
}

/// What:
/// `answers_after_part` returns the answer map of the snapshot that adds `part` to the snapshot `previous` describes.
/// Why:
/// an append builds its next snapshot beside the old one and needs a complete immutable answer map for it;
/// unchanged characters share the old snapshot's answer through an `Arc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answersAfterPart(view: IndexSnapshot, previous: AnswerMap, part: Part): AnswerMap {
///   const next = new Map(previous);
///   for (const [character, answer] of partAnswers(part)) next.set(character, mergeAnswer(view, previous.get(character), answer, part.start));
///   return next;
/// }
/// ```
pub(crate) fn answers_after_part(
    view: &IndexSnapshot,
    previous: &AnswerMap,
    part: &Part,
) -> AnswerMap {
    // Build one local answer per first character the new part holds.
    let local_answers: HashMap<char, CharacterAnswer> = part_answers(part);
    // Start from the older answers so characters absent from the new part are shared unchanged.
    let mut next: AnswerMap = previous.clone();
    next.reserve(local_answers.len());
    // Merge each character the new part added into the snapshot's answer map.
    for (character, part_answer) in local_answers {
        let merged: Arc<CharacterAnswer> =
            merge_answer(view, previous.get(&character), &part_answer, part.start);
        next.insert(character, merged);
    }
    return next;
}

/// What:
/// `answers_for_parts` builds every answer of `view` from the view's own parts.
/// Why:
/// a replaced library and a path swap publish parts whose paths may reorder tied tracks,
/// so they recompute the snapshot's answers against the new view before publishing;
/// a clear has no parts and gets an empty map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answersForParts(view: IndexSnapshot): AnswerMap {
///   for (const character of allFirstCharacters(view.parts)) {
///     const all = view.parts.flatMap((part) => rankMembers(part, character).map(shift(part.start)));
///     answers.set(character, { matched: all.length, best: selectBest(view, all, 500) });
///   }
///   return answers;
/// }
/// ```
pub(crate) fn answers_for_parts(view: &IndexSnapshot) -> AnswerMap {
    // Collect the distinct first characters that any part holds a bucket for.
    let mut characters: Vec<char> = Vec::new();
    for part in &view.parts {
        for character in part.storage.shared.by_first.keys().copied() {
            if !characters.contains(&character) {
                characters.push(character);
            }
        }
    }
    // Build one answer per character over every part in library order.
    let mut answers: AnswerMap = HashMap::with_capacity(characters.len());
    for character in characters {
        // A one-character query's term and joined text are both the character itself.
        let terms: Vec<String> = vec![character.to_string()];
        let joined: String = character.to_string();
        let mut all: Vec<Ranked> = Vec::new();
        let mut matched: usize = 0;
        for part in &view.parts {
            // Skip a part that has no bucket for this character without allocating a candidate list.
            let Some(bucket) = part.storage.shared.by_first.get(&character) else {
                continue;
            };
            // Rank this part's matching members and count them toward the snapshot total.
            let ranked: Vec<Ranked> = rank_members(&part.storage, bucket, &terms, &joined);
            matched += ranked.len();
            // Shift every part-local candidate to its library position.
            for candidate in ranked {
                let shifted_id: u32 = u32::try_from(part.start + candidate.id as usize)
                    .expect("a library holds under four billion tracks");
                all.push(Ranked {
                    tier: candidate.tier,
                    nlen: candidate.nlen,
                    id: shifted_id,
                });
            }
        }
        // Keep the snapshot's best tracks in the new snapshot's path order.
        let best: Vec<Ranked> = select_best(view, all, TRACK_KEEP);
        answers.insert(
            character,
            Arc::new(CharacterAnswer {
                matched,
                best,
            }),
        );
    }
    return answers;
}

/// What:
/// `answers_heap_bytes` estimates the heap memory one answer map holds:
/// its map table,
/// each entry's wrapper and its best-answer vector.
/// Why:
/// the answers are part of a snapshot's live memory,
/// and a report that omits them understates what the holder adds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answersHeapBytes(answers: AnswerMap): number {
///   let total = answers.capacity * mapSlot(char, Arc);
///   for (const answer of answers.values()) total += sizeof(CharacterAnswer) + answer.best.capacity * sizeof(Ranked) + 2 * sizeof(usize);
///   return total;
/// }
/// ```
pub(crate) fn answers_heap_bytes(answers: &AnswerMap) -> usize {
    // Count one map slot per character answer plus the wrapper's two reference counts.
    let mut total: usize = answers.capacity()
        * (std::mem::size_of::<char>()
            + std::mem::size_of::<Arc<CharacterAnswer>>()
            + 1);
    for answer in answers.values() {
        // Count the answer value, its track list and the atomic reference counts beside it.
        total += std::mem::size_of::<CharacterAnswer>()
            + answer.best.capacity() * std::mem::size_of::<Ranked>()
            + 2 * std::mem::size_of::<usize>();
    }
    return total;
}

/// Methods of `IndexSnapshot` that read its held answers.
impl IndexSnapshot {
    /// What:
    /// `character_answer` returns the loaded snapshot's answer for `character`,
    /// or `None` when no part held a bucket for it.
    /// Why:
    /// a one-character search reads this answer instead of scanning the parts.
    pub(crate) fn character_answer(
        &self,
        character: char,
    ) -> Option<&CharacterAnswer> {
        return match self.answers.get(&character) {
            Some(answer) => Some(answer.as_ref()),
            None => None,
        };
    }

    /// What:
    /// `answer_candidates` returns the ranked track candidates and matched count for a one-character query.
    /// Why:
    /// production search and a concurrent-reader test must read the same held answer by one rule.
    pub(crate) fn answer_candidates(
        &self,
        character: char,
    ) -> (Vec<Ranked>, usize) {
        // A character with no bucket has no matching track and needs no ranking.
        return match self.character_answer(character) {
            Some(answer) => (answer.best.clone(), answer.matched),
            None => (Vec::new(), 0),
        };
    }
}

/// Test-only ways to build and search snapshots without holding answers.
#[cfg(test)]
impl IndexSnapshot {
    /// What:
    /// `search_held_answers` answers a one-character query from this exact snapshot's held answers.
    /// Why:
    /// the concurrent-reader test loads one snapshot and compares its answer with a whole index of its parts.
    pub(crate) fn search_held_answers(
        &self,
        query: &str,
    ) -> crate::search_results::SearchState {
        // Split the query into terms or return the early state for empty input.
        let (terms, joined): (Vec<String>, String) =
            match crate::search_index_query::start_query(query, self.track_count) {
                crate::search_index_query::QueryStart::Finished(state) => return state,
                crate::search_index_query::QueryStart::Ready(terms, joined) => (terms, joined),
            };
        // This test helper is only called with one-character queries.
        let character: char = crate::search_index_query_scan::single_character_query(&terms)
            .expect("search_held_answers expects a one-character query");
        // Read the held candidates and finish the same folder merge and row build as production.
        let (candidates, track_total): (Vec<Ranked>, usize) = self.answer_candidates(character);
        return crate::search_index_query::finish_track_query(
            self,
            query,
            &terms,
            &joined,
            candidates,
            track_total,
        );
    }
}

/// Test-only write and search paths that keep the old shape without one-character answers.
#[cfg(test)]
impl crate::search_index_parts::SearchIndexParts {
    /// What:
    /// `from_snapshot_for_test` wraps an existing snapshot in a fresh index so one write can be timed from it.
    /// Why:
    /// the measurement repeats one write against the same baseline snapshot without rebuilding the library.
    pub(crate) fn from_snapshot_for_test(
        snapshot: Arc<IndexSnapshot>
    ) -> crate::search_index_parts::SearchIndexParts {
        return crate::search_index_parts::SearchIndexParts {
            snapshot: arc_swap::ArcSwap::from(snapshot),
        };
    }

    /// What:
    /// `append_without_answers` appends one prepared batch while holding no one-character answers.
    /// Why:
    /// the measurement times the old shape's append against the answer-holding append on the same baseline.
    pub(crate) fn append_without_answers(
        &self,
        expected_generation: u64,
        expected_tracks: usize,
        batch: crate::search_index_batch::PreparedBatch,
    ) -> bool {
        // Read one snapshot and build the next snapshot without answer work.
        let read: Arc<IndexSnapshot> = Arc::clone(&*self.snapshot.load());
        let prepared: Option<IndexSnapshot> = crate::search_index_parts::append_next_without_answers(
            &read,
            expected_generation,
            expected_tracks,
            batch,
        );
        // A refused precondition publishes nothing.
        let Some(next_snapshot) = prepared else {
            return false;
        };
        // Publish by comparing with the snapshot read.
        return self.publish_snapshot(&read, next_snapshot);
    }

    /// What:
    /// `replace_library_without_answers` replaces the library while holding no one-character answers.
    /// Why:
    /// the measurement times the old shape's replacement against the answer-holding replacement.
    pub(crate) fn replace_library_without_answers<S: AsRef<str>>(
        &self,
        generation: u64,
        paths: &[S],
    ) -> bool {
        // Read one snapshot and build the fresh library without answer work.
        let read: Arc<IndexSnapshot> = Arc::clone(&*self.snapshot.load());
        let next: IndexSnapshot = crate::search_index_parts_replacement::prepare_replace_library_without_answers(
            generation,
            paths,
        );
        // Publish only if the pointer still names the snapshot read.
        return self.publish_snapshot(&read, next);
    }

    /// What:
    /// `replace_paths_without_answers` swaps display paths while holding no one-character answers.
    /// Why:
    /// the measurement times the old shape's path swap against the answer-holding path swap.
    pub(crate) fn replace_paths_without_answers<S: AsRef<str>>(
        &self,
        expected_generation: u64,
        new_paths: &[S],
    ) -> bool {
        // Read one snapshot and build the swapped parts without answer work.
        let read: Arc<IndexSnapshot> = Arc::clone(&*self.snapshot.load());
        let prepared: Option<IndexSnapshot> = crate::search_index_parts_replacement::prepare_replace_paths_without_answers(
            &read,
            expected_generation,
            new_paths,
        );
        // A refused swap publishes nothing.
        let Some(next) = prepared else {
            return false;
        };
        // Publish only if the pointer still names the snapshot read.
        return self.publish_snapshot(&read, next);
    }

    /// What:
    /// `search_without_answers` answers a query by scanning the parts as the old shape did.
    /// Why:
    /// the measurement compares its one-character search against the answer-holding search on the same snapshot.
    pub(crate) fn search_without_answers(
        &self,
        query: &str,
    ) -> crate::search_results::SearchState {
        // Load one snapshot for the whole query.
        let snapshot = self.snapshot.load();
        // Split the query into terms or return the early state.
        let (terms, joined): (Vec<String>, String) =
            match crate::search_index_query::start_query(query, snapshot.track_count) {
                crate::search_index_query::QueryStart::Finished(state) => return state,
                crate::search_index_query::QueryStart::Ready(terms, joined) => (terms, joined),
            };
        // Scan the parts one after another as the old one-character path did.
        let (candidates, track_total): (Vec<Ranked>, usize) =
            crate::search_index_parts::scan_parts_group(
                &snapshot.parts,
                &terms,
                &joined,
                crate::search_index_query::PARALLEL_SCAN_FROM,
            );
        // Merge folders, select rows and build the state on the snapshot view.
        return crate::search_index_query::finish_track_query(
            &**snapshot,
            query,
            &terms,
            &joined,
            candidates,
            track_total,
        );
    }
}

/// What:
/// `mod tests;` pulls in the answer-holder unit and concurrency tests from its sidecar file.
/// Why:
/// the tests live in a sidecar file so this module stays under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // unit tests are in search_index_parts_answers_tests.rs
/// ```
#[cfg(test)]
#[path = "search_index_parts_answers_tests.rs"]
mod tests;

/// What:
/// `mod measurement_tests;` pulls in the ignored scale measurement from its sidecar file.
/// Why:
/// the measurement stays out of the normal test compilation and under the code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // measurement is in search_index_parts_measurement_tests.rs
/// ```
#[cfg(test)]
#[path = "search_index_parts_measurement_tests.rs"]
mod measurement_tests;
