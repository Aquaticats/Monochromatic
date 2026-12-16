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
//! The name `CACHEDIR.TAG` is a convention any program's cache may use,
//! so Cargo's own tag is the file of that name that begins with the signature the Cache Directory Tagging specification gives
//! (`CACHE_DIRECTORY_TAG_SIGNATURE`),
//! and a directory holding a file of the name with other content holds nothing of Cargo's.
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
/// `use std::fs;` imports the file-system module,
/// whose `symlink_metadata` reads the record of the entry at a path itself,
/// where `metadata` reads the record of the file a link names.
/// Why:
/// A tag at a build directory's top may be a symbolic link,
/// and this question is answered by the entry the directory holds and never by the file a link names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lstatSync } from 'node:fs'
/// ```
use std::fs;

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
/// `use super::profile_dirs_of;` imports the walk that finds a tree's profile directories,
/// and answers why it did not finish.
/// Why:
/// A profile directory is what Cargo writes inside a tree it built in,
/// so the walk is the code's own answer to what a tree holds,
/// and its failure is the one case this question may not answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { profileDirsOf } from './profile_directories.ts'
/// ```
use super::profile_dirs_of;
/// What:
/// `use crate::lean_identity::Deadline;` imports the run's deadline.
/// Why:
/// The walk this question asks is bounded like every other walk of the pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Deadline } from '../lean_identity.ts'
/// ```
use crate::lean_identity::Deadline;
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
/// `use crate::lean_text::read_unlinked_small_bytes;` imports the reader that answers the first bytes of a regular file at a path,
/// refuses a symbolic link at that path,
/// and refuses a pipe,
/// a device or a folder at that path instead of waiting on it.
/// Why:
/// Telling Cargo's tag from a file that merely has its name takes a read of the bytes it begins with,
/// the entry that read reaches must be a file the directory itself holds at that name,
/// and this is the crate's reader with a bound that refuses a link at its open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readUnlinkedSmallBytes } from '../lean_text.ts'
/// ```
use crate::lean_text::read_unlinked_small_bytes;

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
/// and the file counts only when it begins with `CACHE_DIRECTORY_TAG_SIGNATURE` and is no link,
/// so the name alone never makes a directory a tree.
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
/// `pub const CACHE_DIRECTORY_TAG_SIGNATURE: &str = "Signature: 8a477f597d28d172789f06886806bc55"` is the header the Cache
/// Directory Tagging specification requires at the very beginning of a file named `CACHEDIR.TAG`,
/// and the header Cargo writes there.
/// Why:
/// The name of the file is a convention any program's cache may use,
/// so a file of that name is Cargo's build directory marker only when it begins with this header,
/// and a person's file of that name holding other content is not one.
/// Gotcha:
/// the header belongs to the specification and not to Cargo,
/// so a cache directory tag another program writes to it is counted here too,
/// and an entry of that name that is a symbolic link counts as no tag,
/// because the specification requires the tag to be an ordinary file and Cargo's own reader refuses a link.
/// It is a quotation,
/// not a guess.
/// The specification,
/// at version 0.6 of `https://bford.info/cachedir/`,
/// requires that the tag be "an ordinary file",
/// and not a symbolic link,
/// and that "the first 43 octets of this file must consist of the following ASCII header string",
/// and Cargo writes those bytes as the first line of the tag it makes in `exclude_from_backups`
/// (`crates/cargo-util/src/paths.rs:781` at Cargo's commit `17f7fa48a1bc3040f13acd3dcc62f335db328c70`),
/// refuses a link at that name at `src/ops/cargo_clean.rs:163` of it,
/// then reads back exactly their number of bytes in `validate_target_dir_tag`
/// (`src/ops/cargo_clean.rs:174` and `:175` of the same commit).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CACHE_DIRECTORY_TAG_SIGNATURE = 'Signature: 8a477f597d28d172789f06886806bc55';
/// ```
pub const CACHE_DIRECTORY_TAG_SIGNATURE: &str = "Signature: 8a477f597d28d172789f06886806bc55";

/// What:
/// `fn holds_cargos_cache_directory_tag(tree: &Path) -> bool` says whether a directory of the base holds a regular file named
/// `CACHEDIR.TAG`,
/// and not a symbolic link of that name,
/// that begins with the header the Cache Directory Tagging specification gives.
/// Why:
/// Cargo's own marker of a build directory is that file and that header,
/// while the name alone is a convention any program's cache may use,
/// so a file of the name with other content is a person's and is no evidence of a tree.
/// A link of that name is no tag either,
/// because the specification requires the tag to be an ordinary file and Cargo's own reader refuses a link,
/// so a directory holding only a link of that name holds nothing of Cargo's.
/// The question is asked in two steps,
/// and both of them refuse a link:
/// the entry's own record answers a link as no tag,
/// and the reader that reads the bytes opens with `O_NOFOLLOW`,
/// so a regular tag file replaced by a link between the record and the read is no tag as well.
/// A file shorter than the header,
/// one that cannot be opened,
/// one that is not a regular file,
/// and an entry of that name that is a symbolic link are all answered as no tag,
/// so the directory is left alone rather than judged as a tree nothing identifies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsCargosCacheDirectoryTag = (tree: string): boolean => {
///   let own: Stats;
///   try { own = lstatSync(join(tree, CACHE_DIRECTORY_TAG_FILE)); } catch { return false; }
///   if (own.isSymbolicLink()) return false;
///   let beginning: Buffer;
///   try { beginning = readUnlinkedSmallBytes(join(tree, CACHE_DIRECTORY_TAG_FILE), CACHE_DIRECTORY_TAG_SIGNATURE.length); } catch { return false; }
///   return beginning.subarray(0, CACHE_DIRECTORY_TAG_SIGNATURE.length).equals(Buffer.from(CACHE_DIRECTORY_TAG_SIGNATURE, 'ascii'));
/// };
/// ```
fn holds_cargos_cache_directory_tag(tree: &Path) -> bool {
    // What: `tree.join(CACHE_DIRECTORY_TAG_FILE)` is the path of the tag's name in that directory, and `tag` holds it as an owned
    // path so the record below and the read under it name the same entry.
    // Why: the two questions must be asked about one path, or a link refused at one name could be read at another.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tag = join(tree, CACHE_DIRECTORY_TAG_FILE);
    // ```
    let tag: PathBuf = tree.join(CACHE_DIRECTORY_TAG_FILE);
    // What: `fs::symlink_metadata(&tag)` is the record of the entry at that path itself, where `fs::metadata` follows a link and
    // answers the record of the file it names, and `&tag` lends the path to the call without moving it.
    // Why: a link at the name is no tag of Cargo's, and the record of the entry is what tells a link from a file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let own: Stats;
    // try { own = lstatSync(tag); } catch { return false; }
    // ```
    let own: fs::Metadata = match fs::symlink_metadata(&tag) {
        Ok(metadata) => metadata,
        // What: `Err(_)` answers `false`, so an entry this pass could not read counts as no tag of Cargo's.
        // Why: a directory holding nothing of Cargo's is one the pass leaves alone, and an entry nobody could read shows no tag.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // catch { return false; }
        // ```
        Err(_) => return false,
    };
    // What: `.file_type().is_symlink()` is true when the entry at the tag's name is a symbolic link, and that is answered as no
    // tag.
    // Why: the specification requires the tag to be an ordinary file and Cargo refuses a link, so the bytes behind a link are not
    // a mark any directory holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (own.isSymbolicLink()) { return false; }
    // ```
    if own.file_type().is_symlink() {
        return false;
    }
    // What: `read_unlinked_small_bytes(&tag, CACHE_DIRECTORY_TAG_SIGNATURE.len())` answers at most the header's length from the
    // regular file the entry at that path is, never more, or the reason it could not be read; its open carries `O_NOFOLLOW`, so a
    // link that took the name after the record above is an error and never the bytes behind it.
    // Why: a tag file may be any length, the question is answered by the bytes it begins with alone, and both steps must refuse
    // the same kind of entry, or the instant between them decides what a directory is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const beginning = readUnlinkedSmallBytes(tag, CACHE_DIRECTORY_TAG_SIGNATURE.length);
    // ```
    let beginning: Vec<u8> =
        match read_unlinked_small_bytes(&tag, CACHE_DIRECTORY_TAG_SIGNATURE.len()) {
            Ok(bytes) => bytes,
            // What: `Err(_)` answers `false`, so a file this pass could not read counts as no tag of Cargo's.
            // Why: a directory holding nothing of Cargo's is one the pass leaves alone, and a file nobody could read shows no tag.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // catch { return false; }
            // ```
            Err(_) => return false,
        };
    // What: `beginning.starts_with(CACHE_DIRECTORY_TAG_SIGNATURE.as_bytes())` is true only when the bytes read are the header
    // itself, since no more than its length was read.
    // Why: the header is what the specification requires before anything else in the file, and a file holding fewer bytes than it
    // cannot begin with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return beginning.equals(Buffer.from(CACHE_DIRECTORY_TAG_SIGNATURE, 'ascii'));
    // ```
    return beginning.starts_with(CACHE_DIRECTORY_TAG_SIGNATURE.as_bytes());
}

/// What:
/// `pub struct NotABuildTree` is a directory of the base this pass leaves alone:
/// where it is,
/// and why nothing in it is Cargo's.
/// Why:
/// The pass prints that sentence,
/// so a person reads which directory the tool kept out of its judgement and on what evidence,
/// and the reason names the marks that were looked for,
/// the tag among them by the header it must begin with.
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
/// no `.rustc_info.json`,
/// no `CACHEDIR.TAG` beginning with the header the Cache Directory Tagging specification gives,
/// and no ledger,
/// and answers `None` for a directory that holds any of them,
/// or whose files this pass could not read.
/// Why:
/// A removal is decided by what a tree is,
/// and a directory holding nothing Cargo writes is not one:
/// judging it removed a directory of a person's after the idle period of a tree nothing identifies.
/// The name `CACHEDIR.TAG` alone proves nothing,
/// because any program's cache may use it,
/// so the tag is Cargo's only when the file begins with that header.
/// A folder this pass could not read answers `None`,
/// so that a profile directory behind the failure is judged by the rules that already keep it,
/// and no directory the pass cannot see into becomes unremovable by this question.
/// A walk the deadline stopped answers `None` for the same reason:
/// the listing that asks this question stops at its own next check of the deadline,
/// and a directory listed as a tree is judged and kept,
/// never removed on a question the pass did not finish asking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const notABuildTree = (tree: string, deadline: Deadline): NotABuildTree | undefined => {
///   const profiles = profileDirsOf(tree, deadline);
///   if (profiles.kind !== 'read') return undefined;
///   if (profiles.directories.length > 0) return undefined;
///   if (existsSync(join(tree, RUSTC_INFORMATION_FILE))) return undefined;
///   if (holdsCargosCacheDirectoryTag(tree)) return undefined;
///   if (existsSync(join(tree, LEDGER_FILE))) return undefined;
///   return { folder: tree, why: `it holds no profile directory, no ${RUSTC_INFORMATION_FILE}, no ${CACHE_DIRECTORY_TAG_FILE} holding the header Cargo writes and no ledger ${LEDGER_FILE}, so it is not a build tree` };
/// };
/// ```
pub fn not_a_build_tree(
    tree: &Path,
    deadline: &Deadline,
) -> Option<NotABuildTree> {
    // What: `profile_dirs_of(tree, deadline)` is every profile directory of the tree, or why the walk did not finish.
    // Why: a profile directory is what a folder Cargo built in holds, so one of them answers the question without reading anything else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const profiles = profileDirsOf(tree, deadline);
    // ```
    match profile_dirs_of(tree, deadline) {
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
    // What: `tree.join(name).exists()` asks whether the directory holds one of the two files that are a tree's own mark by their
    // name alone: the file Cargo caches rustc's own version answer in, and the ledger the shadow writes in a folder it keyed.
    // Why: a tree Cargo made and a build never wrote into holds `RUSTC_INFORMATION_FILE`,
    // and a folder the shadow keyed holds the ledger before any build reaches it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of [RUSTC_INFORMATION_FILE, LEDGER_FILE]) { if (existsSync(join(tree, name))) return undefined; }
    // ```
    for name in [RUSTC_INFORMATION_FILE, LEDGER_FILE] {
        if tree.join(name).exists() {
            return None;
        }
    }
    // What: `holds_cargos_cache_directory_tag(tree)` asks whether the tag at the directory's top is the one Cargo writes, by the
    // header it begins with.
    // Why: a file named `CACHEDIR.TAG` with other content is a person's cache and no evidence of a tree,
    // and judging it as one removed a directory of a person's after the idle bar.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (holdsCargosCacheDirectoryTag(tree)) return undefined;
    // ```
    if holds_cargos_cache_directory_tag(tree) {
        return None;
    }
    // What: `Some(NotABuildTree { .. })` is the directory, and the sentence that says which marks it does not hold.
    // Why: the pass prints the sentence beside the path, and it is why the directory is neither judged nor removed.
    // Gotcha: the sentence is worded from the constants above, so a changed constant cannot leave the words naming an old file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { folder: tree, why: `it holds no profile directory, no ${RUSTC_INFORMATION_FILE}, no ${CACHE_DIRECTORY_TAG_FILE} holding the header Cargo writes and no ledger ${LEDGER_FILE}, so it is not a build tree` };
    // ```
    return Some(NotABuildTree {
        folder: tree.to_path_buf(),
        why: format!(
            "it holds no profile directory, no {RUSTC_INFORMATION_FILE}, no {CACHE_DIRECTORY_TAG_FILE} holding the header Cargo writes and no ledger {LEDGER_FILE}, so it is not a build tree"
        ),
    });
}

/// The control of the read this module asks a tag's first bytes with.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "what_a_build_tree_holds_tests.rs"]
mod what_a_build_tree_holds_tests;
