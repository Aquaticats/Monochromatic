//! Tier test and best-five-hundred selection for the shared Search index.
//!
//! What:
//! `fast_tier` gives the relevance tier of a normalized name without allocating,
//! and `select_best` keeps the best candidates in the result order,
//! reading names only for candidates the integer keys cannot separate.
//! Why:
//! ranking runs on every keystroke over every member of a bucket.
//! Allocating a character list per name,
//! or a collation key per match,
//! was most of the old per-keystroke cost.
//! The integer keys (tier,
//! then UTF-16 length) decide most comparisons,
//! but thousands of songs can share both,
//! so a tie is ordered by comparing the names where they are,
//! with nothing made for a song that is not shown.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const best = (matches: Ranked[]) => matches.sort(byTierLengthNamePathKindIndex).slice(0, SEARCH_RESULT_LIMIT);
//! ```

/// Imports the ordering type that ranked candidates compare with.
use std::cmp::Ordering;

/// Imports the collator that orders the names of equal candidates.
use crate::folder_rail::name_collator;
/// Imports the size from which work is shared among threads,
/// shared with the finding step.
use crate::search_index_query::PARALLEL_SCAN_FROM;
/// Imports the order among candidates of one tier and length.
use crate::search_index_tie_order::{
    Named,
    first_of_tie,
    first_of_tie_on_threads,
    full_order,
    named,
    tier_and_length,
};
/// Imports the display path and folder lookup that a whole index or a snapshot of parts provides.
use crate::search_index_view::ResultView;
/// Imports the apostrophe test,
/// the shared start rule and the inside-run test for ranking.
use crate::search_matcher_term_start::{
    is_apostrophe,
    may_term_begin,
    starts_inside_run,
};
/// Import ICU4X's collator in its borrowed form.
/// What:
///     `CollatorBorrowed` is the collator of the `icu_collator` library,
/// lending its data;
///     it is passed by `&`,
/// which lends it.
/// Why:
///     Its `compare` orders two names without building a key for either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Intl.Collator
/// ```
use icu_collator::CollatorBorrowed;

/// What:
///      `pub(crate) struct Ranked { tier, nlen, id }`.
///  A matched candidate with the two integer ordering keys.
/// Why:
///       Selecting the best candidates by these two integers first leaves the collation key,
/// the display path,
/// the kind and the position to break ties only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Ranked {
    /// Relevance tier:
    /// 0 whole name,
    /// 1 name prefix,
    /// 2 word start,
    /// 3 inside a CJK run.
    pub(crate) tier: u8,
    /// UTF-16 length of the normalized name.
    pub(crate) nlen: u32,
    /// Track position,
    /// or `FOLDER_BIT` plus a folder slot.
    pub(crate) id: u32,
}

/// What:
///      `pub(crate) fn fast_tier(norm: &str, terms: &[String], joined: &str) -> Option<u8>`.
///  The relevance tier of a normalized name for already-normalized terms,
/// or `None` when a term does not occur at an allowed start.
/// Why:
///       Same answer as `match_tier`:
/// every term must occur at an allowed start;
/// the name equal to the terms joined by a space is tier 0,
/// a name that starts with the first term is tier 1,
/// a name whose terms all start a word is tier 2,
/// and a name needing an inside-run match is tier 3.
/// It searches bytes in place,
/// so it does not allocate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fastTier = (norm: string, terms: string[], joined: string) => {
///   /* every term must mayTermBegin at some occurrence; track if any only matches inside a run */
///   return norm === joined ? 0 : norm.startsWith(terms[0]) ? 1 : allWordStart ? 2 : 3;
/// };
/// ```
pub(crate) fn fast_tier(
    norm: &str,
    terms: &[String],
    joined: &str,
) -> Option<u8> {
    // Start by believing every term has an occurrence at a word start.
    let mut every_term_starts_a_word: bool = true;
    for term in terms {
        if term.is_empty() {
            return None;
        }
        let mut from: usize = 0;
        let mut found: bool = false;
        let mut found_at_word_start: bool = false;
        while let Some(offset) = norm[from..].find(term.as_str()) {
            let start: usize = from + offset;
            // Read the whole character before this occurrence, or absent at the text start.
            let mut preceding = norm[..start].chars();
            let before: Option<char> = preceding.next_back();
            // An earlier character matters only when this one is an apostrophe.
            let earlier: Option<char> = if before.is_some_and(is_apostrophe) {
                preceding.next_back()
            } else {
                None
            };
            // Read the occurrence's first character to test the shared start rule.
            let Some(at_character) = norm[start..].chars().next() else {
                break;
            };
            if may_term_begin(earlier, before, at_character) {
                found = true;
                if !starts_inside_run(earlier, before, at_character) {
                    found_at_word_start = true;
                    break;
                }
            }
            from = start + at_character.len_utf8();
        }
        if !found {
            return None;
        }
        if !found_at_word_start {
            every_term_starts_a_word = false;
        }
    }
    if norm == joined {
        return Some(0);
    }
    if matches!(terms.first(), Some(first) if norm.starts_with(first.as_str())) {
        return Some(1);
    }
    if !every_term_starts_a_word {
        return Some(3);
    }
    return Some(2);
}

/// What:
///      `pub(crate) fn select_best<V: ResultView + ?Sized>(view: &V, matched: Vec<Ranked>, keep: usize) -> Vec<Ranked>`.
///  The best `keep` candidates in result order.
/// Why:
///       Partitioning by the integer keys finds the cut without reading a name.
/// Candidates strictly better than the cut are all kept;
/// those equal to the cut are ordered by their names to fill the remaining places.
/// Only those
/// and the kept ones have their names read.
/// The same selection runs for a whole index and for a snapshot of parts,
/// whose candidates carry library positions instead of part-local ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectBest(view: ResultView, matched: Ranked[], keep: number): Ranked[] { /* nth element by (tier, len), then tie-break */ }
/// ```
#[cfg_attr(
    dylint_lib = "monochromatic_lint_closure",
    expect(
        avoidable_closure,
        reason = "the standard sorting methods take only a comparison of two entries, so the collator can reach it only as a captured value"
    )
)]
pub(crate) fn select_best<V: ResultView + Sync + ?Sized>(
    view: &V,
    mut matched: Vec<Ranked>,
    keep: usize,
) -> Vec<Ranked> {
    // Keeping zero candidates needs no work.
    if keep == 0 {
        return Vec::new();
    }
    // The root-order collator, built once for this selection, and its borrowed form that compares.
    let owned = name_collator();
    let collator: CollatorBorrowed<'_> = owned.as_borrowed();
    // Select the candidates that fit the cut, reading names only near it.
    let mut survivors: Vec<Named<'_>> = if matched.len() > keep {
        // Put the candidate of the cut in its place by the two integers alone.
        matched.select_nth_unstable_by_key(keep - 1, tier_and_length);
        let cut: (u8, u32) = tier_and_length(&matched[keep - 1]);
        // Every candidate strictly better than the cut stands before it now, and all of them are kept.
        let mut better: Vec<Named<'_>> = Vec::with_capacity(keep);
        for candidate in &matched[..keep - 1] {
            if tier_and_length(candidate) < cut {
                better.push(named(view, *candidate));
            }
        }
        // Those equal to the cut fill the places that are left, in the full order.
        let places: usize = keep - better.len();
        let mut tied: Vec<Named<'_>> = if matched.len() >= PARALLEL_SCAN_FROM {
            first_of_tie_on_threads(view, &collator, &matched, cut, places)
        } else {
            first_of_tie(view, &collator, &matched, cut, places)
        };
        tied.sort_by(|left, right| return full_order(&collator, left, right));
        tied.truncate(places);
        better.extend(tied);
        better
    } else {
        let mut converted: Vec<Named<'_>> = Vec::with_capacity(matched.len());
        for candidate in matched {
            converted.push(named(view, candidate));
        }
        converted
    };
    // Sort the survivors in the result order.
    survivors.sort_by(|left, right| return full_order(&collator, left, right));
    // Strip the texts and hand back the ranked candidates.
    let mut best: Vec<Ranked> = Vec::with_capacity(survivors.len());
    for entry in survivors {
        best.push(entry.ranked);
    }
    return best;
}

/// What:
/// `compare_ranked` compares two ranked candidates in the full result order,
/// looking up their names only when tier and length tie.
/// Why:
/// most candidates are separated by the two integers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compareRanked(view: ResultView, collator: Intl.Collator, left: Ranked, right: Ranked): number
/// ```
fn compare_ranked<V: ResultView + ?Sized>(
    view: &V,
    collator: &CollatorBorrowed<'_>,
    left: Ranked,
    right: Ranked,
) -> Ordering {
    let by_integers: Ordering = tier_and_length(&left).cmp(&tier_and_length(&right));
    if by_integers != Ordering::Equal {
        return by_integers;
    }
    return full_order(collator, &named(view, left), &named(view, right));
}

/// What:
/// `select_merged_best` merges the old best list with new candidates,
/// dropping every new candidate below the old last kept one before reading further,
/// or returns `None` when the old list is full and no new candidate changes it.
/// Why:
/// an append usually adds no candidate better than the old 500th best,
/// so the old best list can be shared unchanged and only the match count changes;
/// when a new candidate does beat it,
/// only candidates before the old last are selected again.
///
pub(crate) fn select_merged_best<V: ResultView + Sync + ?Sized>(
    view: &V,
    old_best: &[Ranked],
    new_candidates: Vec<Ranked>,
    keep: usize,
) -> Option<Vec<Ranked>> {
    // A full old list can keep its list when no new candidate beats its last kept one.
    if old_best.len() == keep && keep > 0 {
        let old_last: &Ranked = old_best.last().expect("a full kept list has a last entry");
        // The collator that compares names, built once for this merge.
        let owned = name_collator();
        let collator: CollatorBorrowed<'_> = owned.as_borrowed();
        let mut survivors: Vec<Ranked> = Vec::new();
        for candidate in new_candidates {
            // Drop a candidate below the old last kept one.
            if compare_ranked(view, &collator, candidate, *old_last) == Ordering::Less {
                survivors.push(candidate);
            }
        }
        if survivors.is_empty() {
            return None;
        }
        // Sort only the survivors in result order before merging them into the old list.
        let survivor_count: usize = survivors.len();
        let survivors_sorted: Vec<Ranked> = select_best(view, survivors, survivor_count);
        // A few survivors are cheaper to insert than to sort the old list again.
        let compare_steps: usize = usize::BITS as usize - keep.leading_zeros() as usize;
        if survivor_count.saturating_mul(compare_steps * 2) <= keep {
            // Insert each surviving candidate into the already sorted old list without sorting the old list again.
            let mut merged: Vec<Ranked> = old_best.to_vec();
            let mut lower_bound: usize = 0;
            for survivor in survivors_sorted {
                // Binary search the insertion place in the sorted kept list.
                let mut low: usize = lower_bound;
                let mut high: usize = merged.len();
                while low < high {
                    let middle: usize = low + (high - low) / 2;
                    if compare_ranked(view, &collator, survivor, merged[middle]) == Ordering::Less {
                        high = middle;
                    } else {
                        low = middle + 1;
                    }
                }
                // The candidate is better than the old last kept one, so it enters and the worst leaves.
                merged.insert(low, survivor);
                merged.pop();
                lower_bound = low;
            }
            return Some(merged);
        }
        // Many survivors are cheaper to select again in one pass.
        let mut combined: Vec<Ranked> = Vec::with_capacity(old_best.len() + survivor_count);
        combined.extend_from_slice(old_best);
        combined.extend_from_slice(&survivors_sorted);
        return Some(select_best(view, combined, keep));
    }
    // A list with room keeps every old and new candidate up to the cap.
    let mut combined: Vec<Ranked> = Vec::with_capacity(old_best.len() + new_candidates.len());
    combined.extend_from_slice(old_best);
    combined.extend(new_candidates);
    return Some(select_best(view, combined, keep));
}
