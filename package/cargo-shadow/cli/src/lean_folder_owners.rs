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
///     `BTreeMap` is the TS `Map` and `BTreeSet` is the TS `Set`,
///     both walked in the order of their keys.
///     Their siblings `HashMap` and `HashSet` walk in no fixed order.
/// Why:
///     A fixed order makes two passes over the same folders read alike,
///     and an empty `BTreeSet` holds the folders a remembered search left unnamed in one order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map()` and `new Set()`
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
///     `key_of_resolved` is the name of a manifest's folder,
///     `read_record` and `record_workspace` read and write what was learned.
/// Why:
///     The learning is a lookup of computed names among the folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keyOfResolved, readRecord, recordWorkspace } from './lean_cargo_folder.ts';
/// ```
use crate::lean_cargo_folder::{
    KEY_DIGITS,
    RECORDS_FOLDER,
    key_of_resolved,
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
    ledger_checkout,
    read_ledger_answer,
    workspace_key,
};

/// The manifest's file name.
const MANIFEST: &str = "Cargo.toml";

/// The workspaces offered to the folders:
/// what is walked and what is read to think of them.
mod the_workspaces_to_offer;
/// The record of a search that named nothing,
/// and the questions asked of it.
mod search_in_vain;
/// The tests of the remembered search.
#[cfg(test)]
#[path = "lean_folder_owners/search_in_vain_tests.rs"]
mod search_in_vain_tests;
/// The tests of when the search is made again.
#[cfg(test)]
#[path = "lean_folder_owners/search_in_vain_step_tests.rs"]
mod search_in_vain_step_tests;
/// The list of checkouts.
use the_workspaces_to_offer::Checkouts;

/// The marker that says the line about names that match nothing was printed.
const UNMATCHED_SAID: &str = "no-folder-matched-said";

/// The folders whose workspace is known,
/// each with what has to be gone before it goes early.
#[derive(Default)]
pub struct FolderOwners {
    /// For each such folder the checkout its workspace was found in,
    /// or the workspace's own root when it was found in none.
    stands_with: BTreeMap<PathBuf, PathBuf>,
}

/// No folder has a known workspace.
/// `#[cfg(test)]` keeps it in test builds only,
/// for a control that hands a request back and so cannot lend a value of its own.
#[cfg(test)]
pub static NO_OWNERS: FolderOwners = FolderOwners {
    stands_with: BTreeMap::new(),
};

/// What:
/// `impl` adds functions to the struct above.
/// Why:
/// The step asks one question of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FolderOwners { standsWith(tree: string): string | undefined }
/// ```
impl FolderOwners {
    /// The folder whose absence makes a build folder one of a gone workspace:
    /// its checkout,
    /// or its workspace's root when it lies in no known checkout.
    /// Nothing when nothing says whose the build folder is.
    pub fn stands_with(
        &self,
        tree: &Path,
    ) -> Option<&Path> {
        // What: `get` answers the value or nothing, and `map(PathBuf::as_path)` turns a lent `PathBuf` into a lent path.
        // With no `;` this is the function's answer.
        // Why: the caller only reads it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.standsWith.get(tree)
        // ```
        return self.stands_with.get(tree).map(PathBuf::as_path);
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
    /// The wall-clock second of this pass.
    pub now: i64,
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
    /// The checkouts of the repository,
    /// listed only when a folder or a search needs them.
    checkouts: Option<Checkouts>,
    /// One line for the first record that could not be written.
    not_written: Option<String>,
}

/// What:
/// `impl` adds the checkout lookup and the unnamed list to the search.
/// Why:
/// A quiet pass with every owner written down opens no folder of any checkout,
/// so the checkouts are listed only on the way to needing one.
impl Search<'_> {
    /// What:
    /// `fn checkouts_mut(&mut self) -> &mut Checkouts` lists the checkouts once,
    /// on first use.
    /// Why:
    /// A pass with no question about a checkout never opens any folder of it.
    fn checkouts_mut(&mut self) -> &mut Checkouts {
        if self.checkouts.is_none() {
            self.checkouts = Some(Checkouts::of_repository(self.request.start));
        }
        // What: `match` hands back the filled slot and treats an empty one as impossible.
        // Why: the line above filled it.
        return match self.checkouts.as_mut() {
            Some(found) => found,
            None => unreachable!("the checkouts were listed just above"),
        };
    }

    /// What:
    /// `fn checkout_of_record(&mut self, folder, named) -> Option<PathBuf>` is the checkout a ledger or a record names,
    /// and when it names none,
    /// the listed one that holds it.
    /// Why:
    /// A record with its checkout line needs no listing of the checkouts at all.
    fn checkout_of_record(
        &mut self,
        folder: &Path,
        named: Option<&Path>,
    ) -> Option<PathBuf> {
        if let Some(checkout) = named {
            return Some(checkout.to_path_buf());
        }
        return self.checkouts_mut().holding(folder);
    }

    /// What:
    /// `fn unnamed_folders(&self) -> BTreeSet<PathBuf>` is every folder Cargo named that has no owner.
    /// Why:
    /// These are the folders a remembered search remembers and a new one makes stale.
    fn unnamed_folders(&self) -> BTreeSet<PathBuf> {
        // What: `BTreeSet::new()` is an empty sorted set.
        // Why: the order is fixed and a repeated folder is kept once.
        let mut unnamed: BTreeSet<PathBuf> = BTreeSet::new();
        for tree in self.named_by_cargo.values() {
            if !self.owners.stands_with.contains_key(tree) {
                unnamed.insert(tree.clone());
            }
        }
        return unnamed;
    }
}

/// The learning's steps.
impl Search<'_> {
    /// What:
    /// `fn offer(&mut self, manifest, checkout)` computes the folder name of a manifest,
    /// whose links the caller has already followed,
    /// and gives the folder of that name its owner,
    /// when there is such a folder without one.
    /// `&mut self` may change the search.
    /// Why:
    /// Every source of workspaces ends here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// offer(manifest: string, checkout?: string): void
    /// ```
    fn offer(
        &mut self,
        manifest: &Path,
        checkout: Option<&Path>,
    ) {
        // What: `let .. else` takes the folder out of the lookup, or returns. `&` lends the key.
        // Why: most manifests have no folder. `.clone()` copies the path, so the search can be changed below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tree = this.namedByCargo.get(keyOfResolved(manifest)); if (tree === undefined) return
        // ```
        let key: String = key_of_resolved(manifest);
        let Some(tree) = self.named_by_cargo.get(&key).cloned() else {
            return;
        };
        if self.owners.stands_with.contains_key(&tree) {
            return;
        }
        self.own(&tree, manifest, checkout);
        self.write_down(&key, manifest, checkout);
    }

    /// What:
    /// `fn own(&mut self, tree, manifest, checkout)` notes what a folder stands with.
    /// `unwrap_or` takes the checkout when there is one and otherwise the workspace's root,
    /// the folder of its manifest.
    /// Why:
    /// A package missing from a checkout that stands must not cost a build folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// own(tree: string, manifest: string, checkout?: string): void { this.standsWith.set(tree, checkout ?? dirname(manifest)) }
    /// ```
    fn own(
        &mut self,
        tree: &Path,
        manifest: &Path,
        checkout: Option<&Path>,
    ) {
        let Some(root) = manifest.parent() else {
            return;
        };
        self.owners
            .stands_with
            .insert(tree.to_path_buf(), checkout.unwrap_or(root).to_path_buf());
    }

    /// What:
    /// `fn write_down(&mut self, key, manifest, checkout)` writes the record,
    /// except in a dry run.
    /// Why:
    /// The record names the folder after its checkout and registration are gone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// writeDown(key: string, manifest: string, checkout?: string): void
    /// ```
    fn write_down(
        &mut self,
        key: &str,
        manifest: &Path,
        checkout: Option<&Path>,
    ) {
        if self.request.dry_run {
            return;
        }
        // What: `(Some(state), Err(why))` below: a pair matched against a pattern that needs both.
        // Why: without a state directory there is nowhere to write.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (state !== undefined) try { recordWorkspace(state, key, manifest, checkout) } catch (why) { this.notWritten ??= why }
        // ```
        if let Some(state) = self.request.state
            && let Err(why) = record_workspace(state, key, manifest, checkout)
            && self.not_written.is_none()
        {
            self.not_written = Some(why);
        }
    }

    /// What:
    /// `fn some_owned(&self) -> bool` says whether at least one folder Cargo named has its owner.
    /// Why:
    /// One match shows that the names are computed as Cargo computes them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// someOwned(): boolean
    /// ```
    fn some_owned(&self) -> bool {
        for tree in self.named_by_cargo.values() {
            if self.owners.stands_with.contains_key(tree) {
                return true;
            }
        }
        return false;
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
        checkouts: None,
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
    search_in_vain::search_or_remember(&mut search, &ledger_roots);
    let mut notes: Vec<String> = Vec::new();
    if !request.dry_run
        && let Some(state) = request.state
        && !request.deadline.passed()
    {
        forget_names_of_nothing(&mut search, state);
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
    // What: `strip_prefix` answers the path below the base; `iter()` walks its parts, and `to_str()` reads each
    // as text when it is valid text. `&str` is borrowed text.
    // Why: two parts are a folder Cargo named; four starting with `toolchain` are one the shadow named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = relative(base, tree).split('/')
    // ```
    let Ok(relative) = tree.strip_prefix(search.request.base) else {
        return;
    };
    let mut parts: Vec<&str> = Vec::new();
    for part in relative {
        if let Some(text) = part.to_str() {
            parts.push(text);
        }
    }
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
                && let Some(recorded) = read_record(state, &key)
            {
                // What: `match` takes the record's checkout when it names one and otherwise asks the list.
                // Why: a record the shadow or an earlier pass wrote without one gains it while the checkout is
                // listed.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const checkout = recorded.checkout ?? search.checkouts.holding(recorded.manifest)
                // ```
                let checkout: Option<PathBuf> = search
                    .checkout_of_record(&recorded.manifest, recorded.checkout.as_deref());
                search.own(tree, &recorded.manifest, checkout.as_deref());
                if recorded.checkout.is_none() && checkout.is_some() {
                    search.write_down(&key, &recorded.manifest, checkout.as_deref());
                }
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
            // The ledger's own line first, then the checkout the root lies in.
            let checkout: Option<PathBuf> = search
                .checkout_of_record(&root, ledger_checkout(tree, &root).as_deref());
            search.own(tree, &root.join(MANIFEST), checkout.as_deref());
            ledger_roots.push(root);
        }
        _ => {}
    }
}

/// What:
/// `fn forget_names_of_nothing(search, state)` removes each record whose folder is not there
/// and whose checkout or workspace root is gone,
/// or cannot be believed,
/// and what a killed write left.
/// Why:
/// Without it the records grow for ever.
/// A record of a standing checkout with no folder stays:
/// its first build may be about to make it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forgetNamesOfNothing(search: Search, state: string): void
/// ```
fn forget_names_of_nothing(
    search: &mut Search<'_>,
    state: &Path,
) {
    let Ok(listing) = fs::read_dir(state.join(RECORDS_FOLDER)) else {
        return;
    };
    for entry in listing.flatten() {
        if search.request.deadline.passed() {
            return;
        }
        let name: String = entry.file_name().to_string_lossy().to_string();
        if name == UNMATCHED_SAID || search.named_by_cargo.contains_key(&name) {
            continue;
        }
        // What: `match` on the record: nothing believable, or what the folder would stand with, which the one test of
        // absence calls gone or not.
        // Why: a checkout that stands, or lies on a file system that is not mounted, keeps its record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const recorded = readRecord(state, name); const forget = !recorded || confirmedGone(standsWith(recorded))
        // ```
        let forget: bool = match read_record(state, &name) {
            Some(recorded) => {
                let checkout: Option<PathBuf> = search
                    .checkout_of_record(&recorded.manifest, recorded.checkout.as_deref());
                // What: `or(..)` takes the manifest's folder when there is no checkout; `match` asks the test of
                // absence about whichever it is.
                // Why: it is what the folder would stand with.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const stands = checkout ?? dirname(manifest); return confirmedGone(stands)
                // ```
                match checkout.as_deref().or(recorded.manifest.parent()) {
                    Some(stands) => crate::lean_mounts::confirmed_gone(stands),
                    None => false,
                }
            }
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
    if search.named_by_cargo.is_empty() || search.some_owned() {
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
