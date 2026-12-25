//! A list of tracks with everything about it that takes a pass over all of them,
//! made before the controller sees it
//!
//! What:
//!     `PreparedList` is a track list together with its display names,
//!     the window's page index of those names,
//!     its pages (which tracks each page holds),
//!     the number of leading folder names its display names drop,
//!     and whether it lies in the order of a folder walk.
//!     `Scope` is a set of list positions held as stretches ("tracks 20 to 1019") instead of one number per track.
//! Why:
//!     the controller's thread also fills the ring of one second from which the sound plays,
//!     so it must not go through the whole library.
//!     The thread that read a list from the disk prepares it and hands it over whole;
//!     the controller then answers "which page is this track on" and "where is this path" without a pass.

/// What:
///     `HashMap` is the standard library's key-to-value table (`Map` in TypeScript).
///     Its sibling `BTreeMap` keeps its keys sorted,
///     at a higher cost for each look-up.
/// Why:
///     a page is found by its key while the list is read,
///     and by its identity when a list replaces another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: new Map<string, number>()
/// ```
use std::collections::HashMap;
/// What:
///     `BTreeMap` is the standard library's table that keeps its keys sorted;
///     `HashMap` does not.
/// Why:
///     the pages come out in the order the window lists them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built in sorted map: new Map(entries.sort())
/// ```
use std::collections::BTreeMap;
/// What:
///     `Range<usize>` is the standard library's "from this number up to but not including that one",
///     written `a..b`.
/// Why:
///     a page of a list in walk order is one such stretch,
///     however many tracks it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Range = { start: number; end: number };
/// ```
use std::ops::Range;
/// What:
///     `Path` is a borrowed file path and `PathBuf` an owned one,
///     the pair of `&str` and `String`.
/// Why:
///     the list owns its paths,
///     and the functions that only read one borrow it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{Path, PathBuf};
/// What:
///     `Arc<T>` is a shared pointer that counts its owners,
///     safe to pass between threads.
///     Its sibling `Rc<T>` counts too but must stay on one thread.
/// Why:
///     the controller,
///     the window and the threads that walk read one list without copying it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::Arc;

/// The name of the one page of a list of opened songs,
/// shown in the header and as the page's label.
pub(crate) const OPENED_SONGS_PAGE_LABEL: &str = "Opened songs";

/// What:
///     the rule that names the page of one path,
///     from this package's path helpers.
/// Why:
///     the pages prepared here must be the pages the window shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PageKey, pageKeyOf, displayPrefixLen } from './relpath';
/// ```
use crate::relpath::{PageKey, display_names_below, display_prefix_len, page_key_of};
/// The window's pages of a list's display names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PageIndex } from './page_index';
/// ```
use crate::page_index::PageIndex;

/// Free `value` on a thread of its own,
/// so that the calling thread does not pay for a million frees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the garbage collector does this
/// ```
pub fn free_elsewhere<T: Send + 'static>(value: T) {
    // What: `T: Send + 'static` says the value may move to another thread and borrows nothing that could end first;
    //       `move || drop(value)` gives it to the new thread, which frees it. `let _detached` keeps no hold on the thread.
    // Why:  the controller does not wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // queueMicrotask(() => {}); // nothing to do with a garbage collector
    // ```
    let _detached = std::thread::spawn(move || drop(value));
}

/// How many of `runs` (each a stretch and the number of places before it) have at most `at` places before them.
/// `&[..]` borrows the array;
/// the search halves it,
/// so it costs a few steps.
fn runs_starting_by(runs: &[(Range<usize>, usize)], at: usize) -> usize {
    // What: `low` and `high` close in on the first stretch that begins after `at`.
    // Why:  the stretches are sorted by the places before them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return upperBound(runs, at);
    // ```
    let mut low: usize = 0;
    let mut high: usize = runs.len();
    while low < high {
        let middle: usize = low + (high - low) / 2;
        if runs[middle].1 <= at {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    return low;
}

/// How many of `starts` (sorted pairs of a first position and a page) begin at or before `position`.
fn pairs_starting_by(starts: &[(usize, usize)], position: usize) -> usize {
    // The same halving search, over the first positions.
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

/// Positions of a list,
/// as stretches in the order they are walked.
/// Copying one copies two pointers and a number (`#[derive(Clone)]` writes that copy method),
/// so it costs the same for a page of ten tracks and a list of a million.
#[derive(Clone, Debug, Default)]
pub(crate) struct Scope {
    /// Each stretch with the number of positions before it.
    /// `Arc<Vec<..>>` shares the growable array between copies of the scope.
    runs: Arc<Vec<(Range<usize>, usize)>>,
    /// How many positions the stretches hold together.
    len: usize,
}

/// Making and reading scopes.
impl Scope {
    /// The positions `0` to `len`,
    /// the whole of a list of that length.
    pub(crate) fn whole(len: usize) -> Scope {
        if len == 0 {
            // What: `Scope::default()` is the empty value `derive(Default)` wrote. Why: an empty list has no stretch.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return emptyScope();
            // ```
            return Scope::default();
        }
        // What: `Arc::new(vec![(0..len, 0)])` shares a one-element array holding the stretch and "nothing before it".
        // Why:  one stretch says every position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { runs: [[{ start: 0, end: len }, 0]], len };
        // ```
        return Scope { runs: Arc::new(vec![(0..len, 0)]), len };
    }

    /// The positions given one by one,
    /// in the order given;
    /// neighbours that follow each other join into one stretch.
    pub(crate) fn within(positions: impl IntoIterator<Item = usize>, count: usize) -> Scope {
        // What: `impl IntoIterator<Item = usize>` accepts anything a `for` loop can walk that yields numbers.
        // Why:  callers hand over a `Vec` or one position after another without building a second array.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // function scopeWithin(positions: Iterable<number>): Scope
        // ```
        let mut builder: Builder = Builder::default();
        for position in positions {
            // A position outside the list of `count` tracks is left out.
            if position < count {
                builder.push(position);
            }
        }
        return builder.finish();
    }

    /// How many positions the scope holds.
    pub(crate) fn len(&self) -> usize {
        return self.len;
    }

    /// Whether the scope holds nothing.
    pub(crate) fn is_empty(&self) -> bool {
        return self.len == 0;
    }

    /// The position at place `at` of the scope;
    /// `at` must be below `len`.
    pub(crate) fn at(&self, at: usize) -> usize {
        // What: `partition_point` is a binary search for the first element for which the test turns false;
        //       `|run| run.1 <= at` is an arrow function, and `.1` is the second part of the pair.
        // Why:  find the stretch that holds place `at`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = upperBound(runs, (run) => run[1] <= at);
        // ```
        let next: usize = runs_starting_by(&self.runs, at);
        // What: `&self.runs[next - 1]` borrows that stretch. Why: its start plus the distance into it is the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [range, before] = runs[next - 1];
        // ```
        let (range, before) = &self.runs[next - 1];
        return range.start + (at - before);
    }

    /// The first position,
    /// or `None` for an empty scope.
    pub(crate) fn first(&self) -> Option<usize> {
        // What: `Option<usize>` is "a number or nothing"; `.first()?` leaves with `None` when there is no stretch,
        //       and `Some(x)` wraps the number that is there.
        // Why:  an empty scope has no first track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return runs[0]?.[0].start ?? null;
        // ```
        let (range, _before) = self.runs.first()?;
        return Some(range.start);
    }

    /// The place of `position` in the scope,
    /// or `None` when the scope does not hold it.
    pub(crate) fn place_of(&self, position: usize) -> Option<usize> {
        // What: `self.runs.iter()` walks the stretches by reference. A list in walk order has one stretch for a page.
        // Why:  the number of stretches, not of tracks, is what this costs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [range, before] of runs) if (position >= range.start && position < range.end) return before + position - range.start;
        // ```
        for (range, before) in self.runs.iter() {
            // `contains(&position)` lends the number to the range's test.
            if range.contains(&position) {
                return Some(before + (position - range.start));
            }
        }
        return None;
    }

    /// Every position in order.
    #[cfg(test)]
    pub(crate) fn to_vec(&self) -> Vec<usize> {
        return (0..self.len).map(|at| return self.at(at)).collect();
    }

    /// Whether two scopes hold the same positions in the same order.
    pub(crate) fn same_as(&self, other: &Scope) -> bool {
        // What: `==` on two arrays compares them element by element. Why: equal stretches are equal scopes,
        //       because neighbours are always joined.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return deepEqual(this.runs, other.runs);
        // ```
        return self.runs == other.runs;
    }
}

/// Collects positions into stretches.
#[derive(Default)]
struct Builder {
    /// The stretches so far,
    /// each with the number of positions before it.
    runs: Vec<(Range<usize>, usize)>,
    /// How many positions they hold.
    len: usize,
}

/// Filling a builder.
impl Builder {
    /// Add one position after the ones already there.
    fn push(&mut self, position: usize) {
        // What: `if let Some(x) = ...` runs only when there is a last stretch; `last_mut` lends it for changing.
        // Why:  a position that follows on lengthens it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const last = runs.at(-1); if (last && last[0].end === position) { last[0].end += 1; len += 1; return; }
        // ```
        if let Some(last) = self.runs.last_mut()
            && last.0.end == position
        {
            last.0.end += 1;
            self.len += 1;
            return;
        }
        self.runs.push((position..position + 1, self.len));
        self.len += 1;
    }

    /// The finished scope.
    fn finish(self) -> Scope {
        return Scope { runs: Arc::new(self.runs), len: self.len };
    }
}

/// One page of a list.
#[derive(Clone, Debug)]
struct Page {
    /// The name that stays the same when the list is replaced:
    /// "folder:Albums",
    /// "root:A" or "root:#".
    identity: String,
    /// The tracks on the page.
    scope: Scope,
}

/// Everything about a list that took a pass over it.
#[derive(Clone, Debug, Default)]
pub(crate) struct ListIndex {
    /// The opened folder the pages and names are relative to.
    pub(crate) root: Option<PathBuf>,
    /// How many leading folder names every display name drops.
    pub(crate) prefix_len: usize,
    /// Whether every track sorts before the next in the order of the folder walk,
    /// so a binary search finds a path.
    pub(crate) walk_ordered: bool,
    /// Whether each track's shown path is its file name alone,
    /// as for a list of opened songs.
    pub(crate) names_are_file_names: bool,
    /// The pages in the order the window lists them.
    pages: Vec<Page>,
    /// The page with each identity.
    by_identity: HashMap<String, usize>,
    /// Where each stretch of each page starts,
    /// sorted,
    /// with that page.
    starts: Vec<(usize, usize)>,
    /// The display names and the window's pages of them,
    /// which the window,
    /// Search and the sweep share;
    /// `None` for a list prepared on the controller's thread,
    /// whose names are made by whoever reads them.
    pub(crate) shown: Option<Shown>,
}

/// What the window draws a list from,
/// each made once and shared.
#[derive(Clone, Debug)]
pub(crate) struct Shown {
    /// One display name for each track.
    pub(crate) names: Arc<Vec<String>>,
    /// The pages of those names.
    pub(crate) pages: Arc<PageIndex>,
}

/// Asking the index about pages.
impl ListIndex {
    /// The number of pages.
    pub(crate) fn page_count(&self) -> usize {
        return self.pages.len();
    }

    /// The page that holds the track at `position`;
    /// `None` when the list has no such track.
    pub(crate) fn page_of(&self, position: usize) -> Option<usize> {
        // What: `partition_point` finds the first stretch that starts after `position`; `checked_sub(1)?`
        //       steps back one and leaves with `None` when there is nothing before.
        // Why:  the stretch before it is the one that holds the position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = upperBound(starts, position) - 1; if (before < 0) return null;
        // ```
        let before: usize = pairs_starting_by(&self.starts, position).checked_sub(1)?;
        let page: usize = self.starts[before].1;
        // What: `.map(..)` is not used: `?` leaves with `None` when the page does not hold the position (past the end).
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
    pub(crate) fn scope_of(&self, page: usize) -> Scope {
        // What: `.get(page)` answers `None` outside the array; `match` takes the two cases apart.
        // Why:  a page that does not exist holds nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return pages[page]?.scope ?? emptyScope();
        // ```
        return match self.pages.get(page) {
            // `clone()` copies the two pointers of the scope.
            Some(found) => found.scope.clone(),
            None => Scope::default(),
        };
    }

    /// The identity of page number `page`.
    pub(crate) fn identity_of(&self, page: usize) -> Option<&str> {
        // `Some(&found.identity)` lends the page's name; nothing is copied.
        return match self.pages.get(page) {
            Some(found) => Some(&found.identity),
            None => None,
        };
    }

    /// The number of the page with this identity.
    pub(crate) fn page_with_identity(&self, identity: &str) -> Option<usize> {
        // `.copied()` turns "a borrowed number or nothing" into "a number or nothing".
        return self.by_identity.get(identity).copied();
    }
}

/// A track list and its index,
/// ready for the controller to take.
#[derive(Clone, Debug, Default)]
pub(crate) struct PreparedList {
    /// The tracks.
    pub(crate) tracks: Arc<Vec<PathBuf>>,
    /// What a pass over them found.
    pub(crate) index: ListIndex,
}

/// Counts where an index is freed,
/// so a test notices a list let go of on the controller's thread.
/// `Drop` is the method Rust runs when the last owner of a value lets go of it.
#[cfg(test)]
impl Drop for ListIndex {
    /// One count for each stretch,
    /// which there are more of in a larger library.
    fn drop(&mut self) {
        crate::walked::note(self.starts.len());
    }
}

/// Making a prepared list.
impl PreparedList {
    /// The list after a plan was applied to `listed`,
    /// prepared;
    /// `None` when the plan leaves the list as it is.
    /// It copies and passes over the list,
    /// so it belongs on the thread that made the plan.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static edited(listed: string[], root: string, plan: Plan): PreparedList | null
    /// ```
    pub(crate) fn edited(listed: &[PathBuf], root: &Path, plan: &crate::change_plan::Plan) -> Option<PreparedList> {
        if !plan.changes_the_list() {
            // `None` is "nothing".
            return None;
        }
        // What: `to_vec()` copies the borrowed list, which `apply_plan` then takes and edits; `Some(..)` wraps the result.
        // Why:  the controller still holds the old list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return prepare(applyPlan([...listed], root, plan), root);
        // ```
        let edited: Vec<PathBuf> = crate::change_plan::apply_plan(listed.to_vec(), root, plan);
        return Some(PreparedList::prepare(edited, Some(root)));
    }

    /// As `edited`,
    /// for the controller's thread:
    /// the names are left to whoever reads them.
    pub(crate) fn edited_unnamed(listed: &[PathBuf], root: &Path, plan: &crate::change_plan::Plan) -> Option<PreparedList> {
        if !plan.changes_the_list() {
            return None;
        }
        let edited: Vec<PathBuf> = crate::change_plan::apply_plan(listed.to_vec(), root, plan);
        return Some(PreparedList::prepare_unnamed(edited, Some(root)));
    }

    /// Prepare `tracks` with their display names and the window's pages of them,
    /// so that the window takes the list without going through it.
    /// Call it on the thread that made the list,
    /// never on the controller's:
    /// naming a million tracks takes long enough to be heard as a gap.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static prepare(tracks: string[], root?: string): PreparedList
    /// ```
    pub(crate) fn prepare(tracks: Vec<PathBuf>, root: Option<&Path>) -> PreparedList {
        let mut list: PreparedList = PreparedList::prepare_unnamed(tracks, root);
        let names: Vec<String> = display_names_below(&list.tracks, list.index.prefix_len);
        let pages: PageIndex = PageIndex::build(&names);
        list.index.shown = Some(Shown { names: Arc::new(names), pages: Arc::new(pages) });
        return list;
    }

    /// What:
    ///     `opened_songs` prepares a virtual folder:
    ///     the songs in the order named,
    ///     each shown by its file name,
    ///     all on one page.
    /// Why:
    ///     songs on different drives share no folder to walk,
    ///     so the list is itself the source and one page lets every playback mode walk all of it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static openedSongs(tracks: string[]): PreparedList
    /// ```
    pub(crate) fn opened_songs(tracks: Vec<PathBuf>) -> PreparedList {
        // `crate::walked::note` adds this pass to the running thread's count.
        crate::walked::note(tracks.len());
        let mut names: Vec<String> = Vec::with_capacity(tracks.len());
        for path in &tracks {
            names.push(crate::relpath::song_file_name(path));
        }
        let pages_index: PageIndex = PageIndex::one_page(OPENED_SONGS_PAGE_LABEL, names.len());
        let identity: String = format!("folder:{OPENED_SONGS_PAGE_LABEL}");
        let mut pages: Vec<Page> = Vec::new();
        let mut by_identity: HashMap<String, usize> = HashMap::new();
        let mut starts: Vec<(usize, usize)> = Vec::new();
        if !tracks.is_empty() {
            let scope: Scope = Scope::whole(tracks.len());
            for (range, _before) in scope.runs.iter() {
                starts.push((range.start, 0));
            }
            by_identity.insert(identity.clone(), 0);
            pages.push(Page { identity, scope });
        }
        let index: ListIndex = ListIndex {
            root: None,
            prefix_len: 0,
            walk_ordered: false,
            names_are_file_names: true,
            pages,
            by_identity,
            starts,
            shown: Some(Shown { names: Arc::new(names), pages: Arc::new(pages_index) }),
        };
        return PreparedList { tracks: Arc::new(tracks), index };
    }

    /// Go over `tracks` once and keep what the controller will ask about them,
    /// without the names the window draws.
    /// It costs a pass over all of the list;
    /// the controller's thread calls it only where no other thread has the list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static prepareUnnamed(tracks: string[], root?: string): PreparedList
    /// ```
    pub(crate) fn prepare_unnamed(tracks: Vec<PathBuf>, root: Option<&Path>) -> PreparedList {
        // What: `crate::walked::note` adds this pass to the running thread's count.
        // Why:  a test sees on which thread a pass happens.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // noteWalked(tracks.length);
        // ```
        crate::walked::note(tracks.len());
        let prefix_len: usize = display_prefix_len(&tracks, root);
        // What: `HashMap<PageKey<'_>, usize>` maps a page key, which borrows from a path (`'_` says it lives no
        //       longer than what it borrows from), to the page's number.
        // Why:  each track is put on its page in one look-up.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slots = new Map<string, number>();
        // ```
        let mut slots: HashMap<PageKey<'_>, usize> = HashMap::new();
        // Each page as (sort group, label, tracks).
        let mut found: Vec<(u8, String, Builder)> = Vec::new();
        for (position, path) in tracks.iter().enumerate() {
            let key: PageKey<'_> = page_key_of(path, prefix_len);
            let slot: usize = match slots.get(&key) {
                Some(slot) => *slot,
                None => {
                    // What: `match &key` looks at which kind of key it is without taking it; `to_string()` makes an owned label.
                    // Why:  the window lists folders first, then letters, then "#".
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const [group, label] = key.kind === 'folder' ? [0, key.name] : key.kind === 'letter' ? [1, key.letter] : [2, '#'];
                    // ```
                    let (group, label): (u8, String) = match &key {
                        PageKey::Folder(name) => (0, name.to_string()),
                        PageKey::Letter(letter) => (1, letter.to_string()),
                        PageKey::CatchAll => (2, "#".to_string()),
                    };
                    found.push((group, label, Builder::default()));
                    slots.insert(key, found.len() - 1);
                    found.len() - 1
                }
            };
            found[slot].2.push(position);
        }
        // What: `sort_by_cached_key` sorts by a value computed once per element: a triple compares part by part.
        // Why:  this is the order of the window's page list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // found.sort(byGroupThenUpperLabelThenLabel);
        // ```
        // A `BTreeMap` keeps its keys sorted, and a triple compares part by part.
        let mut ordered: BTreeMap<(u8, String, String), Builder> = BTreeMap::new();
        for (group, label, builder) in found {
            ordered.insert((group, label.to_uppercase(), label), builder);
        }
        let mut pages: Vec<Page> = Vec::with_capacity(ordered.len());
        let mut by_identity: HashMap<String, usize> = HashMap::with_capacity(ordered.len());
        let mut starts: Vec<(usize, usize)> = Vec::with_capacity(ordered.len());
        for ((group, _upper, label), builder) in ordered {
            let kind: &str = if group == 0 { "folder" } else { "root" };
            // What: `format!` is a template literal. Why: the identity says the kind and the label.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const identity = `${kind}:${label}`;
            // ```
            let identity: String = format!("{kind}:{label}");
            let scope: Scope = builder.finish();
            for (range, _before) in scope.runs.iter() {
                starts.push((range.start, pages.len()));
            }
            by_identity.insert(identity.clone(), pages.len());
            pages.push(Page { identity, scope });
        }
        starts.sort_unstable();
        let walk_ordered: bool = match root {
            // What: `windows(2)` walks every pair of neighbours and `all` asks that each passes.
            // Why:  only a list in walk order may be searched by halves.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // tracks.every((track, i) => i === 0 || walkCompare(root, tracks[i - 1], track) < 0)
            // ```
            Some(folder) => {
                let mut ordered_so_far: bool = true;
                for pair in tracks.windows(2) {
                    if crate::walk_order::walk_cmp(folder, &pair[0], &pair[1]) != std::cmp::Ordering::Less {
                        ordered_so_far = false;
                        break;
                    }
                }
                ordered_so_far
            }
            None => false,
        };
        let index: ListIndex = ListIndex {
            // `map(Path::to_path_buf)` copies the borrowed folder into an owned one.
            root: root.map(Path::to_path_buf),
            prefix_len,
            walk_ordered,
            names_are_file_names: false,
            pages,
            by_identity,
            starts,
            shown: None,
        };
        return PreparedList { tracks: Arc::new(tracks), index };
    }
}
