//! What:
//! The question whether a directory of the host build base is a build tree:
//! whether it holds a profile directory,
//! one of the two files Cargo writes at a build directory's top,
//! or the ledger this tool leaves in a folder it keys.
//! Why:
//! The lister takes every directory below a shard of the base for a tree,
//! and a directory of a person's there holds nothing Cargo writes and nothing of this tool's:
//! it was judged as a tree nothing identifies and removed after its idle period,
//! with no copy.
//! A directory that holds none of these marks is answered here as one the pass leaves alone,
//! so the pass names it and neither judges nor removes it.
//! A folder this pass could not read is not answered as such a directory:
//! a profile directory may sit behind the failure,
//! so that directory goes on to the rules that already keep a tree whose files nobody could read
//! (`last_activity` and `workspace_of`,
//! `src/lean_build_trees.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function notABuildTree(tree: string): NotABuildTree | undefined
//! ```

/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// The question takes a directory as a borrowed path and the answer names it as an owned one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `use super::profile_dirs_read;` imports the walk that finds a tree's profile directories,
/// and answers a folder it could not list.
/// Why:
/// A profile directory is what Cargo writes inside a tree it built in,
/// so the walk is the code's own answer to what a tree holds,
/// and its failure is the one case this question may not answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { profileDirsRead } from './profile_directories.ts'
/// ```
use super::profile_dirs_read;
/// What:
/// `use crate::lean_keyed_folder::LEDGER_FILE;` imports the name of the file the shadow writes in a folder it keyed,
/// which names the workspace the folder was made for.
/// Why:
/// A folder the shadow keyed and a build has not written into yet holds this one file of the tool's own,
/// and a folder a build did write into holds the file beside Cargo's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LEDGER_FILE } from '../lean_keyed_folder.ts'
/// ```
use crate::lean_keyed_folder::LEDGER_FILE;

/// What:
/// `pub const RUSTC_INFORMATION_FILE: &str = ".rustc_info.json"` is the name of the file Cargo caches rustc's own version
/// answer in at the top of the build directory of one workspace,
/// which is one tree of the base.
/// Why:
/// A build that was cut short after Cargo made the directory and asked rustc who it is leaves this file and no profile
/// directory beside it,
/// so a tree holding only this is still a tree.
/// It is a capture,
/// not a guess:
/// a throwaway crate built with `CARGO_BUILD_BUILD_DIR` set on the machine this round rented left `.rustc_info.json`,
/// `CACHEDIR.TAG` and `debug` at the top of that build directory.
/// `doc/decision/cargo-build-dir-host-cache.md` records the same file from a build of 2026-09-19.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUSTC_INFORMATION_FILE = '.rustc_info.json';
/// ```
pub const RUSTC_INFORMATION_FILE: &str = ".rustc_info.json";

/// What:
/// `pub const CACHE_DIRECTORY_TAG_FILE: &str = "CACHEDIR.TAG"` is the name of the file Cargo writes at the top of a build
/// directory to mark it as a cache a person's own tools may skip.
/// Why:
/// A tree Cargo has made and a build has not yet written a profile directory into holds this file,
/// so it is a tree and not a directory of a person's.
/// It is a capture,
/// not a guess:
/// the same throwaway build the constant above names left this file at the top of its build directory,
/// beside `.rustc_info.json` and `debug`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CACHE_DIRECTORY_TAG_FILE = 'CACHEDIR.TAG';
/// ```
pub const CACHE_DIRECTORY_TAG_FILE: &str = "CACHEDIR.TAG";

/// What:
/// `pub struct NotABuildTree` is a directory of the base this pass leaves alone:
/// where it is,
/// and why nothing in it is Cargo's.
/// Why:
/// The pass prints that sentence,
/// so a person reads which directory the tool kept out of its judgement and on what evidence,
/// and the reason names the three marks that were looked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NotABuildTree = { folder: string; why: string }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NotABuildTree {
    /// The directory that was left alone.
    pub folder: PathBuf,
    /// Why it is not a build tree.
    pub why: String,
}

/// What:
/// `pub fn not_a_build_tree(tree: &Path) -> Option<NotABuildTree>` answers the directory as one this pass leaves alone
/// when it holds no profile directory,
/// none of the two files Cargo writes at a build directory's top,
/// and no ledger,
/// and answers `None` for a directory that holds any of them,
/// or whose files this pass could not read.
/// Why:
/// A removal is decided by what a tree is,
/// and a directory holding nothing Cargo writes is not one:
/// judging it removed a directory of a person's after the idle period of a tree nothing identifies.
/// A folder this pass could not read answers `None`,
/// so that a profile directory behind the failure is judged by the rules that already keep it,
/// and no directory the pass cannot see into becomes unremovable by this question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notABuildTree = (tree: string): NotABuildTree | undefined => {
///   const profiles = profileDirsRead(tree);
///   if (profiles.kind !== 'read') return undefined;
///   if (profiles.directories.length > 0) return undefined;
///   if (existsSync(join(tree, RUSTC_INFORMATION_FILE))) return undefined;
///   if (existsSync(join(tree, CACHE_DIRECTORY_TAG_FILE))) return undefined;
///   if (existsSync(join(tree, LEDGER_FILE))) return undefined;
///   return { folder: tree, why: `it holds no profile directory, no ${RUSTC_INFORMATION_FILE}, no ${CACHE_DIRECTORY_TAG_FILE} and no ledger ${LEDGER_FILE}, so it is not a build tree` };
/// };
/// ```
pub fn not_a_build_tree(tree: &Path) -> Option<NotABuildTree> {
    // What: `profile_dirs_read(tree)` is every profile directory of the tree, or the folder that could not be listed.
    // Why: a profile directory is what a folder Cargo built in holds, so one of them answers the question without reading anything else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const profiles = profileDirsRead(tree);
    // ```
    match profile_dirs_read(tree) {
        // What: `Ok(found) if !found.is_empty()` answers `None`, so a tree Cargo built in goes on to be judged.
        // Why: every directory Cargo writes its artifacts inside is one of these, and none of them may lose the judgement the rest of the pass gives it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (found.length > 0) return undefined;
        // ```
        Ok(found) if !found.is_empty() => return None,
        Ok(_) => {}
        // What: `Err(_)` answers `None` as well, so a directory whose files this pass could not read is judged exactly as it is today.
        // Why: a profile directory may sit behind the folder that could not be listed, so nothing here shows the directory holds nothing of Cargo's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // catch { return undefined; }
        // ```
        Err(_) => return None,
    }
    // What: `tree.join(name).exists()` asks whether the directory holds one of the three files that are a tree's own marks.
    // Why: a tree Cargo made and a build never wrote into holds `RUSTC_INFORMATION_FILE` and `CACHE_DIRECTORY_TAG_FILE`,
    // and a folder the shadow keyed holds the ledger before any build reaches it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of [RUSTC_INFORMATION_FILE, CACHE_DIRECTORY_TAG_FILE, LEDGER_FILE]) { if (existsSync(join(tree, name))) return undefined; }
    // ```
    for name in [
        RUSTC_INFORMATION_FILE,
        CACHE_DIRECTORY_TAG_FILE,
        LEDGER_FILE,
    ] {
        if tree.join(name).exists() {
            return None;
        }
    }
    // What: `Some(NotABuildTree { .. })` is the directory, and the sentence that says which four marks it does not hold.
    // Why: the pass prints the sentence beside the path, and it is why the directory is neither judged nor removed.
    // Gotcha: the sentence is worded from the constants above, so a changed constant cannot leave the words naming an old file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { folder: tree, why: `it holds no profile directory, no ${RUSTC_INFORMATION_FILE}, no ${CACHE_DIRECTORY_TAG_FILE} and no ledger ${LEDGER_FILE}, so it is not a build tree` };
    // ```
    return Some(NotABuildTree {
        folder: tree.to_path_buf(),
        why: format!(
            "it holds no profile directory, no {RUSTC_INFORMATION_FILE}, no {CACHE_DIRECTORY_TAG_FILE} and no ledger {LEDGER_FILE}, so it is not a build tree"
        ),
    });
}
