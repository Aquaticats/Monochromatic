//! What:
//! Every workspace the pass can think of,
//! offered to the folders that have no owner yet:
//! the roots ledgers name,
//! the remembered workspaces,
//! and the places of the main checkout's manifests in every checkout.
//! Why:
//! It sits in its own file because the file above it has no code line left (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function offerTheWorkspaces(search: Search, ledgerRoots: string[]): void
//! ```

/// Import a set that keeps its members sorted.
/// What:
///     `BTreeSet` is the TS `Set`,
///     walked in order.
/// Why:
///     A checkout or a place named twice is looked at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set()`
/// ```
use std::collections::BTreeSet;
/// Import files and paths.
/// What:
///     `fs` lists folders,
///     `&Path` is a borrowed path and `PathBuf` an owned one.
/// Why:
///     Checkouts are walked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdirSync } from 'node:fs';
/// import { join } from 'node:path';
/// ```
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// Import the run's time limit.
/// What:
///     `Deadline` says whether the run's time is up.
/// Why:
///     The walk stops at it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Deadline } from '../lean_identity.ts';
/// ```
use crate::lean_identity::Deadline;
/// Import the search and what it was given from the file above.
/// What:
///     `Search` holds the folders looking for an owner,
///     `LearnRequest` what the learning was given.
/// Why:
///     Every workspace thought of here is offered to the search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { LearnRequest, Search } from '../lean_folder_owners.ts';
/// ```
use super::{
    LearnRequest,
    MANIFEST,
    Search,
};

/// The folders of a checkout that are never walked for manifests,
/// beside those whose names start with a dot:
/// they hold other people's packages and build output.
const NOT_WALKED: [&str; 2] = ["node_modules", "target"];

/// How many folders deep a checkout is walked.
/// The deepest manifest of this repository on 2026-12-24 sat 7 folders below the root
/// (`fd --type f '^Cargo.toml$' --exclude node_modules --exclude target`),
/// so twice that leaves room and still ends a walk of a tree that is nested without end.
const WALK_DEPTH: usize = 14;

/// What:
/// `pub(super) fn offer_the_workspaces(search, ledger_roots)` offers every workspace the pass can think of.
/// Why:
/// See the top of this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offerTheWorkspaces(search: Search, ledgerRoots: string[]): void
/// ```
pub(super) fn offer_the_workspaces(
    search: &mut Search<'_>,
    ledger_roots: &[PathBuf],
) {
    let request: &LearnRequest<'_> = search.request;
    for root in ledger_roots {
        search.offer(&root.join(MANIFEST));
    }
    // What: `read_remembered` is the list of workspaces written down before their folders went.
    // Why: it holds workspaces of other repositories.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of readRemembered(state).entries) offer(join(entry.workspace, 'Cargo.toml'))
    // ```
    for entry in crate::lean_remembered_workspaces::read_remembered(request.state).entries {
        search.offer(&entry.workspace.join(MANIFEST));
    }
    // What: `main_checkout` answers the main checkout of the repository holding `start`, or nothing.
    // Why: outside a repository there is nothing more to walk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const main = mainCheckout(start); if (main === undefined) return
    // ```
    let Some(main) = crate::lean_checkouts::main_checkout(request.start) else {
        return;
    };
    let places: BTreeSet<PathBuf> = manifest_folders(&main, request.deadline);
    // What: `parent()` answers the folder above a place, when there is one; a set keeps each once.
    // Why: a package new on a branch stands beside the packages there are.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parents = new Set(places.map(dirname))
    // ```
    let mut parents: BTreeSet<&Path> = BTreeSet::new();
    for place in &places {
        if let Some(parent) = place.parent() {
            parents.insert(parent);
        }
    }
    for checkout in checkouts_of(&main, request.start) {
        if request.deadline.passed() {
            return;
        }
        // What: `fs::canonicalize` follows the links of the checkout's own path; a checkout that is gone keeps the
        // path it was registered under.
        // Why: Cargo names a folder by the path with its links followed, and following them once for each checkout
        // costs nothing for each manifest: the places below were found without following any link.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let real: string; try { real = realpathSync(checkout) } catch { real = checkout }
        // ```
        let real: PathBuf = match fs::canonicalize(&checkout) {
            Ok(found) => found,
            Err(_) => checkout.clone(),
        };
        for place in &places {
            search.offer(&real.join(place).join(MANIFEST));
        }
        for parent in &parents {
            // What: `let .. else { continue }` goes to the next parent when this checkout has no such folder.
            // Why: a worktree may hold a part of the repository only.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const name of tryReaddir(join(checkout, parent)) ?? []) ...
            // ```
            let Ok(listing) = fs::read_dir(checkout.join(parent)) else {
                continue;
            };
            // `flatten()` skips the entries that could not be read.
            for entry in listing.flatten() {
                let place: PathBuf = parent.join(entry.file_name());
                if !places.contains(&place) {
                    search.offer(&real.join(place).join(MANIFEST));
                }
            }
        }
    }
}

/// What:
/// `fn checkouts_of(main: &Path, start: &Path) -> BTreeSet<PathBuf>` is every checkout whose folders may carry
/// a workspace's name:
/// the main one,
/// every registered worktree,
/// gone or not,
/// and every folder of `.claude/worktrees`.
/// Why:
/// A worktree removed by hand keeps its registration,
/// which still says the path it had;
/// a copy-on-write clone under `.claude/worktrees` is registered nowhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkoutsOf(main: string, start: string): Set<string>
/// ```
fn checkouts_of(
    main: &Path,
    start: &Path,
) -> BTreeSet<PathBuf> {
    let mut checkouts: BTreeSet<PathBuf> =
        crate::lean_checkouts::registered_checkouts(start).into_iter().collect();
    checkouts.insert(main.to_path_buf());
    if let Ok(listing) = fs::read_dir(main.join(".claude/worktrees")) {
        for entry in listing.flatten() {
            checkouts.insert(entry.path());
        }
    }
    return checkouts;
}

/// What:
/// `fn manifest_folders(checkout: &Path, deadline: &Deadline) -> BTreeSet<PathBuf>` walks a checkout and answers
/// the folders that hold a manifest,
/// each as the path below the checkout.
/// The walk keeps a list of folders still to open instead of calling itself,
/// follows no link,
/// and stops at its depth bound.
/// Why:
/// These are the places a workspace can be in every checkout of the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function manifestFolders(checkout: string, deadline: Deadline): Set<string>
/// ```
fn manifest_folders(
    checkout: &Path,
    deadline: &Deadline,
) -> BTreeSet<PathBuf> {
    let mut found: BTreeSet<PathBuf> = BTreeSet::new();
    // What: each item is a pair of a folder below the checkout and how deep it is; `PathBuf::new()` is the empty
    // path, the checkout itself; `vec![..]` makes a list.
    // Why: this list is the work still to do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const open: [string, number][] = [['', 0]]
    // ```
    let mut open: Vec<(PathBuf, usize)> = vec![(PathBuf::new(), 0)];
    // `while let Some(..) = open.pop()` takes the last item until none is left.
    while let Some((folder, depth)) = open.pop() {
        if deadline.passed() {
            break;
        }
        let Ok(listing) = fs::read_dir(checkout.join(&folder)) else {
            continue;
        };
        for entry in listing.flatten() {
            let name = entry.file_name();
            // What: `file_type()` says what the entry itself is, a link staying a link.
            // Why: a link is never followed, so the walk cannot go in circles.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const kind = lstatSync(entry)
            // ```
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_file() && name == MANIFEST {
                found.insert(folder.clone());
            }
            // `to_string_lossy()` reads the name as text; `starts_with('.')` is the TS `startsWith`.
            let text = name.to_string_lossy();
            if kind.is_dir()
                && depth < WALK_DEPTH
                && !text.starts_with('.')
                && !NOT_WALKED.contains(&text.as_ref())
            {
                open.push((folder.join(&name), depth + 1));
            }
        }
    }
    return found;
}
