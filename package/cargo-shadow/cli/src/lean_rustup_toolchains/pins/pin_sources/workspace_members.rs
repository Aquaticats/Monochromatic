//! What:
//! The directories a Cargo workspace's members are:
//! the ones its manifest names and the ones its path dependencies put in it,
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
//! whose patterns cargo's own glob would refuse,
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
/// `use super::super::PinScan;` imports the pin set a member directory's files are added to.
/// Why:
/// The reading here only finds the directories,
/// and the pin files in them are read by the caller,
/// with the same reader a checkout's root uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PinScan } from '../pins.ts'
/// ```
use super::super::PinScan;
/// What:
/// `use super::pins_in;` imports the reading of the four pin files of one directory.
/// Why:
/// A member directory gets the same four files a registered checkout's root gets,
/// so the lock and the environment record of a member are read too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pinsIn } from './pin_sources.ts'
/// ```
use super::pins_in;
/// What:
/// `use crate::lean_text::read_small_text;` imports the named small read of a file.
/// Why:
/// The manifest is a name inside a workspace,
/// so it is read with the read that waits on nothing and stops at a bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readSmallText } from '../../lean_text.ts'
/// ```
use crate::lean_text::read_small_text;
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

/// What:
/// `mod implicit_members;` declares the walk of the path dependencies cargo makes members.
/// Why:
/// Those folders are members the manifest never lists,
/// so the pin files in them are read only by a walk of the manifests that name them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as implicitMembers from './implicit_members.ts'
/// ```
mod implicit_members;
/// Imports the walk of the path dependencies one workspace's manifests name.
use self::implicit_members::implicit_member_directories_checked;
/// What:
/// `mod member_paths;` declares the expansion of the member patterns.
/// Why:
/// The pattern language,
/// the walk of a `**` and the cap it stops at are a subject of their own,
/// and the file above them keeps only the manifest and the folders it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as memberPaths from './member_paths.ts'
/// ```
mod member_paths;
/// Imports the expansion of the member patterns and the words a reading that passed the cap or deadline leaves.
use self::member_paths::{
    deadline_stopped,
    expand,
};
/// What:
/// `mod member_pattern;` declares the reader and matcher of one pattern component.
/// Why:
/// The language is the `glob` crate's and its match is one loop,
/// so a manifest of 250,000 stars neither recurses nor hangs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as memberPattern from './member_pattern.ts'
/// ```
mod member_pattern;

/// The most bytes of a workspace manifest that are read.
/// Why:
/// A manifest is a few kilobytes,
/// the largest one this repository tracks is under 3 KiB
/// (`git cat-file -s` of the four `Cargo.toml` files at the package roots),
/// and the bound is here so a file of another kind at the name is refused rather than read until it ends
/// (`src/lean_rustup_toolchains/pins.rs` bounds the records other tools write at 1 MiB for the same reason).
const MANIFEST_BYTES: usize = 1024 * 1024;

/// The most folders one workspace's member reading visits or matches.
/// Why:
/// A `**` pattern in `members` would otherwise walk a whole tree on every pass,
/// and a workspace with more members than this is a case a person should see:
/// the answer names the manifest and every dated nightly is kept for it,
/// which is the same answer a pin file past its bound gets.
/// The number is the release's own cap of 4,096,
/// which this reading keeps rather than raising while it expands more shapes,
/// so no reading of this round reads more folders than the release did.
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
#[derive(Debug)]
pub(super) enum MemberAnswer {
    /// The workspace names no member this reader could find.
    Absent,
    /// The directories the workspace's manifest names and its path dependencies put in it.
    Directories(
        /// Each member directory,
        /// sorted and without a repeat.
        Vec<PathBuf>,
    ),
    /// The manifest,
    /// or a listing the patterns needed,
    /// could not be read.
    NotRead {
        /// The manifest that was not read whole,
        /// or the folder that could not be listed.
        file: PathBuf,
        /// Why it was not read.
        why: String,
    },
}

/// What:
/// `pub(super) fn member_directories(root: &Path) -> MemberAnswer` is the member directories a workspace has.
/// Why:
/// Those are the directories a build of the workspace can run in,
/// so they are where rustup reads a pin file this pass must read too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const memberDirectories = (root: string): MemberAnswer => { const manifest = join(root, 'Cargo.toml'); let text: string; try { text = readSmallText(manifest, MANIFEST_BYTES); } catch (error) { return error.code === 'ENOENT' ? { absent: true } : { notRead: { file: manifest, why: String(error) } }; } ... }
/// ```
#[cfg(test)]
pub(super) fn member_directories(root: &Path) -> MemberAnswer {
    let mut pins: PinScan = PinScan::new();
    return member_directories_checked(root, &mut pins);
}

/// What:
/// `pub(super) fn member_directories_checked(root: &Path, pins: &mut PinScan) -> MemberAnswer` is the member answer with the pass deadline.
/// Why:
/// A manifest or pattern walk that passes the deadline stops and marks the pin evidence incomplete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function memberDirectoriesChecked(root: string, pins: PinScan): MemberAnswer
/// ```
pub(super) fn member_directories_checked(
    root: &Path,
    pins: &mut PinScan,
) -> MemberAnswer {
    let manifest: PathBuf = root.join("Cargo.toml");
    if pins.out_of_time() {
        return MemberAnswer::NotRead {
            file: manifest,
            why: deadline_stopped(),
        };
    }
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
    let patterns: Vec<String> = match member_patterns(&document, &manifest) {
        Ok(found) => found,
        Err(why) => {
            return MemberAnswer::NotRead {
                file: manifest,
                why,
            };
        }
    };
    // What: `visited` counts the folders the two walks reach, and both stop on the same cap.
    // Why: a `**` pattern beside a long chain of path dependencies would otherwise be two bounds to justify, and the line a
    // stopped reading prints is one line about one number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const visited = { count: 0 };
    // ```
    let mut visited: usize = 0;
    let named: Vec<PathBuf> = match expand(root, &patterns, &mut visited, pins) {
        Ok(directories) => directories,
        Err(why) => {
            return MemberAnswer::NotRead {
                file: manifest,
                why,
            };
        }
    };
    // What: `implicit_member_directories(root, &named, &mut visited)` follows the path dependencies of the root and of every member.
    // Why: cargo makes those members without the manifest naming them, so a pin file in one is read by rustup and was skipped by the
    // release (Medium 1 of the second-pass read of `0.1.5-alpha.25`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const implicit = implicitMemberDirectories(root, named, visited); if ('stopped' in implicit) return { notRead: { file: manifest, why: implicit.stopped } }; return { directories: [...named, ...implicit].filter(dedupe).sort() };
    // ```
    let implicit: Vec<PathBuf> =
        match implicit_member_directories_checked(root, &named, &mut visited, pins) {
            Ok(directories) => directories,
            Err(why) => {
                return MemberAnswer::NotRead {
                    file: manifest,
                    why,
                };
            }
        };
    let mut directories: Vec<PathBuf> = named;
    directories.extend(implicit);
    directories.sort();
    directories.dedup();
    return MemberAnswer::Directories(directories);
}

/// What:
/// `fn member_patterns(document: &DocumentMut, manifest: &Path) -> Result<Vec<String>, String>` is the `members` and `default-members`
/// entries of a manifest,
/// and why one of them is not a path.
/// Why:
/// cargo reads every entry of the two lists as a path,
/// so an entry of another kind is a manifest whose members this reader cannot know,
/// and the line that keeps every dated nightly names the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const memberPatterns = (document, manifest): string[] => { const patterns: string[] = []; const section = document.workspace; if (section === undefined) return patterns; for (const key of ['members', 'default-members']) { const listed = section[key]; if (listed === undefined) continue; if (!Array.isArray(listed)) return { refused: `its \`${key}\` is not the list of paths cargo reads` }; for (const value of listed) { if (typeof value !== 'string') return { refused: `its \`${key}\` holds an entry that is not a path` }; patterns.push(value) } } return patterns }
/// ```
fn member_patterns(
    document: &DocumentMut,
    manifest: &Path,
) -> Result<Vec<String>, String> {
    let mut patterns: Vec<String> = Vec::new();
    let Some(section) = document
        .get("workspace")
        .and_then(toml_edit::Item::as_table_like)
    else {
        return Ok(patterns);
    };
    for key in ["members", "default-members"] {
        let Some(listed) = section.get(key) else {
            continue;
        };
        let Some(values) = listed.as_array() else {
            return Err(format!(
                "its `{key}` is not the list of paths cargo reads a manifest's members from, in {}",
                manifest.display()
            ));
        };
        for value in values.iter() {
            let Some(member) = value.as_str() else {
                return Err(format!("its `{key}` holds an entry that is not a path"));
            };
            patterns.push(member.to_string());
        }
    }
    return Ok(patterns);
}

/// What:
/// `pub(crate) fn pins_in_member_directories(root: &Path, pins: &mut PinScan)` reads the pin files of every member directory of a workspace.
/// Why:
/// rustup reads a pin file in the directory a build runs in,
/// and a build of a member runs in the member's directory.
/// Each member directory gets the same four kinds of pin file a registered checkout's root gets:
/// its toolchain lock,
/// in `chromapm.lock.json`,
/// its `.cache` environment record,
/// in `.cache/chromapm.env.json`,
/// and the two `rust-toolchain` names.
/// The release read the two names there and not the two records,
/// so a pin a member's own lock or environment record names was retired
/// (Medium 1 of the second-pass read of `0.1.5-alpha.25`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const pinsInMemberDirectories = (root: string, pins: PinScan): void => { const answer = memberDirectories(root); if ('notRead' in answer) pins.notRead(answer.notRead.file, answer.notRead.why); else if ('directories' in answer) for (const directory of answer.directories) pinsIn(directory, pins); };
/// ```
pub(crate) fn pins_in_member_directories(
    root: &Path,
    pins: &mut PinScan,
) {
    if pins.out_of_time() {
        return;
    }
    match member_directories_checked(root, pins) {
        MemberAnswer::Absent => {}
        MemberAnswer::NotRead {
            file,
            why,
        } => {
            if pins.out_of_time() {
                return;
            }
            pins.result.not_read(&file, &why);
        }
        MemberAnswer::Directories(directories) => {
            for directory in directories {
                if pins.out_of_time() {
                    return;
                }
                pins_in(&directory, pins);
            }
        }
    }
}

/// What:
/// `pub(super) fn cap_reason() -> String` is the words a reading that passed the cap leaves,
/// for the tests that read them.
/// Why:
/// One place writes the sentence a person acts on,
/// and a control has to be able to say what it expects without copying it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const capReason = (): string => stoppedReason()
/// ```
#[cfg(test)]
pub(super) fn cap_reason() -> String {
    return self::member_paths::stopped_reason();
}

/// The tests of the member reading.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "workspace_members/workspace_members_tests.rs"]
mod workspace_members_tests;
