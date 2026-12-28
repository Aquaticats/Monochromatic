//! What:
//! The record of a search of the checkouts that named no workspace for some build folders,
//! with the build folders it left unnamed and the checkouts that stood then.
//! Why:
//! Every pass over the host build base walks every folder of every checkout for its manifests,
//! and on a quiet pass the answer is the same as the pass before.
//! Remembering what a search left unnamed lets the next pass skip every checkout folder
//! until a new unnamed build folder or a new checkout appears,
//! or the remembered answer grows old.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type RememberedSearch = { searchedAt: number; start: string; unnamed: Set<string>; checkouts: Set<string>; watch: [string, string][] }
//! export function read(state: string | undefined): RememberedSearch | undefined
//! export function save(state: string, remembered: RememberedSearch): void
//! ```

/// Import sets that keep their members sorted.
/// What:
///     `BTreeSet` is the TS `Set`,
///     walked in order of its values.
/// Why:
///     The record is written in one order whatever order the files system answers in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set()`
/// ```
use std::collections::BTreeSet;
/// Import paths.
/// What:
///     `&Path` is a borrowed path and `PathBuf` an owned one.
/// Why:
///     The record names folders and the checkouts they stood in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the staged write the other state records use.
/// What:
///     `save_staged` writes a file under another name,
///     syncs it and renames it into place.
/// Why:
///     A pass killed while writing leaves either the old record or the new one and never half of either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { saveStaged } from './lean_progress.ts';
/// ```
use crate::lean_progress::save_staged;
/// Import the bounded read and the path escaping of the state records.
/// What:
///     `read_unlinked_small_text` reads a regular file of this tool up to a bound and waits on nothing,
///     `escape` and `unescape` write a path as one field and read it back.
/// Why:
///     A damaged or cut record only means a new search,
///     and a path in the record may hold spaces or newlines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readUnlinkedSmallText } from './lean_text.ts';
/// import { escape, unescape } from './lean_units_memory.ts';
/// ```
use crate::lean_text::read_unlinked_small_text;
/// Import the metadata key of one directory.
/// What:
///     `dir_key` answers the device,
///     inode,
///     modification time and status-change time of a folder as one text.
/// Why:
///     A checkout directory whose key moved may hold a new worktree,
///     so the checkouts are listed again only then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dirKey } from './lean_units_listings.ts';
/// ```
use crate::lean_units_listings::dir_key;
/// Import the path escaping the state records share.
/// What:
///     `escape` writes a path as one field and `unescape` reads it back.
/// Why:
///     A path in the record may hold spaces or newlines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { escape, unescape } from './lean_units_memory.ts';
/// ```
use crate::lean_units_memory::{
    escape,
    unescape,
};

/// The name of the record under the state directory.
pub(super) const SEARCH_FILE_NAME: &str = "lean-folder-owner-search";
/// The first line of the record.
const SEARCH_HEADER: &str = "cargo-shadow lean folder owner search 1";
/// The most bytes of the record that are read:
/// four times the longest path of eight thousand bytes,
/// times a thousand rows of unnamed build folders and checkouts,
/// so a record of any ordinary account is read whole while a damaged or huge file is refused.
const SEARCH_READ_LIMIT: usize = 4 * 1024 * 1024;

/// How long a search that named nothing stays trusted before it is made again:
/// six hours.
/// Why:
/// A workspace can come back to its old place between two passes,
/// a branch switch or a re-added worktree puts its manifest back,
/// while an unnamed folder waits its day before the age rule removes it;
/// six hours makes the search run several times before that day ends.
pub(super) const RETRY_SECONDS: i64 = 6 * 3_600;

/// What:
/// `pub(super) struct RememberedSearch` is the answer of one search of the checkouts that left folders unnamed.
/// Why:
/// The next pass compares the unnamed folders and checkouts it meets with the ones remembered here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RememberedSearch = { searchedAt: number; start: string; unnamed: Set<string>; checkouts: Set<string>; watch: [string, string][] }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct RememberedSearch {
    /// The wall-clock second the search ran.
    pub(super) searched_at: i64,
    /// The folder the pass started from,
    /// which names the repository the checkouts belong to.
    pub(super) start: PathBuf,
    /// The build folders the search left without an owner.
    pub(super) unnamed: BTreeSet<PathBuf>,
    /// Every checkout that stood at the search.
    pub(super) checkouts: BTreeSet<PathBuf>,
    /// The directories that hold the list of checkouts,
    /// each with its metadata key at the search.
    pub(super) watch: Vec<(PathBuf, String)>,
}

/// What:
/// `pub(super) fn watch_keys(main: Option<&Path>) -> Vec<(PathBuf, String)>` is the metadata keys of the two directories
/// that hold every checkout list of the repository:
/// `.git/worktrees` and `.claude/worktrees` of the main checkout.
/// Why:
/// A new worktree adds an entry to one of them,
/// so comparing these keys detects a new checkout without opening any folder of the checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const watchKeys = (main?: string): [string, string][] => main === undefined ? [] : ['worktrees', 'claude/worktrees'].map((rel) => [join(main, rel), dirKey(join(main, rel))]);
/// ```
pub(super) fn watch_keys(main_checkout: Option<&Path>) -> Vec<(PathBuf, String)> {
    // `let Some(..) = .. else` takes the main checkout out, or returns an empty list.
    let Some(found_main) = main_checkout else {
        // `Vec::new()` is an empty growable list.
        return Vec::new();
    };
    // What: `vec!` builds a list of two borrowed paths.
    // Why: these are the two places a checkout of this repository is listed in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directories = [join(main, '.git/worktrees'), join(main, '.claude/worktrees')]
    // ```
    let directories: [PathBuf; 2] = [
        found_main.join(".git").join("worktrees"),
        found_main.join(".claude").join("worktrees"),
    ];
    // What: `Vec::new()` is an empty list that grows below.
    // Why: one row per watched directory.
    let mut keys: Vec<(PathBuf, String)> = Vec::new();
    for directory in directories {
        // `dir_key` stats the folder itself and opens nothing.
        let key: String = dir_key(&directory);
        keys.push((directory, key));
    }
    return keys;
}

/// What:
/// `pub(super) fn watch_holds(watch: &[(PathBuf, String)]) -> bool` says whether every watched directory kept its key.
/// Why:
/// When every key still matches,
/// no checkout was added since the remembered search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const watchHolds = (watch: [string, string][]): boolean => watch.every(([path, key]) => dirKey(path) === key);
/// ```
pub(super) fn watch_holds(watch: &[(PathBuf, String)]) -> bool {
    for (directory, held) in watch {
        if &dir_key(directory) != held {
            return false;
        }
    }
    return true;
}

/// What:
/// `pub(super) fn is_fresh(remembered: &RememberedSearch, now: i64) -> bool` says whether the remembered search is still young enough to trust.
/// Why:
/// A workspace can come back to its old place without a new checkout or a new unnamed folder,
/// so a remembered answer is made again after `RETRY_SECONDS`;
/// a clock put back also starts a new search rather than trusting a negative age.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isFresh = (remembered: RememberedSearch, now: number): boolean => now >= remembered.searchedAt && now - remembered.searchedAt < RETRY_SECONDS;
/// ```
pub(super) fn is_fresh(
    remembered: &RememberedSearch,
    now: i64,
) -> bool {
    if now < remembered.searched_at {
        return false;
    }
    return now.saturating_sub(remembered.searched_at) < RETRY_SECONDS;
}

/// What:
/// `pub(super) fn read(state: Option<&Path>) -> Option<RememberedSearch>` is the remembered search,
/// or nothing when there is none or it cannot be used.
/// Why:
/// A missing,
/// unreadable,
/// cut or malformed record means a new search and no error,
/// because an old search is only a saving of work and never a verdict about a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = (state?: string): RememberedSearch | undefined => { if (state === undefined) return undefined; try { const text = readSmall(join(state, SEARCH_FILE_NAME)); ... } catch { return undefined; } };
/// ```
pub(super) fn read(state: Option<&Path>) -> Option<RememberedSearch> {
    // `?` leaves with nothing for a state directory that is absent.
    let state_directory: &Path = state?;
    let path: PathBuf = state_directory.join(SEARCH_FILE_NAME);
    // `match` takes the text out of the read or answers nothing for any failure.
    let text: String = match read_unlinked_small_text(&path, SEARCH_READ_LIMIT) {
        Ok(found) => found,
        Err(_) => return None,
    };
    // A record cut short has no closing newline.
    let unfinished: &str = text.strip_suffix('\n')?;
    // What: `lines()` walks the lines of the text without the closing newline.
    // Why: each line has a tag and its fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = unfinished.split('\n')
    // ```
    let mut lines = unfinished.lines();
    if lines.next() != Some(SEARCH_HEADER) {
        return None;
    }
    // What: `None` is the empty case of `Option`; these hold the one timestamp and start line.
    // Why: a record missing either is not a search this version wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let searchedAt: number | undefined; let start: string | undefined
    // ```
    let mut searched_at: Option<i64> = None;
    let mut start: Option<PathBuf> = None;
    // What: `BTreeSet::new()` is an empty sorted set.
    // Why: duplicate rows collapse and the saved order stays fixed.
    let mut unnamed: BTreeSet<PathBuf> = BTreeSet::new();
    let mut checkouts: BTreeSet<PathBuf> = BTreeSet::new();
    let mut watch: Vec<(PathBuf, String)> = Vec::new();
    for line in lines {
        // What: `split(' ')` cuts a line at single spaces; `collect()` makes the parts a list.
        // Why: every field is escaped to have no space, so the split is exact.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parts = line.split(' ')
        // ```
        let parts: Vec<&str> = line.split(' ').collect();
        // `match` picks the row by its tag and the number of its fields.
        match parts.as_slice() {
            ["searched", value] if searched_at.is_none() => {
                searched_at = Some(value.parse().ok()?);
            }
            ["start", value] if start.is_none() => {
                start = Some(PathBuf::from(unescape(value)));
            }
            ["unnamed", value] => {
                unnamed.insert(PathBuf::from(unescape(value)));
            }
            ["checkout", value] => {
                checkouts.insert(PathBuf::from(unescape(value)));
            }
            ["watch", watched, key] => {
                watch.push((PathBuf::from(unescape(watched)), key.to_string()));
            }
            _ => return None,
        }
    }
    // What: `Some(..)` is the filled case of `Option`.
    // Why: a complete record has both the timestamp and the start folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { searchedAt: searchedAt!, start: start!, unnamed, checkouts, watch }
    // ```
    return Some(RememberedSearch {
        searched_at: searched_at?,
        start: start?,
        unnamed,
        checkouts,
        watch,
    });
}

/// What:
/// `pub(super) fn save(state: &Path, remembered: &RememberedSearch)` writes the record through the staged rename.
/// Why:
/// The caller writes it only when its content changed,
/// and a failure costs only a new search next pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const save = (state: string, remembered: RememberedSearch): void => saveStaged(state, SEARCH_FILE_NAME, textOf(remembered));
/// ```
pub(super) fn save(
    state: &Path,
    remembered: &RememberedSearch,
) {
    // `String::from(..)` makes an owned text from a literal.
    let mut lines: Vec<String> = vec![String::from(SEARCH_HEADER)];
    lines.push(format!("searched {}", remembered.searched_at));
    lines.push(format!(
        "start {}",
        escape(&remembered.start.to_string_lossy())
    ));
    for folder in &remembered.unnamed {
        lines.push(format!("unnamed {}", escape(&folder.to_string_lossy())));
    }
    for checkout in &remembered.checkouts {
        lines.push(format!("checkout {}", escape(&checkout.to_string_lossy())));
    }
    let mut watch: Vec<(PathBuf, String)> = remembered.watch.clone();
    watch.sort_by(by_directory);
    for (directory, key) in watch {
        lines.push(format!(
            "watch {} {key}",
            escape(&directory.to_string_lossy())
        ));
    }
    // `let _ =` drops the answer on purpose: a record that could not be written costs one search later.
    let _ = save_staged(state, SEARCH_FILE_NAME, &(lines.join("\n") + "\n"));
}

/// What:
/// `fn by_directory(left, right) -> Ordering` orders two watched folders by their path.
/// Why:
/// The saved rows stay in one order whatever order the list was read in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const byDirectory = (left: [string, string], right: [string, string]): number => left[0].localeCompare(right[0]);
/// ```
fn by_directory(
    left: &(PathBuf, String),
    right: &(PathBuf, String),
) -> std::cmp::Ordering {
    return left.0.cmp(&right.0);
}

/// What:
/// `fn all_remembered(unnamed, remembered) -> bool` says whether every unnamed folder was in the remembered search.
/// Why:
/// One new unnamed folder makes the remembered search stale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const allRemembered = (unnamed: Set<string>, remembered: Set<string>): boolean => [...unnamed].every((folder) => remembered.has(folder));
/// ```
fn all_remembered(
    unnamed: &BTreeSet<PathBuf>,
    remembered: &BTreeSet<PathBuf>,
) -> bool {
    for folder in unnamed {
        if !remembered.contains(folder) {
            return false;
        }
    }
    return true;
}

/// What:
/// `fn has_new_checkout(current, remembered) -> bool` says whether a checkout stands now that did not at the remembered search.
/// Why:
/// A new checkout can hold the workspace of a folder the remembered search left unnamed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hasNewCheckout = (current: Set<string>, remembered: Set<string>): boolean => [...current].some((checkout) => !remembered.has(checkout));
/// ```
fn has_new_checkout(
    current: &BTreeSet<PathBuf>,
    remembered: &BTreeSet<PathBuf>,
) -> bool {
    for checkout in current {
        if !remembered.contains(checkout) {
            return true;
        }
    }
    return false;
}

/// What:
/// `pub(super) fn search_or_remember(search, ledger_roots)` runs the checkout search when a remembered one does not cover
/// this pass,
/// and remembers what it left unnamed.
/// Why:
/// The decision and the saving sit together here so the file of the learning keeps room for its own code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function searchOrRemember(search: Search, ledgerRoots: string[]): void { ... }
/// ```
pub(super) fn search_or_remember(
    search: &mut super::Search<'_>,
    ledger_roots: &[PathBuf],
) {
    let request: &super::LearnRequest<'_> = search.request;
    let remembered: Option<RememberedSearch> = read(request.state);
    let unnamed: BTreeSet<PathBuf> = search.unnamed_folders();
    // What: `None` is the empty case of `Option`.
    // Why: a record of this pass is saved below only when its content changed.
    let mut changed: Option<RememberedSearch> = None;
    if !unnamed.is_empty() {
        let mut skip_search: bool = false;
        // `if let Some(..)` runs only when a remembered search was read.
        if let Some(memory) = remembered.as_ref()
            && is_fresh(memory, request.now)
            && all_remembered(&unnamed, &memory.unnamed)
        {
            // What: `watch_holds` checks the two directories that hold the checkout list with metadata only.
            // Why: an unchanged list and starting folder mean no new checkout can have appeared.
            if memory.start == request.start && watch_holds(&memory.watch) {
                skip_search = true;
                if memory.unnamed != unnamed {
                    let mut updated: RememberedSearch = memory.clone();
                    updated.unnamed = unnamed.clone();
                    changed = Some(updated);
                }
            } else {
                let checkouts: &mut super::Checkouts = search.checkouts_mut();
                let current: BTreeSet<PathBuf> = checkouts.all.clone();
                if !has_new_checkout(&current, &memory.checkouts) {
                    skip_search = true;
                    let mut updated: RememberedSearch = memory.clone();
                    updated.start = request.start.to_path_buf();
                    updated.unnamed = unnamed.clone();
                    updated.checkouts = current;
                    updated.watch = watch_keys(checkouts.main.as_deref());
                    if updated != *memory {
                        changed = Some(updated);
                    }
                }
            }
        }
        // `!` negates: only a folder that no remembered search covered starts one.
        if !skip_search {
            let completed: bool =
                super::the_workspaces_to_offer::offer_the_workspaces(search, ledger_roots);
            // What: `&&` runs the saving only when the search finished before the deadline.
            // Why: a search the deadline cut must not be remembered as one that found nothing.
            if completed && !request.deadline.passed() {
                let after: BTreeSet<PathBuf> = search.unnamed_folders();
                let checkouts: &mut super::Checkouts = search.checkouts_mut();
                let next: RememberedSearch = RememberedSearch {
                    searched_at: request.now,
                    start: request.start.to_path_buf(),
                    unnamed: after,
                    checkouts: checkouts.all.clone(),
                    watch: watch_keys(checkouts.main.as_deref()),
                };
                if remembered.as_ref() != Some(&next) {
                    changed = Some(next);
                }
            }
        }
    } else if let Some(memory) = remembered.as_ref()
        && !memory.unnamed.is_empty()
    {
        let mut updated: RememberedSearch = memory.clone();
        updated.unnamed.clear();
        changed = Some(updated);
    }
    // What: `if let` runs only when a record changed and the pass may write one.
    // Why: a dry run writes nothing and a quiet pass writes only when its remembered content moved.
    if !request.dry_run
        && !request.deadline.passed()
        && let Some(state) = request.state
        && let Some(updated) = changed
    {
        save(state, &updated);
    }
}
