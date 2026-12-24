//! What:
//! Which workspace each build folder of the base belongs to,
//! learned by the pass while the workspaces still stand.
//! Why:
//! The folder of a workspace that is gone goes at once,
//! and a folder Cargo named says nothing about its workspace.
//! Most builds of this account start the real Cargo and not the shadow,
//! so the shadow's records alone would name few of them.
//!
//! The pass therefore computes the name Cargo gives each workspace it can think of
//! and looks for it among the folders:
//! every manifest of the main checkout,
//! the same places in every registered worktree and every folder of `.claude/worktrees`,
//! each new folder beside them,
//! and every workspace a ledger or the remembered list names.
//! What it finds it writes down (`lean_cargo_folder.rs`),
//! so the name is still known after the worktree and its registration are gone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function learnFolderOwners(request: LearnRequest): [FolderOwners, string[]]
//! ```

/// Import a map and a set that keep their keys sorted.
/// What:
///     `BTreeMap` is the TS `Map` and `BTreeSet` the TS `Set`,
///     both walked in the order of their keys.
///     Their siblings `HashMap` and `HashSet` walk in no fixed order.
/// Why:
///     A fixed order makes two passes over the same folders read alike,
///     and an empty `BTreeMap` can be a constant,
///     which an empty `HashMap` cannot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map()`, `new Set()`
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import files and paths.
/// What:
///     `fs` lists folders,
///     `&Path` is a borrowed path and `PathBuf` an owned one.
/// Why:
///     Checkouts are walked and folders are named by their paths.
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

/// Import one build folder of the listing.
/// What:
///     `Tree` holds the folder's path.
/// Why:
///     Owners are learned for the folders the step is about to judge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Tree } from './lean_build_trees.ts';
/// ```
use crate::lean_build_trees::Tree;
/// Import the names Cargo gives folders and the records of them.
/// What:
///     `cargo_folder_key` is the name of a manifest's folder,
///     `read_record` and `record_workspace` read and write what was learned.
/// Why:
///     The learning is a lookup of computed names among the folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cargoFolderKey, readRecord, recordWorkspace } from './lean_cargo_folder.ts';
/// ```
use crate::lean_cargo_folder::{
    KEY_DIGITS,
    RECORDS_FOLDER,
    cargo_folder_key,
    read_record,
    record_workspace,
};
/// Import the run's time limit.
/// What:
///     `Deadline` says whether the run's time is up.
/// Why:
///     Walking checkouts is work the deadline bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Deadline } from './lean_identity.ts';
/// ```
use crate::lean_identity::Deadline;
/// Import the reading of a ledger and the names of toolchain folders.
/// What:
///     `Ledger` is what a folder's ledger says,
///     `workspace_key` the name the shadow gives a workspace's folder under a toolchain.
/// Why:
///     A toolchain folder is named by its ledger,
///     which is believed only when the folder is named for that workspace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KEYED_DIRECTORY, readLedgerAnswer, workspaceKey } from './lean_keyed_folder.ts';
/// ```
use crate::lean_keyed_folder::{
    KEYED_DIRECTORY,
    Ledger,
    read_ledger_answer,
    workspace_key,
};

/// The manifest's file name.
const MANIFEST: &str = "Cargo.toml";

/// The folders of a checkout that are never walked for manifests,
/// beside those whose names start with a dot:
/// they hold other people's packages and build output.
const NOT_WALKED: [&str; 2] = ["node_modules", "target"];

/// How many folders deep a checkout is walked.
/// The deepest manifest of this repository on 2026-12-24 sat 7 folders below the root
/// (`fd --type f '^Cargo.toml$' --exclude node_modules --exclude target`),
/// so twice that leaves room and still ends a walk of a tree that is nested without end.
const WALK_DEPTH: usize = 14;

/// The marker that says the line about names that match nothing was printed.
const UNMATCHED_SAID: &str = "no-folder-matched-said";

/// The workspaces of the folders whose workspace is known.
#[derive(Default)]
pub struct FolderOwners {
    /// The workspace manifest of each such folder.
    manifests: BTreeMap<PathBuf, PathBuf>,
}

/// No folder has a known workspace.
/// `#[cfg(test)]` keeps it in test builds only,
/// for a control that hands a request back and so cannot lend a value of its own.
#[cfg(test)]
pub static NO_OWNERS: FolderOwners = FolderOwners {
    manifests: BTreeMap::new(),
};

/// What:
/// `impl` adds functions to the struct above.
/// Why:
/// The step asks one question of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FolderOwners { manifestOf(tree: string): string | undefined }
/// ```
impl FolderOwners {
    /// The manifest of the workspace a folder belongs to,
    /// or nothing when nothing says.
    pub fn manifest_of(
        &self,
        tree: &Path,
    ) -> Option<&Path> {
        // What: `get` answers the value or nothing, and `map(PathBuf::as_path)` turns a lent `PathBuf` into a lent path.
        // With no `;` this is the function's answer.
        // Why: the caller only reads it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.manifests.get(tree)
        // ```
        return self.manifests.get(tree).map(PathBuf::as_path);
    }
}

/// What the learning is given.
/// `<'a>` names how long the lent values live:
/// each must outlive the request.
pub struct LearnRequest<'a> {
    /// The build base.
    pub base: &'a Path,
    /// Its folders.
    pub trees: &'a [Tree],
    /// The state directory,
    /// when there is one.
    pub state: Option<&'a Path>,
    /// The folder the run started from,
    /// inside a checkout.
    pub start: &'a Path,
    /// Whether nothing may be written.
    pub dry_run: bool,
    /// The run's time limit.
    pub deadline: &'a Deadline,
}

/// The folders still looking for an owner,
/// by the name Cargo gave them,
/// and what was found.
struct Search<'a> {
    /// What the learning was given.
    request: &'a LearnRequest<'a>,
    /// The folders Cargo named,
    /// by their 16 digits.
    named_by_cargo: BTreeMap<String, PathBuf>,
    /// What was found so far.
    owners: FolderOwners,
    /// One line for the first record that could not be written.
    not_written: Option<String>,
}

/// The learning's steps.
impl Search<'_> {
    /// What:
    /// `fn offer(&mut self, manifest: &Path)` computes the folder name of a manifest
    /// and gives the folder of that name its owner,
    /// when there is such a folder without one.
    /// `&mut self` may change the search.
    /// Why:
    /// Every source of workspaces ends here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// offer(manifest: string): void
    /// ```
    fn offer(
        &mut self,
        manifest: &Path,
    ) {
        // What: `let .. else` takes the folder out of the lookup, or returns. `&` lends the key.
        // Why: most manifests have no folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tree = this.namedByCargo.get(cargoFolderKey(manifest)); if (tree === undefined) return
        // ```
        let key: String = cargo_folder_key(manifest);
        let Some(tree) = self.named_by_cargo.get(&key) else {
            return;
        };
        if self.owners.manifests.contains_key(tree) {
            return;
        }
        // `.clone()` copies a path for the map to own.
        self.owners.manifests.insert(tree.clone(), manifest.to_path_buf());
        if self.request.dry_run {
            return;
        }
        // What: `(Some(state), Err(why))` below: a pair matched against a pattern that needs both.
        // Why: without a state directory there is nowhere to write.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (state !== undefined) try { recordWorkspace(state, key, manifest) } catch (why) { this.notWritten ??= why }
        // ```
        if let Some(state) = self.request.state
            && let Err(why) = record_workspace(state, &key, manifest)
            && self.not_written.is_none()
        {
            self.not_written = Some(why);
        }
    }

    /// What:
    /// `fn whole(&self) -> bool` says whether every folder Cargo named has its owner.
    /// Why:
    /// The walk of the checkouts is then not needed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// whole(): boolean
    /// ```
    fn whole(&self) -> bool {
        // What: `values().all(..)` is the TS `every`, with a closure as the test.
        // Why: one folder without an owner is reason to look.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [...this.namedByCargo.values()].every((tree) => this.owners.has(tree))
        // ```
        return self
            .named_by_cargo
            .values()
            .all(|tree| return self.owners.manifests.contains_key(tree));
    }
}

/// What:
/// `pub fn learn_folder_owners(request: LearnRequest<'_>) -> (FolderOwners, Vec<String>)` answers the owners
/// and the lines the step's report gains.
/// `(A, B)` is a pair,
/// TS `[A, B]`.
/// Why:
/// It runs before the folders are judged,
/// while the worktrees that built them may still stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function learnFolderOwners(request: LearnRequest): [FolderOwners, string[]]
/// ```
pub fn learn_folder_owners(request: LearnRequest<'_>) -> (FolderOwners, Vec<String>) {
    let mut search: Search<'_> = Search {
        request: &request,
        named_by_cargo: BTreeMap::new(),
        owners: FolderOwners::default(),
        not_written: None,
    };
    // What: `Vec::new()` is an empty growable list.
    // Why: the roots ledgers name are workspaces that may also have a folder Cargo named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ledgerRoots: string[] = []
    // ```
    let mut ledger_roots: Vec<PathBuf> = Vec::new();
    for tree in request.trees {
        read_tree(&mut search, &tree.path, &mut ledger_roots);
    }
    // `!` negates: the walk is done only while a folder has no owner.
    if !search.whole() {
        offer_the_workspaces(&mut search, &ledger_roots);
    }
    let mut notes: Vec<String> = Vec::new();
    if !request.dry_run
        && let Some(state) = request.state
        && !request.deadline.passed()
    {
        forget_names_of_nothing(&request, &search.named_by_cargo, state);
        notes.extend(say_once_that_no_name_matched(&search, state));
    }
    // `if let Some(why)` runs only when a record could not be written.
    if let Some(why) = search.not_written {
        notes.push(format!(
            "  the workspace of a build folder could not be written down, so it is known only while its checkout stands: {why}"
        ));
    }
    // With no `;` the pair is what the function returns.
    return (search.owners, notes);
}

/// What:
/// `fn read_tree(search, tree, ledger_roots)` takes what is already written about one folder:
/// the ledger of a toolchain folder,
/// or the record of a folder Cargo named.
/// Why:
/// The layout of the path says which of the two names the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTree(search: Search, tree: string, ledgerRoots: string[]): void
/// ```
fn read_tree(
    search: &mut Search<'_>,
    tree: &Path,
    ledger_roots: &mut Vec<PathBuf>,
) {
    // What: `strip_prefix` answers the path below the base; `iter()` walks its parts, each read as text, and
    // `collect()` gathers them into a list. `&str` is borrowed text.
    // Why: two parts are a folder Cargo named; four starting with `toolchain` are one the shadow named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = relative(base, tree).split('/')
    // ```
    let Ok(relative) = tree.strip_prefix(search.request.base) else {
        return;
    };
    let parts: Vec<&str> = relative.iter().filter_map(|part| return part.to_str()).collect();
    // What: `match parts.as_slice()` picks an arm by how many parts there are and what they are.
    // `[shard, rest]` binds two parts, `_` is every other shape.
    // Why: each layout is read its own way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parts.length === 2) { ... } else if (parts.length === 4 && parts[0] === 'toolchain') { ... }
    // ```
    match parts.as_slice() {
        [shard, rest] => {
            // `format!` joins the two parts into one new text.
            let key: String = format!("{shard}{rest}");
            if key.len() != KEY_DIGITS {
                return;
            }
            if let Some(state) = search.request.state
                && let Some(manifest) = read_record(state, &key)
            {
                search.owners.manifests.insert(tree.to_path_buf(), manifest);
            }
            search.named_by_cargo.insert(key, tree.to_path_buf());
        }
        [keyed, _toolchain, shard, rest] if *keyed == KEYED_DIRECTORY => {
            // What: `let .. else` takes the workspace out of a ledger that names one.
            // Why: a folder with no readable ledger is judged by its age.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const answer = readLedgerAnswer(tree); if (!('named' in answer)) return
            // ```
            let Ledger::Named(root) = read_ledger_answer(tree) else {
                return;
            };
            // `(a, b)` takes the pair `workspace_key` answers apart.
            let (its_shard, its_rest) = workspace_key(&root);
            // A ledger left by another workspace is not believed.
            if its_shard != *shard || its_rest != *rest {
                return;
            }
            search.owners.manifests.insert(tree.to_path_buf(), root.join(MANIFEST));
            ledger_roots.push(root);
        }
        _ => {}
    }
}

/// What:
/// `fn offer_the_workspaces(search, ledger_roots)` offers every workspace the pass can think of.
/// Why:
/// See the top of this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offerTheWorkspaces(search: Search, ledgerRoots: string[]): void
/// ```
fn offer_the_workspaces(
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
    // What: `filter_map(Path::parent)` keeps the parent of each place that has one; `collect()` into a set drops
    // the repeats.
    // Why: a package new on a branch stands beside the packages there are.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parents = new Set(places.map(dirname))
    // ```
    let parents: BTreeSet<&Path> = places.iter().filter_map(|place| return place.parent()).collect();
    for checkout in checkouts_of(&main, request.start) {
        if request.deadline.passed() {
            return;
        }
        for place in &places {
            search.offer(&checkout.join(place).join(MANIFEST));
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
                    search.offer(&checkout.join(place).join(MANIFEST));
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

/// What:
/// `fn forget_names_of_nothing(request, named_by_cargo, state)` removes each record whose folder is not there
/// and whose workspace is gone or cannot be believed,
/// and what a killed write left.
/// Why:
/// Without it the records grow for ever.
/// A record of a standing workspace with no folder stays:
/// its first build may be about to make it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forgetNamesOfNothing(request: LearnRequest, namedByCargo: Map<string, string>, state: string): void
/// ```
fn forget_names_of_nothing(
    request: &LearnRequest<'_>,
    named_by_cargo: &BTreeMap<String, PathBuf>,
    state: &Path,
) {
    let Ok(listing) = fs::read_dir(state.join(RECORDS_FOLDER)) else {
        return;
    };
    for entry in listing.flatten() {
        if request.deadline.passed() {
            return;
        }
        let name: String = entry.file_name().to_string_lossy().to_string();
        if name == UNMATCHED_SAID || named_by_cargo.contains_key(&name) {
            continue;
        }
        // What: `match` on the record: nothing believable, or a workspace that the one test of absence calls gone.
        // Why: a workspace on a file system that is not mounted keeps its record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const manifest = readRecord(state, name); const forget = manifest === undefined || confirmedGone(manifest)
        // ```
        let forget: bool = match read_record(state, &name) {
            Some(manifest) => crate::lean_mounts::confirmed_gone(&manifest),
            None => true,
        };
        if forget {
            // `let _ =` drops the answer: a file that stays is judged again by the next pass.
            let _ = fs::remove_file(entry.path());
        }
    }
}

/// What:
/// `fn say_once_that_no_name_matched(search, state) -> Option<String>` is a line for the report when the base
/// holds folders Cargo named and not one of them is the folder of any workspace looked at,
/// the first time only.
/// Why:
/// A later Cargo that names folders differently shows exactly so,
/// and then folders of gone workspaces wait their day again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayOnceThatNoNameMatched(search: Search, state: string): string | undefined
/// ```
fn say_once_that_no_name_matched(
    search: &Search<'_>,
    state: &Path,
) -> Option<String> {
    let folder: PathBuf = state.join(RECORDS_FOLDER);
    let marker: PathBuf = folder.join(UNMATCHED_SAID);
    // What: `is_empty()` on both sides: no folder Cargo named at all, or at least one that has its owner.
    // Why: either way there is nothing to say, and a marker from before is removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (namedByCargo.size === 0 || someHasOwner) { rmSync(marker, { force: true }); return undefined }
    // ```
    let some_matched: bool = search
        .named_by_cargo
        .values()
        .any(|tree| return search.owners.manifests.contains_key(tree));
    if search.named_by_cargo.is_empty() || some_matched {
        let _ = fs::remove_file(&marker);
        return None;
    }
    if marker.exists() {
        return None;
    }
    // Without a marker the line would be printed by every pass, so it is printed only once one is made.
    if fs::create_dir_all(&folder).is_err() || fs::write(&marker, "").is_err() {
        return None;
    }
    return Some(format!(
        "  none of the {} build folder(s) Cargo named is the folder of a workspace of this repository: if checkouts of it have built here, this Cargo names folders in a way the cleanup does not know, and folders of removed workspaces wait for their age (said once)",
        search.named_by_cargo.len()
    ));
}

/// The tests of which workspace a folder belongs to.
/// `#[path]` keeps its file beside this one and named for what it holds.
#[cfg(test)]
#[path = "lean_folder_owners_tests.rs"]
mod lean_folder_owners_tests;
