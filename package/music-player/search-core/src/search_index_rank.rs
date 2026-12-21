//! Tier test and best-five-hundred selection for the shared Search index.
//!
//! What:
//! `fast_tier` gives the relevance tier of a normalized name without allocating,
//! and `select_best` keeps the best candidates in the result order,
//! computing collation keys only for candidates the integer keys cannot separate.
//! Why:
//! ranking runs on every keystroke over every member of a bucket.
//! Allocating a character list per name,
//! or a collation key per match,
//! was most of the old per-keystroke cost;
//! the integer keys (tier,
//! then UTF-16 length) decide almost every comparison,
//! so the string keys are needed for a few candidates only.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const best = (matches: Ranked[]) => matches.sort(byTierLengthKeyPathKindIndex).slice(0, SEARCH_RESULT_LIMIT);
//! ```

/// Imports the ordering type that ranked candidates compare with.
use std::cmp::Ordering;

/// Imports the collation key that breaks ties between equal candidates.
use crate::folder_rail::collation_key;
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
/// Imports the title that a candidate shows.
use crate::track_entries::track_title_for;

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
///      `fn name_and_sort_path(view: &impl ResultView, id: u32) -> (String, &str)`.
///  The displayed name of a candidate and the path it sorts by.
/// Why:
///       A track is named by the file name without its extension and sorts by its whole display path;
/// a folder is named and sorted by its own name.
fn name_and_sort_path<'view, V: ResultView + ?Sized>(
    view: &'view V,
    id: u32,
) -> (String, &'view str) {
    // A candidate without the folder bit is a track and reads its path from the view.
    if id & FOLDER_BIT == 0 {
        let path: &'view str = view.path(id as usize);
        return (track_title_for(path), path);
    }
    // A folder candidate strips the bit to find its table slot.
    let slot: u32 = id & !FOLDER_BIT;
    // The root-level slot always sorts by the root-level group's name.
    if slot == ROOT_FOLDER_SLOT {
        return (UNFILED.to_string(), UNFILED);
    }
    // A table folder sorts and displays by its record's name.
    return match view.folder(slot as usize) {
        Some(record) => (record.name.clone(), record.name.as_str()),
        None => (String::new(), ""),
    };
}

/// What:
///      `fn ordering_key(name: &str) -> String`.
///  The ICU4X root-order collation key of a displayed name.
/// Why:
///       Every name,
///      ASCII or not,
///      uses the same ICU4X root primary order;
/// a plain ASCII shortcut would bypass that order for ASCII names.
fn ordering_key(name: &str) -> String {
    // What:     `return collation_key(name);`. Delegates to the shared ICU4X root-order key,
    //           lending the name to the key function.
    // Why:      All names must sort by the same ICU4X root order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return collationKey(name);
    // ```
    return collation_key(name);
}

/// What:
///      `struct Keyed<'a> { ranked, key, sort_path }`.
///  A candidate with the string keys of the result order.
/// Why:
///       The string keys are built only for candidates that survive the integer keys.
struct Keyed<'a> {
    /// The candidate.
    ranked: Ranked,
    /// Collation key of the displayed name.
    key: String,
    /// Display path of a track,
    /// or name of a folder.
    sort_path: &'a str,
}

/// What:
///      `fn keyed<'a>(view: &'a impl ResultView, ranked: Ranked) -> Keyed<'a>`.
///  Adds the string keys to a candidate.
/// Why:
///       Ordering needs them,
/// and building them is deferred until it does.
fn keyed<'view, V: ResultView + ?Sized>(
    view: &'view V,
    ranked: Ranked,
) -> Keyed<'view> {
    // Read the candidate's displayed name and sort path from the view.
    let (name, sort_path) = name_and_sort_path(view, ranked.id);
    // Keep the collation key and borrowed sort path beside the ranked candidate.
    return Keyed {
        ranked,
        key: ordering_key(&name),
        sort_path,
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
///      `fn full_order(left: &Keyed<'_>, right: &Keyed<'_>) -> Ordering`.
///  The result order:
/// tier,
/// name length,
/// collation key,
/// display path,
/// folder before track,
/// then position.
/// Why:
///       It is the order the replaced matcher used,
/// so results stay identical.
fn full_order(
    left: &Keyed<'_>,
    right: &Keyed<'_>,
) -> Ordering {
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
    let by_key: Ordering = left.key.cmp(&right.key);
    if by_key != Ordering::Equal {
        return by_key;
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
///      `pub(crate) fn select_best<V: ResultView + ?Sized>(view: &V, matched: Vec<Ranked>, keep: usize) -> Vec<Ranked>`.
///  The best `keep` candidates in result order.
/// Why:
///       Partitioning by the integer keys finds the cut without string keys.
/// Candidates strictly better than the cut are all kept;
/// those equal to the cut are ordered by the string keys to fill the remaining places.
/// Only those
///  and the kept ones get string keys,
/// instead of every match.
/// The same selection runs for a whole index and for a snapshot of parts,
/// whose candidates carry library positions instead of part-local ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function selectBest(view: ResultView, matched: Ranked[], keep: number): Ranked[] { /* nth element by (tier, len), then tie-break */ }
/// ```
pub(crate) fn select_best<V: ResultView + ?Sized>(
    view: &V,
    mut matched: Vec<Ranked>,
    keep: usize,
) -> Vec<Ranked> {
    // Keeping zero candidates needs no work.
    if keep == 0 {
        return Vec::new();
    }
    // Select the candidates that fit the cut, building string keys only near it.
    let mut survivors: Vec<Keyed<'_>> = if matched.len() > keep {
        matched.select_nth_unstable_by_key(keep - 1, tier_and_length);
        let cut: (u8, u32) = (matched[keep - 1].tier, matched[keep - 1].nlen);
        let mut better: Vec<Keyed<'_>> = Vec::with_capacity(keep);
        let mut tied: Vec<Keyed<'_>> = Vec::new();
        for candidate in matched {
            let pair: (u8, u32) = (candidate.tier, candidate.nlen);
            if pair < cut {
                better.push(keyed(view, candidate));
            } else if pair == cut {
                tied.push(keyed(view, candidate));
            }
        }
        let places: usize = keep - better.len();
        tied.sort_by(full_order);
        tied.truncate(places);
        better.extend(tied);
        better
    } else {
        let mut converted: Vec<Keyed<'_>> = Vec::with_capacity(matched.len());
        for candidate in matched {
            converted.push(keyed(view, candidate));
        }
        converted
    };
    // Sort the survivors in the result order.
    survivors.sort_by(full_order);
    // Strip the string keys and hand back the ranked candidates.
    let mut best: Vec<Ranked> = Vec::with_capacity(survivors.len());
    for entry in survivors {
        best.push(entry.ranked);
    }
    return best;
}

/// What:
/// `compare_candidate_to_keyed` compares `candidate` with an already keyed candidate
/// without building the candidate's string key unless its tier and length tie.
/// Why:
/// dropping candidates below a kept boundary needs no key for the common case where tier or length decides first.
fn compare_candidate_to_keyed<V: ResultView + ?Sized>(
    view: &V,
    candidate: Ranked,
    boundary: &Keyed<'_>,
) -> Ordering {
    // Tier decides before any string key is built.
    let by_tier: Ordering = candidate.tier.cmp(&boundary.ranked.tier);
    if by_tier != Ordering::Equal {
        return by_tier;
    }
    // Length decides before any string key is built.
    let by_length: Ordering = candidate.nlen.cmp(&boundary.ranked.nlen);
    if by_length != Ordering::Equal {
        return by_length;
    }
    // Equal tier and length need the string keys for the full result order.
    let keyed_candidate: Keyed<'_> = keyed(view, candidate);
    return full_order(&keyed_candidate, boundary);
}

/// What:
/// `compare_ranked_full` compares two ranked candidates in the full result order,
/// building their string keys only when tier and length tie.
/// Why:
/// inserting a few new candidates into an already sorted kept list needs no keys for the candidates that
/// integer keys already separate.
fn compare_ranked_full<V: ResultView + ?Sized>(
    view: &V,
    left: Ranked,
    right: Ranked,
) -> Ordering {
    // Tier decides before any string key is built.
    let by_tier: Ordering = left.tier.cmp(&right.tier);
    if by_tier != Ordering::Equal {
        return by_tier;
    }
    // Length decides before any string key is built.
    let by_length: Ordering = left.nlen.cmp(&right.nlen);
    if by_length != Ordering::Equal {
        return by_length;
    }
    // Equal tier and length need the string keys for the full result order.
    let left_keyed: Keyed<'_> = keyed(view, left);
    let right_keyed: Keyed<'_> = keyed(view, right);
    return full_order(&left_keyed, &right_keyed);
}

/// What:
/// `select_merged_best` merges the old best list with new candidates,
/// dropping every new candidate below the old last kept one before making its key,
/// or returns `None` when the old list is full and no new candidate changes it.
/// Why:
/// an append usually adds no candidate better than the old 500th best,
/// so the old best list can be shared unchanged and only the match count changes;
/// when a new candidate does beat it,
/// only candidates before the old last are selected again.
///
pub(crate) fn select_merged_best<V: ResultView + ?Sized>(
    view: &V,
    old_best: &[Ranked],
    new_candidates: Vec<Ranked>,
    keep: usize,
) -> Option<Vec<Ranked>> {
    // A full old list can keep its list when no new candidate beats its last kept one.
    if old_best.len() == keep && keep > 0 {
        let old_last: &Ranked = old_best.last().expect("a full kept list has a last entry");
        let boundary: Keyed<'_> = keyed(view, *old_last);
        let mut survivors: Vec<Ranked> = Vec::new();
        for candidate in new_candidates {
            // Drop a candidate below the old last kept one before making its string key.
            if compare_candidate_to_keyed(view, candidate, &boundary) == Ordering::Less {
                survivors.push(candidate);
            }
        }
        if survivors.is_empty() {
            return None;
        }
        // Sort only the survivors in result order before merging them into the old list.
        let survivor_count: usize = survivors.len();
        let survivors_sorted: Vec<Ranked> = select_best(view, survivors, survivor_count);
        // A few survivors are cheaper to insert than to rekey and sort the old list again.
        let compare_steps: usize = usize::BITS as usize - keep.leading_zeros() as usize;
        if survivor_count.saturating_mul(compare_steps * 2) <= keep {
            // Insert each surviving candidate into the already sorted old list without keying the old list again.
            let mut merged: Vec<Ranked> = old_best.to_vec();
            let mut lower_bound: usize = 0;
            for survivor in survivors_sorted {
                // Binary search the insertion place in the sorted kept list.
                let mut low: usize = lower_bound;
                let mut high: usize = merged.len();
                while low < high {
                    let middle: usize = low + (high - low) / 2;
                    if compare_ranked_full(view, survivor, merged[middle]) == Ordering::Less {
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
