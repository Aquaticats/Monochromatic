//! The pages of a track list:
//! which tracks each page holds,
//! its stable identity and the lookup from a track position to its page.
//!
//! What:
//! `Page` holds one page's identity and its positions as a `Scope`,
//! and `Pages` holds every page of one list with a sorted start table for finding a page without a pass over the tracks.
//! Why:
//! the desktop and Android queues both confine In order and Shuffle the folder to the displayed page,
//! remember that page by identity across a replaced list and ask which page a track is on;
//! storing positions as stretches keeps a page of a million songs small.

/// What:
///     `HashMap` is the standard library's key-to-value table (`Map` in TypeScript).
///     Its sibling `BTreeMap` keeps its keys sorted,
///     at a higher cost for each look-up.
/// Why:
///     a page is found by its identity while a list is replaced,
///     which is a look-up and not an ordered walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: new Map<string, number>()
/// ```
use std::collections::HashMap;

/// Import the stretch type a page's positions are held in.
/// What:
///     `Scope` stores a set of load-order track positions as stretches of neighbouring positions.
/// Why:
///     a page of a million songs in walk order then occupies one stretch instead of a million numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Scope } from "./scope";
/// ```
use crate::scope::Scope;

/// What:
/// `identity_and_page` gives one page's identity and its number.
/// Why:
/// building the identity map from `.map(identity_and_page).collect()` has no closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identityAndPage = ([page, number]) => [page.identity, number];
/// ```
fn identity_and_page(pair: (usize, &Page)) -> (String, usize) {
    return (pair.1.identity.clone(), pair.0);
}

/// What:
/// `stretch_start_and_page` keeps a stretch start and its page pair.
/// Why:
/// zip gives the place to the named function,
/// so no closure captures the page number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stretchStartAndPage = (pair) => pair;
/// ```
fn stretch_start_and_page(pair: (usize, usize)) -> (usize, usize) {
    return pair;
}

/// What:
/// `stretches_of_page` gives the start-and-page pairs of one page.
/// Why:
/// flattening pages needs an iterator per page and no closure over the page number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stretchesOfPage = ([page, number]) => page.scope.stretchStarts().map((start) => [start, number]);
/// ```
fn stretches_of_page(pair: (usize, &Page)) -> std::vec::IntoIter<(usize, usize)> {
    let page_number: usize = pair.0;
    let starts: Vec<(usize, usize)> = pair
        .1
        .scope
        .stretch_starts()
        .into_iter()
        .zip(std::iter::repeat(page_number))
        .map(stretch_start_and_page)
        .collect();
    return starts.into_iter();
}

/// How many of `starts` (sorted pairs of a first position and a page) begin at or before `position`.
fn pairs_starting_by(
    starts: &[(usize, usize)],
    position: usize,
) -> usize {
    // What: the halving search finds the first pair whose start is past `position`.
    // Why:  the pair before it is the stretch that may hold the position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return upperBound(starts, position);
    // ```
    let mut low: usize = 0;
    let mut high: usize = starts.len();
    while low < high {
        let middle: usize = low + (high - low) / 2;
        if starts[middle].0 <= position {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    return low;
}

/// One page of a list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// The name that stays the same when the list is replaced:
    /// "folder:Albums",
    /// "root:A" or "root:#".
    pub identity: String,
    /// The tracks on the page.
    pub scope: Scope,
}

/// All pages of one list in page order,
/// with a position-to-page lookup.
#[derive(Clone, Debug, Default)]
pub struct Pages {
    /// How many tracks the list holds.
    count: usize,
    /// The pages in window order.
    pages: Vec<Page>,
    /// The page with each identity.
    by_identity: HashMap<String, usize>,
    /// Where each stretch of each page starts,
    /// sorted,
    /// with that page.
    starts: Vec<(usize, usize)>,
}

/// Making and asking the pages.
impl Pages {
    /// The pages of a list of `count` tracks,
    /// each page giving its identity and its tracks as a `Scope`.
    pub fn new(
        count: usize,
        pages: Vec<Page>,
    ) -> Pages {
        // What: `HashMap::with_capacity(pages.len())` allocates room for one entry per page.
        // Why:  the identity lookup is filled once while the list is prepared.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const byIdentity = new Map<string, number>();
        // ```
        let by_identity: HashMap<String, usize> =
            pages.iter().enumerate().map(identity_and_page).collect();
        // What: flatten every page's stretches into start-and-page pairs, then sort them.
        // Why:  the halving search needs them sorted, and equal starts do not occur between a list's pages.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const starts = pages.flatMap((page, number) => page.scope.stretchStarts().map((start) => [start, number])).sort();
        // ```
        let mut starts: Vec<(usize, usize)> = pages
            .iter()
            .enumerate()
            .flat_map(stretches_of_page)
            .collect();
        starts.sort_unstable();
        return Pages {
            count,
            pages,
            by_identity,
            starts,
        };
    }

    /// How many tracks the list holds.
    pub fn count(&self) -> usize {
        return self.count;
    }

    /// The number of pages.
    pub fn page_count(&self) -> usize {
        return self.pages.len();
    }

    /// The page that holds the track at `position`;
    /// `None` when the list has no such track.
    pub fn page_of(
        &self,
        position: usize,
    ) -> Option<usize> {
        // What: `pairs_starting_by` finds the first start after `position`; `checked_sub(1)?` steps back one
        //       and leaves with `None` when there is nothing before.
        // Why:  the stretch before it is the one that may hold the position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = upperBound(starts, position) - 1; if (before < 0) return null;
        // ```
        let before: usize = pairs_starting_by(&self.starts, position).checked_sub(1)?;
        let page: usize = self.starts[before].1;
        // What: `?` leaves with `None` when the page does not hold the position (past the end).
        // Why:  a position beyond the list has no page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (pages[page].scope.placeOf(position) === null) return null;
        // ```
        self.pages[page].scope.place_of(position)?;
        return Some(page);
    }

    /// The tracks of page number `page`.
    pub fn scope_of(
        &self,
        page: usize,
    ) -> Scope {
        // What: `.get(page)` answers `None` outside the array; `match` takes the two cases apart.
        // Why:  a page that does not exist holds nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return pages[page]?.scope ?? emptyScope();
        // ```
        return match self.pages.get(page) {
            Some(found) => found.scope.clone(),
            None => Scope::default(),
        };
    }

    /// The scope around `position`:
    /// the page holding it,
    /// or the whole list when no page holds it.
    pub fn scope_for_position(
        &self,
        position: usize,
    ) -> Scope {
        // What: match the page holding `position`, falling back to one stretch of the whole list.
        // Why:  a page-based mode still has a playable scope for a track no page names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const page = this.pageOf(position); return page === null ? Scope.whole(this.count) : this.scopeOf(page);
        // ```
        return match self.page_of(position) {
            Some(page) => self.scope_of(page),
            None => Scope::whole(self.count),
        };
    }

    /// The identity of page number `page`.
    pub fn identity_of(
        &self,
        page: usize,
    ) -> Option<&str> {
        // What: `Some(&found.identity)` lends the page's name; nothing is copied.
        // Why:  the queue keeps the displayed page's identity across a replaced list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return pages[page]?.identity ?? null;
        // ```
        return match self.pages.get(page) {
            Some(found) => Some(found.identity.as_str()),
            None => None,
        };
    }

    /// The number of the page with this identity.
    pub fn page_with_identity(
        &self,
        identity: &str,
    ) -> Option<usize> {
        // What: `.copied()` turns "a borrowed number or nothing" into "a number or nothing".
        // Why:  the map stores the page number by value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return byIdentity.get(identity) ?? null;
        // ```
        return self.by_identity.get(identity).copied();
    }

    /// How many stretches the pages hold,
    /// for the desktop's thread-counting test that notes a freed index.
    pub fn stretch_count(&self) -> usize {
        return self.starts.len();
    }
}

/// What:
///     `#[cfg(test)] #[path = "pages_tests.rs"] mod tests;` declares the test-only sibling module.
/// Why:
///     the page lookup and the identity lookup are checked beside the type without enlarging this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // pages.unit.test.ts
/// ```
#[cfg(test)]
#[path = "pages_tests.rs"]
mod tests;
