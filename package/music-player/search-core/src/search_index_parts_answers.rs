//! One map of one-character answers held on each parts snapshot.
//!
//! What:
//! every parts snapshot carries one answer per first character that has a bucket:
//! how many tracks matched and the best `TRACK_KEEP` ranked tracks in library positions.
//! An append computes answers from the appended track range of its new part,
//! merges them with the answers the snapshot before it held,
//! and publishes the merged map in the same atomic compare-and-swap as the new part.
//! A replacement library or a path swap recomputes the answers from its new parts before publishing,
//! an installation carries the side-built snapshot's answers over,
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
//! function answersAfterAppendedTracks(snapshot: IndexSnapshot, previous: AnswerMap, part: Part, appendedFrom: number): AnswerMap { /* merge */ }
//! ```

/// Imports the map type that holds one answer per first character.
use std::collections::HashMap;
/// Imports the set type that finds the distinct first characters in linear time.
use std::collections::HashSet;
/// Imports the shared reference that lets snapshots share answers and best-track lists.
use std::sync::Arc;

/// Imports the track and result view fields that part answers and ranking read.
use crate::search_index_parts::{
    IndexSnapshot,
    Part,
};
/// Imports the ranked candidate type and the selection rules answers use.
use crate::search_index_rank::{
    Ranked,
    select_best,
    select_merged_best,
};
/// Imports the kept track count of a one-character answer,
/// the bucket cut and the uncached ranking.
use crate::search_index_top::{
    TRACK_KEEP,
    first_member_from,
    rank_members,
};

/// What:
/// `pub(crate) struct CharacterAnswer` is one first character's whole answer over a snapshot or one part.
/// Why:
/// `matched` supplies the truncation total and `best` supplies the best tracks to the final row selection,
/// and the tests and appends share `best` through an `Arc` instead of copying it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CharacterAnswer = { matched: number; best: readonly Ranked[] };
/// ```
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct CharacterAnswer {
    /// Number of tracks in the covered scope that matched the character.
    pub(crate) matched: usize,
    /// Best `TRACK_KEEP` ranked candidate tracks in result order.
    pub(crate) best: Arc<[Ranked]>,
}

/// What:
/// `pub(crate) type AnswerMap` is a snapshot's character answers keyed by first character.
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
/// `appended_candidates_from_local` ranks each first-character bucket's members at or after `from_local`
/// in one part and returns the matching candidates at library positions with their count.
/// Why:
/// an append needs only the appended tracks' contributions to merge with the snapshot before it,
/// whether those tracks fill a whole new part or grow the last part;
/// returning the raw candidates lets the merge drop every candidate below the old last kept one before making keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appendedCandidatesFromLocal(part: Part, fromLocal: number): Map<string, [Ranked[], number]> {
///   for (const [character, bucket] of part.byFirst) {
///     const members = bucket.slice(firstMemberFrom(bucket, fromLocal));
///     const ranked = rankMembers(part, members, character);
///     answers.set(character, [shift(part.start, ranked), ranked.length]);
///   }
/// }
/// ```
fn appended_candidates_from_local(
    part: &Part,
    from_local: usize,
) -> HashMap<char, (Vec<Ranked>, usize)> {
    // One candidate list is built for every first character that has an appended match in this part.
    let mut answers: HashMap<char, (Vec<Ranked>, usize)> =
        HashMap::with_capacity(part.storage.shared.by_first.len());
    for character in part.storage.shared.by_first.keys().copied() {
        // Read only the bucket members at or after the first appended track of this part.
        let Some(bucket) = part.storage.shared.by_first.get(&character) else {
            continue;
        };
        let start: usize = first_member_from(bucket, from_local);
        let members: &[u32] = &bucket[start..];
        if members.is_empty() {
            continue;
        }
        // A one-character query's term and joined text are both the character itself.
        let terms: Vec<String> = vec![character.to_string()];
        let joined: String = character.to_string();
        let ranked: Vec<Ranked> = rank_members(&part.storage, members, &terms, &joined);
        let matched: usize = ranked.len();
        if matched == 0 {
            continue;
        }
        // Move the matching candidates to library positions without selecting or sorting here.
        let candidates: Vec<Ranked> = shift_best_to_library(part.start, &ranked);
        answers.insert(character, (candidates, matched));
    }
    return answers;
}

/// What:
/// `shift_best_to_library` copies part-local ranked candidates at their library positions.
/// Why:
/// a snapshot's answers carry library positions like the whole index's candidates,
/// and shifting a sorted part list preserves its result order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shiftBestToLibrary = (partStart: number, best: Ranked[]): Ranked[] => best.map((c) => ({ ...c, id: partStart + c.id }));
/// ```
fn shift_best_to_library(
    part_start: usize,
    best: &[Ranked],
) -> Vec<Ranked> {
    // Copy each ranked candidate with its library position.
    let mut shifted: Vec<Ranked> = Vec::with_capacity(best.len());
    for candidate in best {
        // Convert the part-local track number to a library position.
        let shifted_id: u32 = u32::try_from(part_start + candidate.id as usize)
            .expect("a library holds under four billion tracks");
        // Keep the candidate's tier and length and replace only its track number.
        shifted.push(Ranked {
            tier: candidate.tier,
            nlen: candidate.nlen,
            id: shifted_id,
        });
    }
    return shifted;
}

/// What:
/// `merge_answer` combines the snapshot's old answer with the appended tracks' candidates for one character.
/// Why:
/// the merged best tracks are the best of the old list and the appended list;
/// every appended candidate below the old last kept one is dropped before its key is made,
/// and when none is left the old best list is shared unchanged and only the match count grows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergeAnswer(snapshot: IndexSnapshot, previous: Arc<CharacterAnswer> | undefined, next: [Ranked[], number]): Arc<CharacterAnswer> {
///   if (!previous) return new Arc({ matched: next[1], best: selectBest(snapshot, next[0], 500) });
///   const matched = previous.matched + next[1];
///   const best = selectMergedBest(snapshot, previous.best, next[0], 500);
///   return new Arc({ matched, best: best ?? previous.best });
/// }
/// ```
fn merge_answer(
    view: &IndexSnapshot,
    previous: Option<&Arc<CharacterAnswer>>,
    candidates: Vec<Ranked>,
    appended_matched: usize,
) -> Arc<CharacterAnswer> {
    // A character first seen in this append needs no old answer to merge with.
    let Some(old_answer) = previous else {
        let best: Vec<Ranked> = select_best(view, candidates, TRACK_KEEP);
        return Arc::new(CharacterAnswer {
            matched: appended_matched,
            best: Arc::from(best),
        });
    };
    // The match count always grows by the appended matches.
    let matched: usize = old_answer.matched + appended_matched;
    // Select again only when an appended candidate enters the old best list.
    match select_merged_best(view, &old_answer.best, candidates, TRACK_KEEP) {
        Some(best) => {
            return Arc::new(CharacterAnswer {
                matched,
                best: Arc::from(best),
            });
        }
        None => {
            // Share the old best list and keep only the new match count.
            return Arc::new(CharacterAnswer {
                matched,
                best: Arc::clone(&old_answer.best),
            });
        }
    }
}

/// What:
/// `answers_after_appended_tracks` returns the answer map of the snapshot after `part` is published,
/// taking the contribution only from tracks at library positions `appended_from` and later.
/// Why:
/// an append's answers must come from the names it appends,
/// not from a whole part that may also hold older names when the last part grows or parts merge;
/// unchanged characters share the old snapshot's answer through an `Arc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answersAfterAppendedTracks(view: IndexSnapshot, previous: AnswerMap, part: Part, appendedFrom: number): AnswerMap {
///   const next = new Map(previous);
///   const fromLocal = Math.max(0, appendedFrom - part.start);
///   for (const [character, answer] of partAnswersFromLocal(part, fromLocal)) next.set(character, mergeAnswer(view, previous.get(character), answer));
///   return next;
/// }
/// ```
pub(crate) fn answers_after_appended_tracks(
    view: &IndexSnapshot,
    previous: &AnswerMap,
    part: &Part,
    appended_from: usize,
) -> AnswerMap {
    // The appended tracks start this many part-local positions into the new part.
    let from_local: usize = appended_from.saturating_sub(part.start);
    // Build the appended candidates and match counts for each character that has one.
    let appended_candidates: HashMap<char, (Vec<Ranked>, usize)> =
        appended_candidates_from_local(part, from_local);
    // Start from the older answers so characters absent from the appended tracks are shared unchanged.
    let mut next: AnswerMap = previous.clone();
    next.reserve(appended_candidates.len());
    for (character, (candidates, appended_matched)) in appended_candidates {
        let merged: Arc<CharacterAnswer> = merge_answer(
            view,
            previous.get(&character),
            candidates,
            appended_matched,
        );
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
///   const characters = new Set(view.parts.flatMap((part) => [...part.byFirst.keys()]));
///   for (const character of characters) {
///     const all = view.parts.flatMap((part) => rankMembers(part, character).map(shift(part.start)));
///     answers.set(character, { matched: all.length, best: selectBest(view, all, 500) });
///   }
///   return answers;
/// }
/// ```
pub(crate) fn answers_for_parts(view: &IndexSnapshot) -> AnswerMap {
    // Collect the distinct first characters in one linear pass over the parts' buckets.
    let mut characters: HashSet<char> = HashSet::new();
    for part in &view.parts {
        for character in part.storage.shared.by_first.keys().copied() {
            characters.insert(character);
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
                best: Arc::from(best),
            }),
        );
    }
    return answers;
}

/// What:
/// `answers_heap_bytes` estimates the heap memory one answer map holds:
/// its map table,
/// each entry's wrapper and its shared best-answer list.
/// Why:
/// the answers are part of a snapshot's live memory,
/// and a report that omits them understates what the holder adds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answersHeapBytes(answers: AnswerMap): number {
///   let total = answers.capacity * mapSlot(char, Arc);
///   for (const answer of answers.values()) total += sizeof(CharacterAnswer) + answer.best.length * sizeof(Ranked) + 4 * sizeof(usize);
///   return total;
/// }
/// ```
pub(crate) fn answers_heap_bytes(answers: &AnswerMap) -> usize {
    // Count one map slot per character answer plus its allocation headers.
    let mut total: usize = answers.capacity()
        * (std::mem::size_of::<char>()
            + std::mem::size_of::<Arc<CharacterAnswer>>()
            + 1);
    for answer in answers.values() {
        // Count the answer value, the shared slice allocation and both atomic reference counts.
        total += std::mem::size_of::<CharacterAnswer>()
            + 2 * std::mem::size_of::<usize>()
            + answer.best.len() * std::mem::size_of::<Ranked>()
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
            Some(answer) => (answer.best.to_vec(), answer.matched),
            None => (Vec::new(), 0),
        };
    }
}

/// Test-only support for control arms and exact-snapshot searches.
/// Why:
/// production code carries no switch for tests,
/// so the no-answers control lives in a sidecar file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test helpers are in search_index_parts_answers_test_support.rs
/// ```
#[cfg(test)]
#[path = "search_index_parts_answers_test_support.rs"]
pub(crate) mod test_support;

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
