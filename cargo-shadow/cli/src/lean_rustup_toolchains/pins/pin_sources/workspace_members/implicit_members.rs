//! What:
//! The directories cargo makes members of a workspace without the manifest naming them:
//! the path dependencies inside the workspace directory,
//! followed from the root and from every member.
//! Why:
//! cargo's own words are that "all `path` dependencies residing in the workspace directory automatically become members"
//! (`rust-lang/cargo`,
//! `doc/book/src/reference/workspaces.md`),
//! and its reader follows them from the root manifest and from every member's manifest
//! (`src/workspace/workspace.rs`,
//! `find_members` calling `find_path_deps`).
//! A build of such a member runs in its directory,
//! so rustup reads a pin file there,
//! and the release read no path dependency and retired the nightly of a pin placed in one
//! (Medium 1 of the second-pass read of `0.1.5-alpha.25`).
//! Only a directory inside the workspace root is followed:
//! cargo adds a path dependency outside the root only when its own workspace root is this one,
//! which is a directory the `members` list already names,
//! and a reading that followed every `../..` in a manifest would leave the workspace whenever one did.
//! A path dependency the reading is told to read and could not is a manifest this pass could not read,
//! which keeps every dated nightly and names the file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const implicitMemberDirectories = (root: string, named: string[], visited: { count: number }): string[] | { stopped: string }
//! ```

/// What:
/// `use super::super::super::PinScan;` imports the pin scan whose deadline bounds this walk.
/// Why:
/// A path dependency walk that passes the deadline stops and marks the pins incomplete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PinScan } from '../pins.ts'
/// ```
use super::super::super::PinScan;
/// What:
/// `use super::member_paths::{deadline_stopped, stopped_reason};` imports the words a reading that passed the cap or the deadline leaves.
/// Why:
/// The walk of path dependencies counts the same folders the pattern walk counts,
/// so both stop on the same number or deadline and say the same thing about it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { deadlineStopped, stoppedReason } from './member_paths.ts'
/// ```
use super::member_paths::{
    deadline_stopped,
    stopped_reason,
};
/// What:
/// `use super::{MANIFEST_BYTES, MEMBER_DIRECTORY_CAP};` imports the bound on one manifest and the most folders one reading visits.
/// Why:
/// A member's manifest is read with the same bound as the workspace root's,
/// and every folder this walk reads counts against the same cap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MANIFEST_BYTES, MEMBER_DIRECTORY_CAP } from '../workspace_members.ts'
/// ```
use super::{
    MANIFEST_BYTES,
    MEMBER_DIRECTORY_CAP,
};
/// What:
/// `use crate::lean_text::read_small_text;` imports the bounded read that waits on nothing.
/// Why:
/// Every manifest read here is a file in a directory others can write,
/// so a pipe or a device at the name must not hold the pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSmallText } from '../../../lean_text.ts'
/// ```
use crate::lean_text::read_small_text;
/// What:
/// `use std::collections::HashSet;` imports the set of folders already read.
/// Why:
/// Two members that depend on each other name each other,
/// and a folder read twice would be read forever on a cycle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seen = new Set<string>()
/// ```
use std::collections::HashSet;
/// What:
/// `use std::io;` imports the error kind that tells an absent manifest from one that could not be read.
/// Why:
/// A folder whose manifest is not there names no path dependency,
/// while one whose manifest denies the read may name any of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ErrorKind } from 'node:fs'
/// ```
use std::io;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// The workspace root is borrowed and every folder this walk reads is owned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Component,
    Path,
    PathBuf,
};
/// What:
/// `use toml_edit::{DocumentMut, Item};` imports the reader of a manifest and the borrowed form of one of its values.
/// Why:
/// A path dependency is a `path` key inside a dependency table,
/// and the walk over those tables borrows them from the document it read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parse, type Item } from 'smol-toml'
/// ```
use toml_edit::{
    DocumentMut,
    Item,
};

/// The keys a dependency table is named by.
/// Why:
/// cargo reads path dependencies from `dependencies`,
/// `dev-dependencies` and `build-dependencies`
/// (`pkg.dependencies()` of `find_path_deps`),
/// the last two also written with `_` by some manifests,
/// and `[workspace.dependencies]` is a table of the same name one level down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEPENDENCY_TABLES = ['dependencies', 'dev-dependencies', 'dev_dependencies', 'build-dependencies', 'build_dependencies']
/// ```
const DEPENDENCY_TABLES: [&str; 5] = [
    "dependencies",
    "dev-dependencies",
    "dev_dependencies",
    "build-dependencies",
    "build_dependencies",
];

/// What:
/// `pub(super) fn implicit_member_directories(root: &Path, named: &[PathBuf], visited: &mut usize) -> Result<Vec<PathBuf>, String>` is
/// every folder inside the workspace root that a path dependency of the root or of a member names,
/// and why the walk could not finish.
/// Why:
/// Those folders are members cargo builds in without the manifest listing them,
/// so a pin file in one is a pin rustup reads for that build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const implicitMemberDirectories = (root: string, named: string[], visited: { count: number }): string[] => { const pending = [root, ...named]; const seen = new Set<string>(); const found: string[] = []; while (pending.length > 0) { const directory = pending.pop()!; if (seen.has(directory)) continue; seen.add(directory); visited.count += 1; if (visited.count > MEMBER_DIRECTORY_CAP) throw stoppedReason(); ... } return found }
/// ```
#[cfg(test)]
pub(super) fn implicit_member_directories(
    root: &Path,
    named: &[PathBuf],
    visited: &mut usize,
) -> Result<Vec<PathBuf>, String> {
    let mut pins: PinScan = PinScan::new();
    return implicit_member_directories_checked(root, named, visited, &mut pins);
}

/// What:
/// `pub(super) fn implicit_member_directories_checked(root, named, visited, pins) -> Result<Vec<PathBuf>, String>` is the same walk with the pass deadline.
/// Why:
/// A walk that passes the deadline stops and returns that reason so the pin evidence stays incomplete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function implicitMemberDirectoriesChecked(root: string, named: string[], visited: { count: number }, pins: PinScan): string[]
/// ```
pub(super) fn implicit_member_directories_checked(
    root: &Path,
    named: &[PathBuf],
    visited: &mut usize,
    pins: &mut PinScan,
) -> Result<Vec<PathBuf>, String> {
    let mut pending: Vec<PathBuf> = vec![root.to_path_buf()];
    pending.extend(named.iter().cloned());
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut found: Vec<PathBuf> = Vec::new();
    while let Some(directory) = pending.pop() {
        if pins.out_of_time() {
            return Err(deadline_stopped());
        }
        // What: `lexically_normalized(&directory)` is the same folder with every `.` removed and every `..` taken off the folder
        // before it, which is the form two spellings of one folder agree on.
        // Why: `a/../b` and `b` are one folder, and a set of folders that kept both spellings apart read the same manifests until the
        // paths outgrew the file system (found by this round's own control of two members that name each other).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const directory = normalize(pending.pop()!);
        // ```
        let folder: PathBuf = lexically_normalized(&directory);
        if !seen.insert(folder.clone()) {
            continue;
        }
        *visited += 1;
        if *visited > MEMBER_DIRECTORY_CAP {
            return Err(stopped_reason());
        }
        let manifest: PathBuf = folder.join("Cargo.toml");
        let text: String = match read_small_text(&manifest, MANIFEST_BYTES) {
            Ok(read) => read,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!(
                    "the manifest {} of one of its member folders could not be read, so the path dependencies it names were not read: {error}",
                    manifest.display()
                ));
            }
        };
        if pins.out_of_time() {
            return Err(deadline_stopped());
        }
        let document: DocumentMut = match text.parse::<DocumentMut>() {
            Ok(read) => read,
            Err(error) => {
                return Err(format!(
                    "the manifest {} of one of its member folders is not the TOML cargo reads a manifest as, so the path dependencies it names were not read: {error}",
                    manifest.display()
                ));
            }
        };
        for declared in path_dependencies(&document, &folder) {
            if pins.out_of_time() {
                return Err(deadline_stopped());
            }
            let dependency: PathBuf = lexically_normalized(&declared);
            if dependency.starts_with(root) {
                found.push(dependency.clone());
                pending.push(dependency);
            }
        }
    }
    found.sort();
    found.dedup();
    return Ok(found);
}

/// What:
/// `fn lexically_normalized(path: &Path) -> PathBuf` is one path with its `.` components dropped and its `..` components taken off the
/// component before them,
/// without asking the file system.
/// Why:
/// Two spellings of one folder have to be one key in the set of folders this walk has read,
/// and the folder a `..` climbs to is known from the path itself.
/// It reads the components once and remembers no more than the path holds,
/// so a path as long as the file system allows costs one pass over it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lexicallyNormalized = (path: string): string => { const out: string[] = []; for (const part of path.split('/')) { if (part === '' || part === '.') continue; if (part === '..') { if (out.length > 0 && out[out.length - 1] !== '..') out.pop(); continue } out.push(part) } return '/' + out.join('/') }
/// ```
fn lexically_normalized(path: &Path) -> PathBuf {
    let mut kept: Vec<Component> = Vec::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if matches!(kept.last(), Some(Component::Normal(_))) {
                    kept.pop();
                }
            }
            other => kept.push(other),
        }
    }
    let mut normalized: PathBuf = PathBuf::new();
    for component in kept {
        normalized.push(component);
    }
    return normalized;
}

/// What:
/// `fn path_dependencies(document: &DocumentMut, directory: &Path) -> Vec<PathBuf>` is every `path` value of a dependency table in one
/// manifest,
/// as a path from the folder the manifest is in.
/// Why:
/// cargo reads a path dependency from a dependency table and from nowhere else,
/// so a `path` key anywhere else names no member.
/// The walk keeps its own list of tables to read instead of calling itself once per table,
/// so a manifest with deeply nested tables does not grow the stack
/// (`AGENTS.md` rule `ITR`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathDependencies = (document: DocumentMut, directory: string): string[] => { const found: string[] = []; const pending: [string, Item][] = [...document]; while (pending.length > 0) { const [key, item] = pending.pop()!; const table = item.asTableLike(); if (table === undefined) continue; if (DEPENDENCY_TABLES.includes(key)) for (const [, dependency] of table) { const path = dependency.asTableLike()?.get('path')?.asString(); if (path !== undefined) found.push(join(directory, path)) } for (const [name, value] of table) pending.push([name, value]) } return found }
/// ```
fn path_dependencies(
    document: &DocumentMut,
    directory: &Path,
) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    let mut pending: Vec<(&str, &Item)> = Vec::new();
    for (top, item) in document.iter() {
        pending.push((top, item));
    }
    while let Some((key, item)) = pending.pop() {
        let Some(table) = item.as_table_like() else {
            continue;
        };
        if DEPENDENCY_TABLES.contains(&key) {
            for (_, dependency) in table.iter() {
                let Some(specification) = dependency.as_table_like() else {
                    continue;
                };
                let Some(path) = specification.get("path").and_then(Item::as_str) else {
                    continue;
                };
                found.push(directory.join(path));
            }
        }
        for (name, value) in table.iter() {
            pending.push((name, value));
        }
    }
    return found;
}

/// The tests of the member folders cargo adds without the manifest naming them.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "implicit_members_tests.rs"]
mod implicit_members_tests;
