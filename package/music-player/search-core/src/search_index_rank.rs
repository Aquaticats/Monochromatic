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
/// Imports the bit,
/// slot and marker constants that classify a candidate.
use crate::search_index::{
    FOLDER_BIT,
    ROOT_FOLDER_SLOT,
    UNFILED,
};
/// Imports the display path and folder lookup that a whole index or a snapshot of parts provides.
use crate::search_index_view::ResultView;
/// Imports the characters that separate words in a name.
use crate::search_matcher::WORD_SEPARATORS;
/// Imports the title that a candidate shows,
/// borrowed from its path.
use crate::track_entries::title_of;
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
/// Import the standard library's threads.
/// What:
///     `std::thread` starts operating system threads.
/// Why:
///     A large tie is ordered on several of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;
/// Imports the number of threads a scan uses,
/// shared with the finding step.
use crate::search_index_query_scan::SCAN_THREADS;
/// Imports the size from which work is shared among threads,
/// shared with the finding step.
use crate::search_index_query::PARALLEL_SCAN_FROM;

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
    /// 2 later word.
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
/// or `None` when a term does not start a word.
/// Why:
///       Same answer as `match_tier`:
/// every term must occur at a word start;
/// the name equal to the terms joined by a space is tier 0,
/// a name that starts with the first term is tier 1,
/// any other match is tier 2.
/// It searches bytes in place,
/// so it does not allocate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fastTier = (norm: string, terms: string[], joined: string) => allStartAWord(norm, terms) ? tierOf(norm, terms, joined) : null;
/// ```
pub(crate) fn fast_tier(
    norm: &str,
    terms: &[String],
    joined: &str,
) -> Option<u8> {
    let bytes: &[u8] = norm.as_bytes();
    for term in terms {
        let mut from: usize = 0;
        let mut found: bool = false;
        while let Some(offset) = norm[from..].find(term.as_str()) {
            let start: usize = from + offset;
            let previous_is_separator: bool =
                start == 0 || WORD_SEPARATORS.contains(&char::from(bytes[start - 1]));
            if previous_is_separator {
                found = true;
                break;
            }
            from = start + norm[start..].chars().next().map_or(1, char::len_utf8);
        }
        if !found {
            return None;
        }
    }
    if norm == joined {
        return Some(0);
    }
    if matches!(terms.first(), Some(first) if norm.starts_with(first.as_str())) {
        return Some(1);
    }
    return Some(2);
}

/// What:
///      `struct Named<'a> { ranked, name, sort_path }`.
///  A candidate with the two texts that break a tie,
///  both borrowed from the index rather than copied.
///  `'a` names how long the borrowed texts live:
///      as long as the index is lent.
///  `#[derive(Clone, Copy)]` lets a value be duplicated by plain assignment.
/// Why:
///       Thousands of songs can share a tier and a length.
///  Ordering them must not make a copy of a name or a collation key for each,
///  because that cost seconds at a million songs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Named = { ranked: Ranked; name: string; sortPath: string };
/// ```
#[derive(Clone, Copy)]
struct Named<'a> {
    /// The candidate.
    ranked: Ranked,
    /// Displayed name.
    name: &'a str,
    /// Display path of a track,
    /// or name of a folder.
    sort_path: &'a str,
}

/// What:
///      `fn named(view: &impl ResultView, ranked: Ranked) -> Named<'_>`.
///  Looks up the texts of a candidate.
/// Why:
///       A track is named by the file name without its extension and sorts by its whole display path;
/// a folder is named and sorted by its own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function named(view: ResultView, ranked: Ranked): Named
/// ```
fn named<'view, V: ResultView + ?Sized>(
    view: &'view V,
    ranked: Ranked,
) -> Named<'view> {
    // A candidate without the folder bit is a track and reads its path from the view.
    if ranked.id & FOLDER_BIT == 0 {
        let path: &'view str = view.path(ranked.id as usize);
        return Named {
            ranked,
            name: title_of(path),
            sort_path: path,
        };
    }
    // A folder candidate strips the bit to find its table slot.
    let slot: u32 = ranked.id & !FOLDER_BIT;
    // The root-level slot, and a slot outside the table, have fixed names.
    let name: &'view str = if slot == ROOT_FOLDER_SLOT {
        UNFILED
    } else {
        // `match` reads the `Option`: a record that exists, or none.
        match view.folder(slot as usize) {
            Some(record) => record.name.as_str(),
            None => "",
        }
    };
    return Named {
        ranked,
        name,
        sort_path: name,
    };
}

/// What:
/// `tier_and_length` is the coarse rank of a candidate:
/// its tier,
/// then its normalized length.
/// Why:
/// the best candidates are selected by this key before the full order breaks the ties,
/// and a selection key is a function of the candidate alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tierAndLength = (candidate: Ranked): [number, number] => [candidate.tier, candidate.nlen];
/// ```
fn tier_and_length(candidate: &Ranked) -> (u8, u32) {
    return (candidate.tier, candidate.nlen);
}

/// What:
///      `fn full_order(collator, left, right) -> Ordering`.
///  The result order:
/// tier,
/// name length,
/// collation of the name,
/// display path,
/// folder before track,
/// then position.
///  `CollatorBorrowed` is ICU4X's collator,
///      lent to the function;
///  its `compare` orders two texts as their sort keys would,
///  but stops at the first difference and makes nothing.
/// Why:
///       It is the order the replaced matcher used,
/// so results stay identical.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fullOrder(collator: Intl.Collator, left: Named, right: Named): number
/// ```
fn full_order(
    collator: &CollatorBorrowed<'_>,
    left: &Named<'_>,
    right: &Named<'_>,
) -> Ordering {
    // A track has no folder bit; `false` sorts before `true`, so a folder comes first.
    let left_kind: bool = left.ranked.id & FOLDER_BIT == 0;
    let right_kind: bool = right.ranked.id & FOLDER_BIT == 0;
    let left_position: Option<u32> = left_kind.then_some(left.ranked.id);
    let right_position: Option<u32> = right_kind.then_some(right.ranked.id);
    let by_tier: Ordering = left.ranked.tier.cmp(&right.ranked.tier);
    if by_tier != Ordering::Equal {
        return by_tier;
    }
    let by_length: Ordering = left.ranked.nlen.cmp(&right.ranked.nlen);
    if by_length != Ordering::Equal {
        return by_length;
    }
    let by_name: Ordering = collator.compare(left.name, right.name);
    if by_name != Ordering::Equal {
        return by_name;
    }
    let by_path: Ordering = left.sort_path.cmp(right.sort_path);
    if by_path != Ordering::Equal {
        return by_path;
    }
    let by_kind: Ordering = left_kind.cmp(&right_kind);
    if by_kind != Ordering::Equal {
        return by_kind;
    }
    return left_position.cmp(&right_position);
}

/// What:
///      `fn first_of_tie(view, collator, candidates, cut, places) -> Vec<Named>`.
///  Among the candidates whose tier and length equal `cut`,
///  returns a list that holds the first `places` in result order (and fewer than as many again).
///  `&[Ranked]` is a borrowed slice of a list (not an owned `Vec`).
///  `places` must be at least one.
/// Why:
///       The list never grows past twice `places`:
///  when it fills,
///      the later half is dropped,
///  and the last one kept becomes a boundary that most later candidates fail with one comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstOfTie(view, collator, candidates: Ranked[], cut: [number, number], places: number): Named[]
/// ```
fn first_of_tie<'view, V: ResultView + ?Sized>(
    view: &'view V,
    collator: &CollatorBorrowed<'_>,
    candidates: &[Ranked],
    cut: (u8, u32),
    places: usize,
) -> Vec<Named<'view>> {
    // `with_capacity` reserves the room once; `saturating_mul` stops at the largest number instead of wrapping.
    let room: usize = places.saturating_mul(2);
    let mut kept: Vec<Named<'view>> = Vec::with_capacity(room.min(candidates.len()));
    // `None` until the list has filled once; then `Some` of the last candidate that can still be shown.
    let mut boundary: Option<Named<'view>> = None;
    for candidate in candidates {
        if tier_and_length(candidate) != cut {
            continue;
        }
        let entry: Named<'view> = named(view, *candidate);
        // `if let Some(last) = ... && ...` runs when there is a boundary and the entry is not before it.
        if let Some(last) = &boundary
            && full_order(collator, &entry, last) != Ordering::Less
        {
            continue;
        }
        kept.push(entry);
        if kept.len() == room {
            // `select_nth_unstable_by` moves the first `places` entries to the front without sorting them;
            // `|left, right|` is an arrow function.
            kept.select_nth_unstable_by(places - 1, |left, right| {
                return full_order(collator, left, right);
            });
            kept.truncate(places);
            boundary = Some(kept[places - 1]);
        }
    }
    return kept;
}

/// What:
///      `fn first_of_tie_on_threads(view, collator, candidates, cut, places) -> Vec<Named>`.
///  Runs `first_of_tie` on `SCAN_THREADS` slices of the candidates at once and joins the lists.
///  `Sync` says the view may be read from several threads.
/// Why:
///       Each slice's first `places` include every one of the whole list's first `places`,
///  so the joined list answers the same,
///      sooner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const firstOfTieOnWorkers = (...) => slices(candidates).flatMap((slice) => firstOfTie(view, collator, slice, cut, places));
/// ```
fn first_of_tie_on_threads<'view, V: ResultView + Sync + ?Sized>(
    view: &'view V,
    collator: &CollatorBorrowed<'_>,
    candidates: &[Ranked],
    cut: (u8, u32),
    places: usize,
) -> Vec<Named<'view>> {
    // `div_ceil` divides rounding up.
    let slice_len: usize = candidates.len().div_ceil(SCAN_THREADS);
    tracing::debug!(
        candidates = candidates.len(),
        slice_len,
        places,
        "ordering a large tie on several threads"
    );
    // `thread::scope` starts threads that may borrow, and waits for all of them before it returns.
    #[cfg_attr(
        dylint_lib = "monochromatic_lint_closure",
        expect(
            avoidable_closure,
            reason = "std::thread::scope takes only a callable bounded by the scope, and the scoped spawn takes only a callable that borrows the view, the collator and the slice; no named function can carry them and no loop can start the threads"
        )
    )]
    return thread::scope(|scope| {
        let mut workers: Vec<thread::ScopedJoinHandle<'_, Vec<Named<'view>>>> = Vec::new();
        for slice in candidates.chunks(slice_len) {
            // `move` gives the thread its own copy of the borrowed values.
            workers.push(
                scope.spawn(move || return first_of_tie(view, collator, slice, cut, places)),
            );
        }
        let mut all: Vec<Named<'view>> = Vec::new();
        for worker in workers {
            // `join` waits; `Err` means the thread panicked, and the panic goes on here.
            match worker.join() {
                Ok(part) => all.extend(part),
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        return all;
    });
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
