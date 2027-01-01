//! A list of tracks with everything about it that takes a pass over all of them,
//! made before the controller sees it
//!
//! What:
//!     `PreparedList` is a track list together with its display names,
//!     the window's page index of those names,
//!     its pages (which tracks each page holds),
//!     the number of leading folder names its display names drop,
//!     and whether it lies in the order of a folder walk.
//!     `Pages` holds the shared page table of list positions,
//!     whose `Scope` stretches and page identity lookup live in the shared `play-queue` crate.
//! Why:
//!     the controller's thread also fills the ring of one second from which the sound plays,
//!     so it must not go through the whole library.
//!     The thread that read a list from the disk prepares it and hands it over whole;
//!     the controller then answers "which page is this track on" and "where is this path" without a pass.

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
use std::path::{
    Path,
    PathBuf,
};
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

/// Import the shared page,
/// page table and scope types the prepared list builds.
/// What:
/// `Page`,
/// `Pages`,
/// `Scope` and `ScopeBuilder` come from the shared play-queue crate.
/// Why:
/// the desktop and Android queues read one page representation and one identity rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Page, Pages, Scope, ScopeBuilder } from 'play-queue';
/// ```
use play_queue::{
    Page,
    Pages,
    Scope,
    ScopeBuilder,
};

/// The window's pages of a list's display names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PageIndex } from './page_index';
/// ```
use crate::page_index::PageIndex;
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
use crate::relpath::{
    PageKey,
    display_names_below,
    display_prefix_len,
    page_key_of,
};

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
    /// The shared page table of the list.
    pub(crate) pages: Pages,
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
        crate::walked::note(self.pages.stretch_count());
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
    pub(crate) fn edited(
        listed: &[PathBuf],
        root: &Path,
        plan: &crate::change_plan::Plan,
    ) -> Option<PreparedList> {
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
    pub(crate) fn edited_unnamed(
        listed: &[PathBuf],
        root: &Path,
        plan: &crate::change_plan::Plan,
    ) -> Option<PreparedList> {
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
    pub(crate) fn prepare(
        tracks: Vec<PathBuf>,
        root: Option<&Path>,
    ) -> PreparedList {
        let mut list: PreparedList = PreparedList::prepare_unnamed(tracks, root);
        let names: Vec<String> = display_names_below(&list.tracks, list.index.prefix_len);
        let pages: PageIndex = PageIndex::build(&names);
        list.index.shown = Some(Shown {
            names: Arc::new(names),
            pages: Arc::new(pages),
        });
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
        let mut page_list: Vec<Page> = Vec::new();
        if !tracks.is_empty() {
            let scope: Scope = Scope::whole(tracks.len());
            page_list.push(Page {
                identity,
                scope,
            });
        }
        let index: ListIndex = ListIndex {
            root: None,
            prefix_len: 0,
            walk_ordered: false,
            names_are_file_names: true,
            pages: Pages::new(tracks.len(), page_list),
            shown: Some(Shown {
                names: Arc::new(names),
                pages: Arc::new(pages_index),
            }),
        };
        return PreparedList {
            tracks: Arc::new(tracks),
            index,
        };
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
    pub(crate) fn prepare_unnamed(
        tracks: Vec<PathBuf>,
        root: Option<&Path>,
    ) -> PreparedList {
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
        let mut found: Vec<(u8, String, ScopeBuilder)> = Vec::new();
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
                    found.push((group, label, ScopeBuilder::default()));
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
        let mut ordered: BTreeMap<(u8, String, String), ScopeBuilder> = BTreeMap::new();
        for (group, label, builder) in found {
            ordered.insert((group, label.to_uppercase(), label), builder);
        }
        let mut page_list: Vec<Page> = Vec::with_capacity(ordered.len());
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
            page_list.push(Page {
                identity,
                scope,
            });
        }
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
                    if crate::walk_order::walk_cmp(folder, &pair[0], &pair[1])
                        != std::cmp::Ordering::Less
                    {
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
            pages: Pages::new(tracks.len(), page_list),
            shown: None,
        };
        return PreparedList {
            tracks: Arc::new(tracks),
            index,
        };
    }
}
