//! Choosing a query's bucket and tiering its members.
//!
//! What:
//! one query's candidate members come from the smallest bucket among its terms,
//! or from every track when no term has a bucket key;
//! a large bucket is tiered on several threads and a single character asks the view for its answer.
//! Why:
//! the whole index and a snapshot of parts share this matching work,
//! so both test members with the same tier rule and scan shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function trackMatches(view: TrackView, terms: string[], joined: string, parallelFrom: number): [Ranked[], number] { /* ... */ }
//! ```

/// Imports the thread module whose scope splits a large tier across workers.
use std::thread;

/// Imports the bit,
/// slot and folder constants that tell folders from tracks.
use crate::search_index::{
    FOLDER_BIT,
    ROOT_FOLDER_SLOT,
    UNFILED,
};
/// Imports the ranked candidate type and the cheap tier test.
use crate::search_index_rank::{
    Ranked,
    fast_tier,
};
/// Imports the one record builder that normalizes a folder name and measures its UTF-16 length.
use crate::search_index_records::folder_record;
/// Imports the track and result views that matching and folder lookup read.
use crate::search_index_view::{
    ResultView,
    TrackView,
};
/// Imports the characters that separate words in a name.
use crate::search_matcher::WORD_SEPARATORS;

/// What:
///      `pub(crate) const SCAN_THREADS: usize = 4;`.
///  How many slices a large bucket or a snapshot's parts are cut into.
/// Why:
///       Four threads cut the scan of a large bucket or part list to a fraction without taking the whole machine for a keystroke.
pub(crate) const SCAN_THREADS: usize = 4;

/// What:
///      `fn bucket_chunk(term: &str) -> Vec<char>`.
///  The first one or two characters of a term,
/// up to its first separator.
/// Why:
///       A match of the term starts at a word start and covers these characters,
/// so they select the bucket.
fn bucket_chunk(term: &str) -> Vec<char> {
    // Collect at most two characters before the first word separator.
    let mut chunk: Vec<char> = Vec::new();
    for character in term.chars() {
        if WORD_SEPARATORS.contains(&character) || chunk.len() == 2 {
            break;
        }
        chunk.push(character);
    }
    return chunk;
}

/// What:
///      `fn candidate_members(view: &impl TrackView, terms: &[String]) -> Option<&[u32]>`.
///  The smallest bucket among the terms,
/// or `None` when every term starts with a separator and no bucket applies.
/// Why:
///       Every term must match,
/// so any term's bucket holds every match;
/// the shortest is the cheapest to test.
fn candidate_members<'view, V: TrackView + ?Sized>(
    view: &'view V,
    terms: &[String],
) -> Option<&'view [u32]> {
    // Keep the smallest bucket seen so far.
    let mut best: Option<&[u32]> = None;
    for term in terms {
        // A term's bucket key is its first one or two characters before a separator.
        let chunk: Vec<char> = bucket_chunk(term);
        // A term that starts with a separator adds no bucket constraint.
        let list: &[u32] = match chunk.as_slice() {
            [] => continue,
            [only] => view.bucket_first(*only),
            [first, second, ..] => view.bucket_pair((*first, *second)),
        };
        // Keep this list when it is shorter than the current best.
        let shorter: bool = match best {
            Some(current) => list.len() < current.len(),
            None => true,
        };
        if shorter {
            best = Some(list);
        }
    }
    return best;
}

/// What:
///      `pub(crate) fn candidate_member_count(view: &impl TrackView, terms: &[String]) -> usize`.
///  How many members choosing this view's bucket would tier,
/// which is every track when no term has a bucket key.
/// Why:
///       A snapshot sums this over its parts to decide whether all parts together have enough work for threads,
/// without starting a scan first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const candidateMemberCount = (view: TrackView, terms: string[]): number => candidateMembers(view, terms)?.length ?? view.trackCount();
/// ```
pub(crate) fn candidate_member_count<V: TrackView + ?Sized>(
    view: &V,
    terms: &[String],
) -> usize {
    // Use the chosen bucket's length, or every track when no bucket applies.
    let work: usize = match candidate_members(view, terms) {
        Some(members) => members.len(),
        None => view.track_count(),
    };
    // Hand back the number of members this view would tier.
    return work;
}

/// What:
/// `tier_one` ranks the track at `position` when it matches the terms and pushes it into `into`.
/// Why:
/// the one place that turns a match into a ranked entry,
/// shared by every scan shape.
fn tier_one<V: TrackView + ?Sized>(
    view: &V,
    position: usize,
    terms: &[String],
    joined: &str,
    into: &mut Vec<Ranked>,
) {
    // Count one track title tested in a test build before testing it.
    #[cfg(test)]
    crate::search_counted_work::note_track_title_tested();
    // Test the track's normalized title and keep its tier and ordering keys.
    if let Some(tier) = fast_tier(view.norm(position), terms, joined) {
        into.push(Ranked {
            tier,
            nlen: view.nlen(position),
            id: u32::try_from(position).unwrap_or(u32::MAX),
        });
    }
}

/// What:
/// `tier_members` tiers a slice of bucket members on the calling thread.
/// Why:
/// the sequential scan,
/// and the work each thread of the parallel scan does.
fn tier_members<V: TrackView + ?Sized>(
    view: &V,
    members: &[u32],
    terms: &[String],
    joined: &str,
) -> Vec<Ranked> {
    // Rank each member in bucket order.
    let mut ranked: Vec<Ranked> = Vec::new();
    for (position, member) in members.iter().enumerate() {
        // TRIAL: re-tier every earlier member for each member so the count grows quadratically.
        let mut repeated: Vec<Ranked> = Vec::new();
        for earlier in &members[..position] {
            tier_one(view, *earlier as usize, terms, joined, &mut repeated);
        }
        std::hint::black_box(repeated);
        tier_one(view, *member as usize, terms, joined, &mut ranked);
    }
    return ranked;
}

/// What:
/// `pub(crate) fn tier_candidate_range` ranks the members or track positions of one part at positions
/// `start` up to `end` in the candidate work `view` would tier for `terms`.
/// Why:
/// a snapshot's parts scan cuts a large part at thread-share boundaries by candidate count,
/// so one part's chosen bucket or full track range can be tiered a slice at a time without changing the match rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tierCandidateRange(view: TrackView, terms: string[], joined: string, start: number, end: number): Ranked[] {
///   const members = candidateMembers(view, terms);
///   const positions = members ? members.slice(start, end) : range(start, end);
///   return positions.flatMap((position) => tierOne(view, position, terms, joined));
/// }
/// ```
pub(crate) fn tier_candidate_range<V: TrackView + ?Sized>(
    view: &V,
    terms: &[String],
    joined: &str,
    start: usize,
    end: usize,
) -> Vec<Ranked> {
    // Collect the ranked matches of this range in candidate order.
    let mut ranked: Vec<Ranked> = Vec::new();
    match candidate_members(view, terms) {
        Some(members) => {
            // A bucket-backed query tiers the chosen slice of this part's bucket members.
            for member in &members[start..end] {
                tier_one(view, *member as usize, terms, joined, &mut ranked);
            }
        }
        None => {
            // A query with no bucket key tiers this slice of every part-local track position.
            for position in start..end {
                tier_one(view, position, terms, joined, &mut ranked);
            }
        }
    }
    return ranked;
}

/// What:
/// `tier_in_parallel` tiers a bucket in `SCAN_THREADS` slices at once and joins them in slice order.
/// Why:
/// the joined vector equals the sequential one entry for entry,
/// so the ranking and the counts are unchanged.
fn tier_in_parallel<V: TrackView + Sync + ?Sized>(
    view: &V,
    members: &[u32],
    terms: &[String],
    joined: &str,
) -> Vec<Ranked> {
    // Cut the bucket into equal slices and log the scan shape.
    let slice_len: usize = members.len().div_ceil(SCAN_THREADS);
    tracing::debug!(
        members = members.len(),
        slice_len,
        "tiering a large bucket on several threads"
    );
    // Spawn one thread per slice and join their ranked lists in slice order.
    #[cfg_attr(
        dylint_lib = "monochromatic_lint_closure",
        expect(
            avoidable_closure,
            reason = "std::thread::scope takes only a callable bounded by the scope, and the scoped spawn takes only a callable that borrows the view, the slice and the terms; no named function can carry them and no loop can start the threads"
        )
    )]
    return thread::scope(|scope| {
        let mut workers: Vec<std::thread::ScopedJoinHandle<'_, Vec<Ranked>>> = Vec::new();
        for slice in members.chunks(slice_len) {
            workers.push(scope.spawn(move || return tier_members(view, slice, terms, joined)));
        }
        let mut all: Vec<Ranked> = Vec::new();
        for worker in workers {
            match worker.join() {
                Ok(part) => all.extend(part),
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        return all;
    });
}

/// What:
///      `pub(crate) fn single_character_query(terms: &[String]) -> Option<char>`.
///  The character of a query that is exactly one non-separator character,
/// or `None` for every other query.
/// Why:
///       The whole index and the parts snapshot both check the same rule for the dedicated single-character answer,
/// so the parts snapshot can look up its held snapshot answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const singleCharacterQuery = (terms: string[]): string | undefined => terms.length === 1 && [...terms[0]].length === 1 && !SEPARATORS.has(terms[0]) ? terms[0] : undefined;
/// ```
pub(crate) fn single_character_query(terms: &[String]) -> Option<char> {
    // Only a query of exactly one non-separator character uses the dedicated answer.
    if let [only] = terms {
        let mut characters = only.chars();
        if let (Some(character), None) = (characters.next(), characters.next())
            && !WORD_SEPARATORS.contains(&character)
        {
            // Hand back the one character.
            return Some(character);
        }
    }
    // Every other query has no single-character answer.
    return None;
}

/// What:
///      `pub(crate) fn track_matches(view: &impl TrackView, terms: &[String], joined: &str, parallel_from: usize) -> (Vec<Ranked>, usize)`.
///  Ranks the tracks that match the terms and counts them.
/// Why:
///       A single-character query asks the view for its answer;
/// any other query tiers its smallest bucket,
/// or every track when no bucket applies.
/// A bucket of `parallel_from` members or more is tiered by several threads,
/// because that scan is the largest part of a keystroke and the members are independent;
/// the answer is the same in either case.
pub(crate) fn track_matches<V: TrackView + Sync + ?Sized>(
    view: &V,
    terms: &[String],
    joined: &str,
    parallel_from: usize,
) -> (Vec<Ranked>, usize) {
    // A single non-separator character has a dedicated answer in the view.
    if let Some(character) = single_character_query(terms) {
        return view.single_character_matches(character);
    }
    // Pick the smallest bucket among the terms and tier its members.
    let ranked: Vec<Ranked> = match candidate_members(view, terms) {
        Some(members) if members.len() >= parallel_from => {
            tier_in_parallel(view, members, terms, joined)
        }
        Some(members) => tier_members(view, members, terms, joined),
        None => {
            // No term had a bucket key, so every track is tested.
            let mut every: Vec<Ranked> = Vec::new();
            for position in 0..view.track_count() {
                tier_one(view, position, terms, joined, &mut every);
            }
            every
        }
    };
    // Report the ranked matches and how many matched.
    let matched: usize = ranked.len();
    return (ranked, matched);
}

/// What:
/// `folder_matches` ranks the listed folders that match the terms.
/// Why:
/// folders are few,
/// so each query tests all of them,
/// and a folder never enters the cached track answers.
pub(crate) fn folder_matches<V: ResultView + ?Sized>(
    view: &V,
    terms: &[String],
    joined: &str,
) -> Vec<Ranked> {
    // Rank every listed folder whose normalized name matches all terms.
    let mut ranked: Vec<Ranked> = Vec::new();
    for slot in view.listed_folders() {
        let Some(record) = view.folder(slot) else {
            continue;
        };
        if let Some(tier) = fast_tier(&record.norm, terms, joined) {
            ranked.push(Ranked {
                tier,
                nlen: record.nlen,
                id: FOLDER_BIT | u32::try_from(slot).unwrap_or(0),
            });
        }
    }
    // The root-level group is a folder result only when the view lists it.
    if view.root_group_listed() {
        // Build the root group's record with the same normalization and length rule as every listed folder.
        let root = folder_record(String::from(UNFILED), false);
        if let Some(tier) = fast_tier(&root.norm, terms, joined) {
            ranked.push(Ranked {
                tier,
                nlen: root.nlen,
                id: FOLDER_BIT | ROOT_FOLDER_SLOT,
            });
        }
    }
    return ranked;
}
