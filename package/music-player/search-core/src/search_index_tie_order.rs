//! The order of candidates whose tier and title length are equal:
//! by collation of the name,
//! then by path,
//! then folder before track,
//! then position.
//!
//! What:
//! `first_of_tie` picks the first of a tie in that order without making anything for the songs it passes over.
//! Why:
//! thousands of songs can share a tier and a length,
//! and every one of them took part in the order with a collation key of its own before.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const firstOfTie = (tie: Named[], places: number) => tie.sort(fullOrder).slice(0, places);
//! ```

/// Imports the ordering type that candidates compare with.
use std::cmp::Ordering;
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
/// Import ICU4X's collator in its borrowed form.
/// What:
///     `CollatorBorrowed` is the collator of the `icu_collator` library,
/// lending its data.
/// Why:
///     Its `compare` orders two names without building a key for either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Intl.Collator
/// ```
use icu_collator::CollatorBorrowed;
/// Imports the bit,
/// slot and marker constants that classify a candidate.
use crate::search_index::{
    FOLDER_BIT,
    ROOT_FOLDER_SLOT,
    UNFILED,
};
/// Imports the number of threads a scan uses,
/// shared with the finding step.
use crate::search_index_query_scan::SCAN_THREADS;
/// Imports the ranked candidate that a name is looked up for.
use crate::search_index_rank::Ranked;
/// Imports the display path and folder lookup that a whole index or a snapshot of parts provides.
use crate::search_index_view::ResultView;
/// Imports the title that a candidate shows,
/// borrowed from its path.
use crate::track_entries::title_of;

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
pub(crate) struct Named<'a> {
    /// The candidate.
    pub(crate) ranked: Ranked,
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
pub(crate) fn named<'view, V: ResultView + ?Sized>(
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
pub(crate) fn tier_and_length(candidate: &Ranked) -> (u8, u32) {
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
pub(crate) fn full_order(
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
#[cfg_attr(
    dylint_lib = "monochromatic_lint_closure",
    expect(
        avoidable_closure,
        reason = "the standard sorting methods take only a comparison of two entries, so the collator can reach it only as a captured value"
    )
)]
pub(crate) fn first_of_tie<'view, V: ResultView + ?Sized>(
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
pub(crate) fn first_of_tie_on_threads<'view, V: ResultView + Sync + ?Sized>(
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
