//! What:
//! The directories one workspace's member patterns name,
//! expanded the way cargo expands them,
//! and the reason a reading stopped short.
//! Why:
//! A member pattern is a path relative to the workspace root,
//! or an absolute one,
//! whose components may be `*`,
//! `?`,
//! a character class or `**`
//! (`rust-lang/cargo`,
//! `src/workspace/workspace.rs`,
//! `members_paths`),
//! and every directory it names is a place a build can run and rustup can read a pin file.
//! The walk here does not follow a symbolic link to a folder below a `**`,
//! because the folder it names can lead back to itself and the walk would never end,
//! and that is said where the pin document lists what this reading cannot see.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const expand = (root: string, patterns: string[], visited: { count: number }): string[] | { stopped: string }
//! ```

/// What:
/// `use super::super::super::PinScan;` imports the pin scan whose deadline bounds this walk.
/// Why:
/// A pattern walk that passes the deadline stops and marks the pins incomplete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PinScan } from '../pins.ts'
/// ```
use super::super::super::PinScan;
/// What:
/// `use super::MEMBER_DIRECTORY_CAP;` imports the most folders one member reading visits or matches.
/// Why:
/// The walk of a `**` pattern and the count of the directories a pattern names are bounded by the same number,
/// and the line a stopped reading prints says what that number means.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MEMBER_DIRECTORY_CAP } from '../workspace_members.ts'
/// ```
use super::MEMBER_DIRECTORY_CAP;
/// What:
/// `use super::member_pattern::{ComponentPattern};` imports the reader of one pattern component and its match.
/// Why:
/// A component with a wildcard in it is matched against every name beside the folder above it,
/// and the match is the `glob` crate's language,
/// not a byte comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ComponentPattern } from './member_pattern.ts'
/// ```
use super::member_pattern::ComponentPattern;
/// What:
/// `use crate::lean_build_trees::entries_of;` imports the listing that answers a folder it could not list.
/// Why:
/// A pattern with a wildcard in it is expanded by listing the folder above it,
/// and a listing that failed must not read as a workspace with no members.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { entriesOf } from '../../../lean_build_trees.ts'
/// ```
use crate::lean_build_trees::entries_of;
/// What:
/// `use crate::lean_text::is_directory;` imports the test of a directory entry that is a directory and not a link.
/// Why:
/// The `**` walk descends only into a folder that is itself a folder,
/// so a link back to a folder above it cannot make the walk endless.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isDirectory } from '../../../lean_text.ts'
/// ```
use crate::lean_text::is_directory;
/// What:
/// `use std::ffi::OsStr;` imports the borrowed form of one path component.
/// Why:
/// A directory entry's name is matched as text,
/// and a name that is not text is one cargo's glob skips rather than one this reader guesses at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OsStr = string
/// ```
use std::ffi::OsStr;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// The workspace root is borrowed and every directory the patterns name is owned.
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
/// `pub(super) fn expand(root: &Path, patterns: &[String], visited: &mut usize) -> Result<Vec<PathBuf>, String>` is every directory
/// the member patterns name,
/// sorted and without a repeat,
/// and why the walk could not finish.
/// Why:
/// Those directories are where a build of the workspace can run,
/// and a walk that stopped short may have left a pin file unread,
/// which keeps every dated nightly rather than retiring one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expand = (root: string, patterns: string[], visited: { count: number }): string[] => { const found: string[] = []; for (const pattern of patterns) { let bases = [startDirectory(root, pattern)]; for (const component of rootedPattern(pattern).split('/')) { ... } found.push(...bases) } return [...new Set(found)].sort() }
/// ```
pub(super) fn expand(
    root: &Path,
    patterns: &[String],
    visited: &mut usize,
    pins: &mut PinScan,
) -> Result<Vec<PathBuf>, String> {
    let mut found: Vec<PathBuf> = Vec::new();
    for pattern in patterns {
        if pins.out_of_time() {
            return Err(deadline_stopped());
        }
        let mut bases: Vec<PathBuf> = vec![start_directory(root, pattern)];
        for component in rooted_pattern(pattern).split('/') {
            if pins.out_of_time() {
                return Err(deadline_stopped());
            }
            if component.is_empty() || component == "." {
                continue;
            }
            let mut next: Vec<PathBuf> = Vec::new();
            if component == "**" {
                for base in &bases {
                    if pins.out_of_time() {
                        return Err(deadline_stopped());
                    }
                    descend(base, &mut next, visited, pins)?;
                }
            } else if holds_a_wildcard(component) {
                let compiled: ComponentPattern = ComponentPattern::parse(component)?;
                for base in &bases {
                    if pins.out_of_time() {
                        return Err(deadline_stopped());
                    }
                    let children: Vec<PathBuf> = folders_beside(base)?;
                    if pins.out_of_time() {
                        return Err(deadline_stopped());
                    }
                    for child in children {
                        let name: Option<&str> = child.file_name().and_then(OsStr::to_str);
                        if let Some(found_name) = name
                            && compiled.matches(found_name)
                        {
                            next.push(child);
                        }
                    }
                }
            } else {
                for base in &bases {
                    if pins.out_of_time() {
                        return Err(deadline_stopped());
                    }
                    next.push(base.join(component));
                }
            }
            bases = next;
            if bases.len() > MEMBER_DIRECTORY_CAP {
                return Err(stopped_reason());
            }
        }
        found.extend(bases);
    }
    found.sort();
    found.dedup();
    return Ok(found);
}

/// What:
/// `pub(super) fn stopped_reason() -> String` is why a member reading that passed the cap names nothing further,
/// and what a person does to end it.
/// Why:
/// The line that keeps every dated nightly for it says what was not read and what a person does about it,
/// not that a folder is a file to be read
/// (Low 4 of the second-pass read of `0.1.5-alpha.25`),
/// and the cap counts the folders the patterns visit or match rather than the entries of a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stoppedReason = (): string => `its \`members\` and \`default-members\` patterns visited or matched more than ${MEMBER_DIRECTORY_CAP} folders, so the pin files in the folders they name were not all read; a person ends this by narrowing those patterns in this manifest so they visit and match at most ${MEMBER_DIRECTORY_CAP} folders, and the next pass then reads them`
/// ```
pub(super) fn stopped_reason() -> String {
    return format!(
        "its `members` and `default-members` patterns visited or matched more than {MEMBER_DIRECTORY_CAP} folders, so the pin files in the folders they name were not all read; a person ends this by narrowing those patterns in this manifest so they visit and match at most {MEMBER_DIRECTORY_CAP} folders, and the next pass then reads them"
    );
}

/// What:
/// `pub(super) fn deadline_stopped() -> String` is why a member walk that passed the deadline stopped.
/// Why:
/// The caller turns it into a pin file that was not read whole,
/// so every dated nightly is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadlineStopped = (): string => 'the run\'s deadline passed while reading workspace members';
/// ```
pub(super) fn deadline_stopped() -> String {
    return String::from(
        "the run's deadline passed while reading the workspace member directories, so their pin files were not read",
    );
}

/// What:
/// `fn start_directory(root: &Path, pattern: &str) -> PathBuf` is the directory a pattern's first component is read in.
/// Why:
/// cargo joins a member pattern to the workspace root with `Path::join`,
/// which replaces the root when the pattern is absolute,
/// so `/elsewhere/member` names `/elsewhere/member` and not `<workspace>/elsewhere/member`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startDirectory = (root: string, pattern: string): string => pattern.startsWith('/') ? '/' : root
/// ```
fn start_directory(
    root: &Path,
    pattern: &str,
) -> PathBuf {
    if pattern.starts_with('/') {
        return PathBuf::from("/");
    }
    return root.to_path_buf();
}

/// What:
/// `fn rooted_pattern(pattern: &str) -> &str` is the pattern without the leading `/`s a pattern that starts at the root carries.
/// Why:
/// The root is the base the pattern is read from,
/// so its leading separators name no component to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rootedPattern = (pattern: string): string => pattern.replace(/^\/+/, '')
/// ```
fn rooted_pattern(pattern: &str) -> &str {
    return pattern.trim_start_matches('/');
}

/// What:
/// `fn descend(directory: &Path, into: &mut Vec<PathBuf>, visited: &mut usize) -> Result<(), String>` adds a folder and every folder
/// below it.
/// Why:
/// A `**` component names every folder at any depth,
/// and each of them may hold a pin file.
/// The folders still to read are kept on a list of this function's own rather than in one call of itself per folder,
/// so a chain of folders as deep as the cap does not grow the stack
/// (`AGENTS.md` rules `ITR` and `RG2`).
/// It reads at most `MEMBER_DIRECTORY_CAP` folders,
/// and the list holds at most that many,
/// so its time and its memory are both bounded by the cap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const descend = (directory: string, into: string[]): void => { const pending = [directory]; while (pending.length > 0) { const next = pending.pop()!; visited.count += 1; if (visited.count > MEMBER_DIRECTORY_CAP) throw stoppedReason(); pending.push(...subdirectories(next)); into.push(next) } }
/// ```
fn descend(
    directory: &Path,
    into: &mut Vec<PathBuf>,
    visited: &mut usize,
    pins: &mut PinScan,
) -> Result<(), String> {
    let mut pending: Vec<PathBuf> = vec![directory.to_path_buf()];
    while let Some(next) = pending.pop() {
        if pins.out_of_time() {
            return Err(deadline_stopped());
        }
        *visited += 1;
        if *visited > MEMBER_DIRECTORY_CAP {
            return Err(stopped_reason());
        }
        let children: Vec<PathBuf> = subdirectories(&next)?;
        if pins.out_of_time() {
            return Err(deadline_stopped());
        }
        pending.extend(children);
        into.push(next);
    }
    return Ok(());
}

/// What:
/// `fn subdirectories(directory: &Path) -> Result<Vec<PathBuf>, String>` lists the folders inside one that are folders themselves,
/// sorted,
/// and says why a folder could not be listed.
/// Why:
/// The `**` walk descends only into a folder that is not a link,
/// so a link that names a folder above itself cannot make the walk endless,
/// and a listing that failed hides members.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const subdirectories = (directory: string): string[] => readdirSync(directory, { withFileTypes: true }).filter((entry) => entry.isDirectory()).map((entry) => join(directory, entry.name)).sort()
/// ```
fn subdirectories(directory: &Path) -> Result<Vec<PathBuf>, String> {
    let mut found: Vec<PathBuf> = Vec::new();
    for entry in listed(directory)? {
        if is_directory(&entry) {
            found.push(entry.path());
        }
    }
    found.sort();
    return Ok(found);
}

/// What:
/// `fn folders_beside(directory: &Path) -> Result<Vec<PathBuf>, String>` lists the entries of one folder that are folders,
/// where a symbolic link to a folder counts as a folder,
/// sorted.
/// Why:
/// cargo keeps a member when `is_dir()` says the path is a directory
/// (`src/workspace/workspace.rs:2060`),
/// and `is_dir()` follows a link,
/// so a `crates/*` match that is a link to a folder is a member cargo builds in,
/// and the release dropped it and retired the nightly the pin inside it names
/// (Medium 1 of the second-pass read of `0.1.5-alpha.25`).
/// Reading through that link cannot remove anything:
/// what is behind it is read,
/// and this reading only adds names to the pin set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const foldersBeside = (directory: string): string[] => readdirSync(directory, { withFileTypes: true }).filter((entry) => statSync(join(directory, entry.name)).isDirectory()).map((entry) => join(directory, entry.name)).sort()
/// ```
fn folders_beside(directory: &Path) -> Result<Vec<PathBuf>, String> {
    let mut found: Vec<PathBuf> = Vec::new();
    for entry in listed(directory)? {
        // What: `entry.file_type()` is the kind the listing already carries, and `entry.path().is_dir()` is asked only of a symbolic
        // link, because that is the one kind whose answer needs the link's target.
        // Why: `path.is_dir()` alone asks the kernel about every entry, which cost 0.31 s over one folder of 100,000 files in this
        // round's own measurement of the files shape, where the release's listing answered in 0.06 s; this is the same pair of asks the
        // `glob` crate makes (`PathWrapper::from_dir_entry`, `src/lib.rs:340-357`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kind = entry.isDirectory() ? 'dir' : entry.isSymbolicLink() ? (statSync(entry.path).isDirectory() ? 'dir' : 'other') : 'other';
        // ```
        let is_folder: bool = match entry.file_type() {
            Ok(kind) if kind.is_dir() => true,
            Ok(kind) if kind.is_symlink() => entry.path().is_dir(),
            _ => false,
        };
        if is_folder {
            found.push(entry.path());
        }
    }
    found.sort();
    return Ok(found);
}

/// What:
/// `fn listed(directory: &Path) -> Result<Vec<std::fs::DirEntry>, String>` is the entries of one folder,
/// and why a folder could not be listed.
/// Why:
/// Both listings in this file ask the same question of the same call,
/// and the words a folder it could not list leaves are written once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listed = (directory: string): Dirent[] => entriesOf(directory)
/// ```
fn listed(directory: &Path) -> Result<Vec<std::fs::DirEntry>, String> {
    return entries_of(directory).map_err(|not_read| {
        return format!(
            "the folder {} could not be listed, so the member directories in it were not read: {}",
            not_read.folder.display(),
            not_read.why
        );
    });
}

/// What:
/// `fn holds_a_wildcard(component: &str) -> bool` says whether a member pattern's component is to be matched rather than joined.
/// Why:
/// A component with no wildcard names one folder,
/// and asking the file system what is beside it would find a member that cannot be there.
/// A `[` counts as one,
/// because cargo's glob reads a class there,
/// and the release took `crates/[ab]` as a literal name and read no pin in the folder cargo builds in
/// (Medium 1 of the second-pass read of `0.1.5-alpha.25`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsAWildcard = (component: string): boolean => /[*?[]/.test(component)
/// ```
fn holds_a_wildcard(component: &str) -> bool {
    return component.contains('*') || component.contains('?') || component.contains('[');
}
