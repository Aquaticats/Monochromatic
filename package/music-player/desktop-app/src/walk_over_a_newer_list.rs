//! A finished walk compared with a list that changed while the folder was walked
//!
//! What:
//!     `over_a_newer_list` takes what a walk found,
//!     the list it was compared with,
//!     and the list as it is now,
//!     and answers the same record compared with the list as it is now.
//! Why:
//!     throwing the walk away and walking again would never end while the list keeps changing on a large folder
//!     of a slow drive.
//!     The comparison passes over every list,
//!     so it runs on a thread of its own and never on the controller's.

/// What:
///     `HashSet` is the standard library's set (`Set` in TypeScript);
///     its sibling `BTreeSet` keeps its members sorted,
///     at a higher cost for each look-up.
/// Why:
///     "was this path in that list" is asked once for every track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: new Set<string>()
/// ```
use std::collections::HashSet;
/// What:
///     `Path` is a borrowed file path and `PathBuf` an owned one,
///     the pair of `&str` and `String`.
/// Why:
///     the sets borrow paths from the lists,
///     and the new list owns its own.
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
///     `Arc<T>` is a shared pointer that counts its owners and may cross threads;
///     its sibling `Rc<T>` must stay on one thread.
/// Why:
///     the controller lends its list to the comparing thread without copying it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::Arc;

/// What:
///     `Relisted` is what a walk found,
///     compared with one list.
/// Why:
///     it is both what comes in and what goes out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Relisted } from './folder_question';
/// ```
use crate::folder_question::Relisted;
/// What:
///     `PreparedList` is a list with its pages.
/// Why:
///     the controller takes the new list whole,
///     without a pass of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreparedList } from './prepared_track_list';
/// ```
use crate::prepared_track_list::PreparedList;

/// What:
///     `over_a_newer_list` takes the walk's answer by value (the caller gives it up),
///     the newer list,
///     and the folder.
///     The result holds what the walk found,
///     plus every track the newer list has that the compared one lacked,
///     minus every track the compared one had that the newer one lacks.
///     Its `base` is the newer list,
///     its `list` is `None` when nothing differs from that,
///     and its `removed` names the tracks to forget.
/// Why:
///     what was added or removed since the walk began is newer than what the walk saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function overANewerList(relisted: Relisted, current: string[], root: string): Relisted
/// ```
pub(crate) fn over_a_newer_list(
    relisted: Relisted,
    current: Arc<Vec<PathBuf>>,
    root: &Path,
) -> Relisted {
    // What:     `let Relisted { base, list, .. } = relisted` takes two parts out; `..` leaves the third behind.
    // Why:      the walk's own removals were counted against the older list and are counted again here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { base, list } = relisted;
    // ```
    let Relisted {
        base,
        list,
        ..
    } = relisted;
    // What:     `match` takes the two cases of an optional value apart; `&` lends the list without copying it.
    // Why:      a walk with no new list found exactly the list it was compared with.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const walked: string[] = list ? list.tracks : base;
    // ```
    let walked: &[PathBuf] = match &list {
        Some(found) => &found.tracks,
        None => &base,
    };
    // `crate::walked::note` counts this pass, so a test sees on which thread it happens.
    crate::walked::note(base.len() + current.len() + walked.len());
    // What:     `.iter().map(PathBuf::as_path).collect()` walks a list, borrows each entry as a path,
    //           and gathers the borrows into the annotated set.
    // Why:      each set answers "is this path in that list" at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = new Set(base), now = new Set(current), found = new Set(walked);
    // ```
    let before: HashSet<&Path> = base.iter().map(PathBuf::as_path).collect();
    let now: HashSet<&Path> = current.iter().map(PathBuf::as_path).collect();
    let found: HashSet<&Path> = walked.iter().map(PathBuf::as_path).collect();
    // The tracks that arrived since the walk began and that the walk did not see.
    let mut added: Vec<PathBuf> = Vec::new();
    for path in current.iter() {
        if !before.contains(path.as_path()) && !found.contains(path.as_path()) {
            // `clone()` copies the path, because the newer list keeps its own.
            added.push(path.clone());
        }
    }
    // The tracks that left since the walk began.
    let mut removed: Vec<PathBuf> = Vec::new();
    for path in base.iter() {
        if !now.contains(path.as_path()) {
            removed.push(path.clone());
        }
    }
    // What:     each stretch `a..b` names neighbouring places of `walked` that hold tracks which left.
    // Why:      `apply_plan` takes removals as stretches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stretches = stretchesWhere(walked, (path) => before.has(path) && !now.has(path));
    // ```
    let mut stretches: Vec<std::ops::Range<usize>> = Vec::new();
    for (at, path) in walked.iter().enumerate() {
        if before.contains(path.as_path()) && !now.contains(path.as_path()) {
            match stretches.last_mut() {
                Some(last) if last.end == at => last.end = at + 1,
                _ => stretches.push(at..at + 1),
            }
        }
    }
    // `&mut added` lends the list to be sorted in place; `apply_plan` wants arrivals in walk order.
    crate::walk_order::sort_in_walk_order(root, &mut added);
    let plan: crate::change_plan::Plan = crate::change_plan::Plan {
        removed: stretches,
        added,
        touched: Vec::new(),
    };
    // `to_vec()` copies the borrowed list, which `apply_plan` takes and edits.
    let merged: Vec<PathBuf> = crate::change_plan::apply_plan(walked.to_vec(), root, &plan);
    if merged == *current {
        // What:     `drop(..)` lets go of the sets now, because they borrow the lists that are moved out next.
        // Why:      `current` is handed back as the compared list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { base: current, list: null, removed };
        // ```
        drop((before, now, found));
        return Relisted {
            base: current,
            list: None,
            removed,
        };
    }
    let kept: HashSet<&Path> = merged.iter().map(PathBuf::as_path).collect();
    for path in current.iter() {
        if !kept.contains(path.as_path()) {
            removed.push(path.clone());
        }
    }
    drop((before, now, found, kept));
    let prepared: PreparedList = PreparedList::prepare(merged, Some(root));
    return Relisted {
        base: current,
        list: Some(prepared),
        removed,
    };
}

/// What:
///     `#[cfg(test)] mod tests;` with `#[path]` builds the sibling file in test builds only.
/// Why:
///     the comparison's rules are tested beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // walk_over_a_newer_list.test.ts
/// ```
#[cfg(test)]
#[path = "walk_over_a_newer_list_tests.rs"]
mod tests;
