//! What:
//! The directories a Cargo workspace's manifest names as members,
//! which are directories rustup's walk starts in for a build there.
//! Why:
//! rustup reads a `rust-toolchain` file in the directory the build runs in and in every directory above it
//! (`doc/how-rustup-reads-a-pin-file.md`),
//! and a build of a workspace member runs in the member's directory,
//! which is below the workspace root the keyed folder's ledger names.
//! A pin there was not read and its nightly was retired
//! (Medium 1 of the second-pass read of `0.1.5-alpha.24`).
//! The manifest is read rather than the whole tree walked,
//! because a workspace root can hold a `node_modules` of tens of thousands of directories,
//! and a walk of it on every pass costs more than the pin files it would find.
//! A workspace whose manifest cannot be read,
//! or whose patterns name more directories than the cap,
//! answers as a file this pass could not read,
//! so every dated nightly is kept rather than one retired on a reading that stopped short.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type MemberAnswer = { absent: true } | { directories: string[] } | { notRead: { file: string; why: string } }
//! export const memberDirectories = (root: string): MemberAnswer
//! ```

/// What:
/// `use super::super::Pins;` imports the pin set a member directory's files are added to.
/// Why:
/// The reading here only finds the directories,
/// and the pin files in them are read by the caller,
/// with the same reader a checkout's root uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Pins } from '../pins.ts'
/// ```
use super::super::Pins;
/// What:
/// `use crate::lean_build_trees::entries_of;` imports the listing that answers a folder it could not list.
/// Why:
/// A member pattern with a wildcard in it is expanded by listing the directory above it;
/// a listing that failed must not read as a workspace that has no members.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { entriesOf } from '../../lean_build_trees.ts'
/// ```
use crate::lean_build_trees::entries_of;
/// What:
/// `use crate::lean_text::{is_directory, name_of, read_small_text};` imports the named small read of a file and the two tests a walk
/// needs.
/// Why:
/// The manifest is a name inside a workspace,
/// so it is read with the read that waits on nothing and stops at a bound,
/// and the walk never follows a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isDirectory, nameOf, readSmallText } from '../../lean_text.ts'
/// ```
use crate::lean_text::{
    is_directory,
    name_of,
    read_small_text,
};
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// A workspace root is borrowed and each member directory is an owned path.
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
/// `use toml_edit::DocumentMut;` imports the reader of a manifest.
/// Why:
/// cargo reads `Cargo.toml` as TOML and names its members in a `[workspace]` table,
/// so this reader does the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parse } from 'smol-toml'
/// ```
use toml_edit::DocumentMut;

/// The most bytes of a workspace manifest that are read.
/// Why:
/// A manifest is a few kilobytes,
/// the largest one this repository tracks is under 3 KiB
/// (`git cat-file -s` of the four `Cargo.toml` files at the package roots),
/// and the bound is here so a file of another kind at the name is refused rather than read until it ends
/// (`src/lean_rustup_toolchains/pins.rs` bounds the records other tools write at 1 MiB for the same reason).
const MANIFEST_BYTES: usize = 1024 * 1024;

/// The most member directories one workspace's patterns may name.
/// Why:
/// A `**` pattern in `members` would otherwise walk a whole tree on every pass,
/// and a workspace with more members than this is a case a person should see:
/// the answer names the manifest and every dated nightly is kept for it,
/// which is the same answer a pin file past its bound gets.
const MEMBER_DIRECTORY_CAP: usize = 4096;

/// What one workspace's manifest said about its members.
/// Why:
/// A workspace whose manifest is not there has no members to read and nothing is hidden,
/// while one whose manifest could not be read may name any directory,
/// and the caller answers those two differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MemberAnswer = { absent: true } | { directories: string[] } | { notRead: { file: string; why: string } }
/// ```
pub(super) enum MemberAnswer {
    /// The workspace names no member this reader could find.
    Absent,
    /// The directories the manifest names as members.
    Directories(
        /// Each member directory,
        /// sorted and without a repeat.
        Vec<PathBuf>,
    ),
    /// The manifest or a listing the patterns needed could not be read.
    NotRead {
        /// The file or folder that was not read.
        file: PathBuf,
        /// Why it was not read.
        why: String,
    },
}

/// What:
/// `pub(super) fn member_directories(root: &Path) -> MemberAnswer` is the member directories a workspace's manifest names.
/// Why:
/// Those are the directories a build of the workspace can run in,
/// so they are where rustup reads a pin file this pass must read too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const memberDirectories = (root: string): MemberAnswer => { const manifest = join(root, 'Cargo.toml'); let text: string; try { text = readSmallText(manifest, MANIFEST_BYTES); } catch (error) { return error.code === 'ENOENT' ? { absent: true } : { notRead: { file: manifest, why: String(error) } }; } ... }
/// ```
pub(super) fn member_directories(root: &Path) -> MemberAnswer {
    let manifest: PathBuf = root.join("Cargo.toml");
    let text: String = match read_small_text(&manifest, MANIFEST_BYTES) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return MemberAnswer::Absent,
        Err(error) => {
            return MemberAnswer::NotRead {
                file: manifest,
                why: error.to_string(),
            };
        }
    };
    // What: `text.parse::<DocumentMut>()` reads the manifest as TOML, which is what cargo does.
    // Why: the members are a table of the `[workspace]` section, and a file that is not TOML is a manifest whose members this
    // reader cannot know.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let document; try { document = parseToml(text); } catch (error) { return { notRead: { file: manifest, why: `it is not the TOML cargo reads a manifest as: ${error}` } }; }
    // ```
    let document: DocumentMut = match text.parse::<DocumentMut>() {
        Ok(found) => found,
        Err(error) => {
            return MemberAnswer::NotRead {
                file: manifest,
                why: format!("it is not the TOML cargo reads a manifest as: {error}"),
            };
        }
    };
    let mut patterns: Vec<String> = Vec::new();
    if let Some(section) = document.get("workspace").and_then(toml_edit::Item::as_table_like) {
        for key in ["members", "default-members"] {
            let Some(listed) = section.get(key).and_then(toml_edit::Item::as_array) else {
                continue;
            };
            for value in listed.iter() {
                // What: `value.as_str()` is the entry as text, and `None` for an entry that is not a string.
                // Why: cargo reads every member as a path, and an entry of another kind is a manifest whose members this reader
                // cannot know.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const text = typeof value === 'string' ? value : undefined; if (text === undefined) return { notRead: { file: manifest, why: `its ${key} holds an entry that is not a path` } };
                // ```
                let Some(member) = value.as_str() else {
                    return MemberAnswer::NotRead {
                        file: manifest,
                        why: format!("its `{key}` holds an entry that is not a path"),
                    };
                };
                patterns.push(member.to_string());
            }
        }
    }
    // What: `expand` turns the patterns into directories and answers a listing or the cap it could not finish within.
    // Why: a pattern may hold a wildcard, and a directory the pass could not list may hold a member whose pin file names a nightly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expanded = expand(root, patterns); if ('notRead' in expanded) return expanded; return { directories: expanded.directories };
    // ```
    return match expand(root, &patterns) {
        Ok(directories) => MemberAnswer::Directories(directories),
        Err(why) => MemberAnswer::NotRead {
            file: root.to_path_buf(),
            why,
        },
    };
}

/// What:
/// `fn expand(root: &Path, patterns: &[String]) -> Result<Vec<PathBuf>, String>` is every directory the member patterns name,
/// sorted and without a repeat,
/// and why the walk could not finish.
/// Why:
/// A pattern is a path relative to the workspace root and may hold `*`,
/// `?` or `**`,
/// as cargo's own member patterns do,
/// and a directory that cannot be listed leaves members nobody read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expand = (root: string, patterns: string[]): string[] => { const found: string[] = []; for (const pattern of patterns) { let bases = [root]; for (const component of pattern.split('/').filter((c) => c !== '')) { ... } found.push(...bases); } return [...new Set(found)].sort(); };
/// ```
fn expand(
    root: &Path,
    patterns: &[String],
) -> Result<Vec<PathBuf>, String> {
    let mut found: Vec<PathBuf> = Vec::new();
    let mut visited: usize = 0;
    for pattern in patterns {
        let mut bases: Vec<PathBuf> = vec![root.to_path_buf()];
        for component in pattern.split('/') {
            if component.is_empty() || component == "." {
                continue;
            }
            let mut next: Vec<PathBuf> = Vec::new();
            if component == "**" {
                for base in &bases {
                    descend(base, &mut next, &mut visited)?;
                }
            } else if holds_a_wildcard(component) {
                for base in &bases {
                    for child in subdirectories(base)? {
                        if component_matches(name_of(&child).as_bytes(), component.as_bytes()) {
                            next.push(child);
                        }
                    }
                }
            } else {
                for base in &bases {
                    next.push(base.join(component));
                }
            }
            bases = next;
            if bases.len() > MEMBER_DIRECTORY_CAP {
                return Err(format!(
                    "its member patterns name more than {MEMBER_DIRECTORY_CAP} directories, so the pin files in them were not all read"
                ));
            }
        }
        found.extend(bases);
    }
    found.sort();
    found.dedup();
    return Ok(found);
}

/// What:
/// `fn descend(directory: &Path, into: &mut Vec<PathBuf>, visited: &mut usize) -> Result<(), String>` adds a directory and every
/// directory below it.
/// Why:
/// A `**` component of a member pattern names every directory at any depth,
/// and each of them may hold a pin file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const descend = (directory: string): string[] => [directory, ...subdirectories(directory).flatMap(descend)];
/// ```
fn descend(
    directory: &Path,
    into: &mut Vec<PathBuf>,
    visited: &mut usize,
) -> Result<(), String> {
    *visited += 1;
    if *visited > MEMBER_DIRECTORY_CAP {
        return Err(format!(
            "its member patterns name more than {MEMBER_DIRECTORY_CAP} directories, so the pin files in them were not all read"
        ));
    }
    into.push(directory.to_path_buf());
    for child in subdirectories(directory)? {
        descend(&child, into, visited)?;
    }
    return Ok(());
}

/// What:
/// `fn subdirectories(directory: &Path) -> Result<Vec<PathBuf>, String>` lists the directories inside one,
/// sorted,
/// and says why a folder could not be listed.
/// Why:
/// A listing that failed hides members,
/// and a walk never follows a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const subdirectories = (directory: string): string[] => readdirSync(directory, { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => join(directory, e.name)).sort();
/// ```
fn subdirectories(directory: &Path) -> Result<Vec<PathBuf>, String> {
    let mut found: Vec<PathBuf> = Vec::new();
    for entry in entries_of(directory).map_err(|not_read| {
        return format!("the folder {} could not be listed: {}", not_read.folder.display(), not_read.why);
    })? {
        if is_directory(&entry) {
            found.push(entry.path());
        }
    }
    found.sort();
    return Ok(found);
}

/// What:
/// `fn holds_a_wildcard(component: &str) -> bool` says whether a member pattern's component is to be matched rather than joined.
/// Why:
/// A component without a wildcard names one directory;
/// asking the file system what is beside it would find a member that cannot be there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsAWildcard = (component: string): boolean => component.includes('*') || component.includes('?');
/// ```
fn holds_a_wildcard(component: &str) -> bool {
    return component.contains('*') || component.contains('?');
}

/// What:
/// `fn component_matches(name: &[u8], pattern: &[u8]) -> bool` says whether one directory name matches one member pattern
/// component,
/// where `*` matches any run of bytes and `?` matches one.
/// Why:
/// cargo expands a member pattern with the `glob` crate,
/// and a name that does not match is not a member whose pin file the build in it would use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const componentMatches = (name: string, pattern: string): boolean => new RegExp(`^${pattern.replace(/[.+^${}()|[\]\\]/g, '\\$&').replaceAll('*', '.*').replaceAll('?', '.')}$`).test(name);
/// ```
fn component_matches(
    name: &[u8],
    pattern: &[u8],
) -> bool {
    let Some((first, rest)) = pattern.split_first() else {
        return name.is_empty();
    };
    if *first == b'*' {
        let mut index: usize = 0;
        loop {
            if component_matches(&name[index..], rest) {
                return true;
            }
            if index == name.len() {
                return false;
            }
            index += 1;
        }
    }
    let Some((byte, tail)) = name.split_first() else {
        return false;
    };
    if *first == b'?' || *first == *byte {
        return component_matches(tail, rest);
    }
    return false;
}

/// What:
/// `pub(super) fn pins_in_member_directories(root: &Path, pins: &mut Pins)` reads the two pin file names of every member directory
/// of a workspace.
/// Why:
/// rustup reads a pin file in the directory a build runs in,
/// and a build of a member runs in the member's directory
/// (Medium 1 of the second-pass read of `0.1.5-alpha.24`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const pinsInMemberDirectories = (root: string, pins: Pins): void => { const answer = memberDirectories(root); if ('notRead' in answer) pins.notRead(answer.notRead.file, answer.notRead.why); else if ('directories' in answer) for (const directory of answer.directories) pinsInDirectory(directory, pins); };
/// ```
pub(super) fn pins_in_member_directories(
    root: &Path,
    pins: &mut Pins,
) {
    match member_directories(root) {
        MemberAnswer::Absent => {}
        MemberAnswer::NotRead {
            file,
            why,
        } => pins.not_read(&file, &why),
        MemberAnswer::Directories(directories) => {
            for directory in directories {
                super::pins_in_directory(&directory, pins);
            }
        }
    }
}
