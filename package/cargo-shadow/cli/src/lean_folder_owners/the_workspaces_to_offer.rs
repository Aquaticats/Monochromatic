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

/// Where a repository of this project keeps its worktrees and copy-on-write clones.
const WORKTREES_FOLDER: &str = ".claude/worktrees";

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
/// `pub(super) fn offer_the_workspaces(search, ledger_roots) -> bool` offers every workspace the pass can think of,
/// and answers whether it finished before the deadline.
/// Why:
/// See the top of this file.
/// A search the deadline cut must not be remembered as one that found nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offerTheWorkspaces(search: Search, ledgerRoots: string[]): boolean
/// ```
pub(super) fn offer_the_workspaces(
    search: &mut Search<'_>,
    ledger_roots: &[PathBuf],
) -> bool {
    let request: &LearnRequest<'_> = search.request;
    for root in ledger_roots {
        offer_root(search, root);
    }
    // What: `read_remembered` is the list of workspaces written down before their folders went.
    // Why: it holds workspaces of other repositories.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of readRemembered(state).entries) offer(join(entry.workspace, 'Cargo.toml'))
    // ```
    for entry in crate::lean_remembered_workspaces::read_remembered(request.state).entries {
        offer_root(search, &entry.workspace);
    }
    // What: `let Some(..) = .. else` takes the main checkout out, or returns. `.clone()` copies it, so the search
    // can be changed while it is in use.
    // Why: outside a repository there is nothing more to walk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const main = search.checkouts.main; if (main === undefined) return
    // ```
    let checkouts_list: &Checkouts = search.checkouts_mut();
    let Some(main) = checkouts_list.main.clone() else {
        return !request.deadline.passed();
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
    let checkouts: BTreeSet<PathBuf> = search.checkouts_mut().all.clone();
    for checkout in &checkouts {
        if request.deadline.passed() {
            return false;
        }
        for place in &places {
            search.offer(&checkout.join(place).join(MANIFEST), Some(checkout));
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
                    search.offer(&checkout.join(place).join(MANIFEST), Some(checkout));
                }
            }
        }
    }
    return !request.deadline.passed();
}

/// What:
/// `fn offer_root(search, root)` offers a workspace known by its root,
/// with the checkout that holds that root.
/// Why:
/// Ledgers and the remembered list name a root and no manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offerRoot(search: Search, root: string): void
/// ```
fn offer_root(
    search: &mut Search<'_>,
    root: &Path,
) {
    let checkout: Option<PathBuf> = search.checkouts_mut().holding(root);
    // `as_deref()` lends the path inside the `Option`.
    search.offer(&root.join(MANIFEST), checkout.as_deref());
}

/// What:
/// `pub(super) struct Checkouts` is every checkout of the repository the run started in,
/// each path with its links followed when it is there:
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
/// type Checkouts = { main?: string; all: Set<string> }
/// ```
#[derive(Default)]
pub(super) struct Checkouts {
    /// The main checkout,
    /// when the run started inside one.
    pub(super) main: Option<PathBuf>,
    /// Every checkout,
    /// the main one included.
    pub(super) all: BTreeSet<PathBuf>,
}

/// The two things asked of the checkouts.
impl Checkouts {
    /// What:
    /// `pub(super) fn of_repository(start: &Path) -> Checkouts` lists the checkouts of the repository holding `start`.
    /// `Checkouts::default()` is the value with nothing in it.
    /// Why:
    /// The list is read once in a pass.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static ofRepository(start: string): Checkouts
    /// ```
    pub(super) fn of_repository(start: &Path) -> Checkouts {
        let Some(main) = crate::lean_checkouts::main_checkout(start) else {
            return Checkouts::default();
        };
        let mut listed: Vec<PathBuf> = crate::lean_checkouts::registered_checkouts(start);
        listed.push(main.clone());
        if let Ok(listing) = fs::read_dir(main.join(WORKTREES_FOLDER)) {
            for entry in listing.flatten() {
                listed.push(entry.path());
            }
        }
        let mut all: BTreeSet<PathBuf> = BTreeSet::new();
        for checkout in listed {
            // What: `fs::canonicalize` follows the links of the checkout's own path; a checkout that is gone keeps
            // the path it was registered under.
            // Why: Cargo names a folder by the path with its links followed, and following them once for each
            // checkout costs nothing for each manifest.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let real: string; try { real = realpathSync(checkout) } catch { real = checkout }
            // ```
            let real: PathBuf = match fs::canonicalize(&checkout) {
                Ok(found) => found,
                Err(_) => checkout,
            };
            all.insert(real);
        }
        return Checkouts {
            main: Some(main),
            all,
        };
    }

    /// What:
    /// `pub(super) fn of_record(&self, folder, named) -> Option<PathBuf>` is the checkout a ledger or a record names
    /// for a folder,
    /// and when it names none,
    /// the listed one that holds it.
    /// Why:
    /// What was written when the workspace was built or seen outlives the listing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ofRecord(folder: string, named?: string): string | undefined
    /// ```
    pub(super) fn of_record(
        &self,
        folder: &Path,
        named: Option<&Path>,
    ) -> Option<PathBuf> {
        // `if let Some(..)` runs when something is named.
        if let Some(checkout) = named {
            return Some(checkout.to_path_buf());
        }
        return self.holding(folder);
    }

    /// What:
    /// `pub(super) fn holding(&self, folder: &Path) -> Option<PathBuf>` is the checkout a folder lies in,
    /// whether or not either is there.
    /// A folder below `.claude/worktrees/<name>` lies in that checkout,
    /// registered or not;
    /// any other lies in the deepest listed checkout above it.
    /// Why:
    /// A removed worktree stands inside the main checkout,
    /// and taken for a part of it its folders would never be those of a gone checkout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// holding(folder: string): string | undefined
    /// ```
    pub(super) fn holding(
        &self,
        folder: &Path,
    ) -> Option<PathBuf> {
        // `as_ref()?` lends the main checkout, or leaves with nothing.
        let worktrees: PathBuf = self.main.as_ref()?.join(WORKTREES_FOLDER);
        // What: `strip_prefix` answers the path below the folder, when it is below; `components().next()` is its
        // first part.
        // Why: that part names the worktree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (folder.startsWith(worktrees + '/')) return join(worktrees, relative(worktrees, folder).split('/')[0])
        // ```
        if let Ok(below) = folder.strip_prefix(&worktrees)
            && let Some(name) = below.components().next()
        {
            return Some(worktrees.join(name));
        }
        // What: the set is walked in order, and a path sorts after every path above it, so the last match is the
        // deepest.
        // Why: a worktree inside another checkout is its own checkout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let held; for (const checkout of sorted(this.all)) if (folder.startsWith(checkout)) held = checkout
        // ```
        let mut held: Option<PathBuf> = None;
        for checkout in &self.all {
            if folder.starts_with(checkout) {
                held = Some(checkout.clone());
            }
        }
        return held;
    }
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
