//! Best-five-hundred answer per first character in the shared Search index,
//! kept exact while the library grows.
//!
//! What:
//! `TopCache` remembers,
//! for each single-character query,
//! the best tracks among the first `through` tracks and how many tracks matched.
//! Asking again merges that answer with the tracks appended since,
//! and stores the merge.
//! Why:
//! a one-character query matches a large share of the library (tens of percent for common letters),
//! so ranking its whole bucket costs tens of milliseconds at one million tracks.
//! The library only grows,
//! and the result order is total,
//! so the best five hundred of the first `through` tracks plus every match among the later ones is exactly the
//! best five hundred of all of them.
//! The previous answer is therefore served immediately,
//! never out of date,
//! and the cost of a keystroke during a scan is the size of the new tracks,
//! not of the library.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const merge = (cached: Top, delta: Ranked[]) => ({ through: now, matched: cached.matched + delta.length, best: best500([...cached.best, ...delta]) });
//! ```

/// Imports the map type of the cached answers.
use std::collections::HashMap;
/// Imports the shared ownership and lock types that share the cache between searches and the warm-up thread.
use std::sync::{
    Arc,
    Mutex,
};

/// Imports the index type that the cache answers for.
use crate::search_index::SearchIndex;
/// Imports the track fields that ranking a bucket's members reads.
use crate::search_index_view::TrackView;
/// Imports the ranked candidate type,
/// the cheap tier test and the best-first selection.
use crate::search_index_rank::{
    Ranked,
    fast_tier,
    select_best,
};

/// What:
///      `pub(crate) const TRACK_KEEP: usize = 500`.
///  How many best tracks one cached answer keeps.
/// Why:
///       A result list shows at most five hundred rows,
/// and the whole answer is the best five hundred of the cached tracks and the folders,
/// so five hundred tracks are enough.
pub(crate) const TRACK_KEEP: usize = 500;

/// What:
///      `const REBUILD_ABOVE: usize = 200_000`.
///  The number of new matching tracks above which a cached answer is rebuilt instead of merged.
/// Why:
///       Merging ranks the new tracks only;
/// for a delta as large as the library,
/// ranking everything is the same work.
const REBUILD_ABOVE: usize = 200_000;

/// What:
///      `pub(crate) struct TopEntry { through, matched, best }`.
///  The exact answer of a single-character query over the first `through` tracks.
/// Why:
///       See the module description.
#[derive(Debug)]
pub(crate) struct TopEntry {
    /// Tracks at positions below this number are covered.
    through: usize,
    /// Number of covered tracks that match.
    matched: usize,
    /// The best `TRACK_KEEP` covered matches in result order.
    best: Vec<Ranked>,
}

/// What:
///      `pub(crate) struct TopCache`.
///  The cache of single-character answers,
/// shared by threads.
/// Why:
///       The query worker and the warm-up pass both read and store entries;
/// the lock guards only the map,
/// never a ranking.
#[derive(Debug, Default)]
pub(crate) struct TopCache {
    /// One entry per first character.
    entries: Mutex<HashMap<char, Arc<TopEntry>>>,
}

/// Methods of `TopCache`.
impl TopCache {
    /// What:
    /// `new` makes an empty cache.
    /// Why:
    /// a new library starts with no answers.
    pub(crate) fn new() -> TopCache {
        return TopCache::default();
    }

    /// What:
    /// `get` returns the entry of `character`,
    /// if any.
    /// Why:
    /// the entry is cloned out so ranking never holds the map lock.
    fn get(
        &self,
        character: char,
    ) -> Option<Arc<TopEntry>> {
        return match self.entries.lock() {
            Ok(map) => map.get(&character).cloned(),
            Err(poisoned) => poisoned.into_inner().get(&character).cloned(),
        };
    }

    /// What:
    /// `put` stores the entry of `character`.
    /// Why:
    /// the newest merge replaces the older one.
    fn put(
        &self,
        character: char,
        entry: Arc<TopEntry>,
    ) {
        match self.entries.lock() {
            Ok(mut map) => {
                map.insert(character, entry);
            }
            Err(poisoned) => {
                poisoned.into_inner().insert(character, entry);
            }
        }
    }

    /// What:
    /// `heap_bytes` estimates the memory the cache holds:
    /// the map's table,
    /// each entry's wrapper and its best-answer list.
    /// Why:
    /// the cached answers are part of the index's live memory,
    /// and a report that omits them understates the cost of the first-character cache.
    pub(crate) fn heap_bytes(&self) -> usize {
        let entries = match self.entries.lock() {
            Ok(map) => map,
            Err(poisoned) => poisoned.into_inner(),
        };
        let mut total: usize = entries.capacity()
            * (std::mem::size_of::<char>()
                + std::mem::size_of::<Arc<TopEntry>>()
                + 1);
        for entry in entries.values() {
            total += std::mem::size_of::<TopEntry>()
                + entry.best.capacity() * std::mem::size_of::<Ranked>()
                + 2 * std::mem::size_of::<usize>();
        }
        return total;
    }

    /// What:
    /// `covered` is the number of tracks the entry of `character` covers,
    /// or `None` without an entry.
    /// Why:
    /// the warm-up pass refreshes entries that fall behind.
    pub(crate) fn covered(
        &self,
        character: char,
    ) -> Option<usize> {
        let entry = self.get(character)?;
        return Some(entry.through);
    }
}

/// What:
///      `pub(crate) fn rank_members(view: &impl TrackView, members: &[u32], terms: &[String], joined: &str) -> Vec<Ranked>`.
///  Tiers the bucket members that match.
/// Why:
///       A rebuild,
/// the tracks added since a cached answer,
/// and a part with no cache all rank a list of bucket members the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rankMembers(view: TrackView, members: number[], terms: string[], joined: string): Ranked[] { /* fast_tier each member */ }
/// ```
pub(crate) fn rank_members<V: TrackView + ?Sized>(
    view: &V,
    members: &[u32],
    terms: &[String],
    joined: &str,
) -> Vec<Ranked> {
    // Collect the bucket members that match every term, in bucket order.
    let mut ranked: Vec<Ranked> = Vec::with_capacity(members.len());
    for member in members {
        // Test one member's normalized title and keep its tier and ordering keys.
        if let Some(tier) = fast_tier(view.norm(*member as usize), terms, joined) {
            ranked.push(Ranked {
                tier,
                nlen: view.nlen(*member as usize),
                id: *member,
            });
        }
    }
    return ranked;
}

/// What:
///      `pub(crate) fn single_character_matches_uncached(view: &impl TrackView, character: char) -> (Vec<Ranked>, usize)`.
///  Ranks every matching track of a one-character query without storing or reading a cached answer.
/// Why:
///       The parts shape may not write a shared cache while searching,
/// so it computes the same answer each time;
/// the ranking is the one `single_character_tracks` uses when its cache misses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function singleCharacterMatchesUncached(view: TrackView, c: string): [Ranked[], number] {
///   const everything = rankMembers(view, view.bucketFirst(c), [c], c);
///   return [everything, everything.length];
/// }
/// ```
pub(crate) fn single_character_matches_uncached<V: TrackView + ?Sized>(
    view: &V,
    character: char,
) -> (Vec<Ranked>, usize) {
    // A one-character query has one term whose normalized and joined forms are that character.
    let terms: Vec<String> = vec![character.to_string()];
    let joined: String = character.to_string();
    // Rank every member of the character's bucket; no cache entry is read or written.
    let everything: Vec<Ranked> = rank_members(view, view.bucket_first(character), &terms, &joined);
    let matched: usize = everything.len();
    // Return the ranked matches and their count.
    return (everything, matched);
}

/// What:
/// `first_member_from` is the position of the first bucket member whose track number is at least `through`.
/// Why:
/// a bucket lists track numbers in increasing order,
/// and the tracks added since a cached answer are the members from that position on.
/// A binary search keeps the cost at the logarithm of the bucket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const firstMemberFrom = (bucket: number[], through: number): number => bucket.findIndex((member) => member >= through) ?? bucket.length;
/// ```
pub(crate) fn first_member_from(
    bucket: &[u32],
    through: usize,
) -> usize {
    let mut low: usize = 0;
    let mut high: usize = bucket.len();
    while low < high {
        let middle: usize = low + (high - low) / 2;
        if (bucket[middle] as usize) < through {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    return low;
}

/// What:
/// `by_bucket_size_then_character` orders `(character, bucket size)` pairs with the largest bucket first,
/// and the smaller character first among equal sizes.
/// Why:
/// the warm-up serves the characters that most queries start with first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const byBucketSizeThenCharacter = (left: [string, number], right: [string, number]): number => right[1] - left[1] || compare(left[0], right[0]);
/// ```
fn by_bucket_size_then_character(
    left: &(char, usize),
    right: &(char, usize),
) -> std::cmp::Ordering {
    return right.1.cmp(&left.1).then(left.0.cmp(&right.0));
}

/// What:
///      `pub(crate) fn single_character_tracks(index: &SearchIndex, character: char) -> (Vec<Ranked>, usize)`.
///  The best tracks for a query that is one character,
/// with the number of matching tracks.
/// Why:
///       Serves the cached answer merged with the tracks appended after it,
/// and stores the merge,
/// so the next keystroke starts from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function singleCharacterTracks(index: SearchIndex, c: string): [Ranked[], number] { /* cached + delta */ }
/// ```
pub(crate) fn single_character_tracks(
    index: &SearchIndex,
    character: char,
) -> (Vec<Ranked>, usize) {
    let terms: Vec<String> = vec![character.to_string()];
    let joined: String = character.to_string();
    let bucket: &[u32] = index.bucket_first(character);
    let now: usize = index.track_count();
    let cached: Option<Arc<TopEntry>> = index.top().get(character);
    if let Some(entry) = &cached {
        let start: usize = first_member_from(bucket, entry.through);
        let delta: &[u32] = &bucket[start..];
        if delta.is_empty() {
            return (entry.best.clone(), entry.matched);
        }
        if delta.len() <= REBUILD_ABOVE {
            let mut combined: Vec<Ranked> = entry.best.clone();
            let fresh: Vec<Ranked> = rank_members(index, delta, &terms, &joined);

            let matched: usize = entry.matched + fresh.len();
            combined.extend(fresh);
            let best: Vec<Ranked> = select_best(index, combined, TRACK_KEEP);
            index.top().put(
                character,
                Arc::new(TopEntry {
                    through: now,
                    matched,
                    best: best.clone(),
                }),
            );
            return (best, matched);
        }
    }
    let everything: Vec<Ranked> = rank_members(index, bucket, &terms, &joined);
    let matched: usize = everything.len();
    let best: Vec<Ranked> = select_best(index, everything, TRACK_KEEP);
    index.top().put(
        character,
        Arc::new(TopEntry {
            through: now,
            matched,
            best: best.clone(),
        }),
    );
    return (best, matched);
}

/// What:
///      `pub fn warm_characters(index: &SearchIndex) -> Vec<char>`.
///  The first characters whose cached answer is missing or behind the library,
/// largest bucket first.
/// Why:
///       A background pass refreshes them one at a time,
/// so the first keystroke of a common letter is a cache read.
#[must_use]
pub fn warm_characters(index: &SearchIndex) -> Vec<char> {
    let mut behind: Vec<(char, usize)> = Vec::new();
    for (character, bucket_len) in index.first_characters() {
        let covered_enough: bool = match index.top().covered(character) {
            Some(through) => through >= index.track_count(),
            None => false,
        };
        if bucket_len > 0 && !covered_enough {
            behind.push((character, bucket_len));
        }
    }
    behind.sort_by(by_bucket_size_then_character);
    let mut characters: Vec<char> = Vec::with_capacity(behind.len());
    for (character, _bucket_len) in behind {
        characters.push(character);
    }
    return characters;
}
