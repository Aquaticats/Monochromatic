//! What:
//! The trees of a host Cargo build base:
//! how to list them in both layouts,
//! find the profile directories inside one,
//! tell when anything in one was last written,
//! and tell which workspace it was built for.
//! Why:
//! Mechanism C collects whole trees whose workspace is gone and that have been idle,
//! and each of those facts comes from here.
//! A tree has a ledger file when the shadow keyed it (`lean_keyed_folder.rs`).
//! A tree from before that has none,
//! so a lead is read from the first prerequisite a rule of a dependency-information file lists
//! that names a source outside the tree,
//! the registry,
//! git and toolchain directories:
//! a rule's head names an output the build wrote and never a source a tree was built from,
//! a lead is not ownership,
//! and such a tree is judged on idleness as well.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function listTrees(base: string): Tree[]
//! ```

/// Files and directories.
use std::{
    fs,
    os::unix::fs::MetadataExt,
    path::{
        Path,
        PathBuf,
    },
};

/// The deadline of walks and the lock file name.
use crate::lean_identity::Deadline;
/// The ledger and the keyed directory name.
use crate::lean_keyed_folder::{
    KEYED_DIRECTORY,
    read_ledger,
};
/// Imports the names this file uses from `crate::lean_lock_probe`.
use crate::lean_lock_probe::LOCK_FILE_NAMES;
/// Named reads of paths and text.
use crate::lean_text::{
    all_hex,
    extension_is,
    is_directory,
    name_of,
    read_small_bytes,
};

/// Directory names inside a profile directory,
/// never entered when looking for profile directories.
const INSIDE_PROFILE: [&str; 5] = ["build", "deps", "incremental", ".fingerprint", "examples"];

/// How deep below a tree its profile directories can be (`<triple>/debug`,
/// `dylint/debug`).
const PROFILE_DEPTH: usize = 3;

/// How many dependency-info files are read for a lead.
const LEAD_FILES: usize = 300;

/// How many bytes of a dependency-info file are read.
const LEAD_BYTES: usize = 4_096;

/// What:
/// `const RULE_HEAD_AND_PREREQUISITES: &str = ": "` is what stands between a rule's head and the paths it lists:
/// a colon and one space.
/// Why:
/// Both producers write a rule as its head,
/// that pair,
/// then the prerequisites separated by spaces:
/// rustc in `compiler/rustc_interface/src/passes.rs:724-732` of the pinned `nightly-2026-11-28`
/// (rustc `c82ce1563`),
/// cargo in `src/compiler/output_depinfo.rs:183-187` of `ae8f06eb4`.
/// A line without the pair lists no prerequisite:
/// it is a head alone,
/// which rustc appends for every input file
/// so that `make` does not fail when one is deleted (`passes.rs:734-739`,
/// issue rust-lang/rust#28735).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RULE_HEAD_AND_PREREQUISITES = ': ';
/// ```
const RULE_HEAD_AND_PREREQUISITES: &str = ": ";

/// Path fragments of sources that are not a workspace.
const NOT_A_WORKSPACE: [&str; 5] = [
    "/.cargo/registry/",
    "/.cargo/git/",
    "/rustlib/",
    "/.rustup/",
    "/toolchains/",
];

/// Which layout a tree is in.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TreeKind {
    /// `<base>/<xx>/<hex>`,
    /// made by Cargo's own template.
    Legacy,
    /// `<base>/toolchain/<toolchain>/<xx>/<hex>`,
    /// made by the shadow.
    Keyed(
        /// The toolchain name.
        String,
    ),
}

/// One tree of the base.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Tree {
    /// Where it is.
    pub path: PathBuf,
    /// Its layout.
    pub kind: TreeKind,
}

/// The workspace a tree was built for,
/// as far as is known.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Workspace {
    /// Named by the ledger the shadow left.
    Known(
        /// The workspace root.
        PathBuf,
    ),
    /// A source file a rule of the tree's dependency information lists as a prerequisite,
    /// which is a lead and not proof.
    Lead {
        /// The source file the rule lists.
        source: PathBuf,
        /// The file whose rule lists it,
        /// which names the tree it was copied from when the tree was copied.
        file: PathBuf,
    },
    /// Nothing identifies it.
    Unidentified,
}

/// What:
/// `fn directories_of(path: &Path) -> Vec<PathBuf>` lists the subdirectories of a directory,
/// sorted.
/// Why:
/// The listing of both layouts uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directoriesOf = (path: string): string[] => readdirSync(path, { withFileTypes: true }).filter((e) => e.isDirectory()).map((e) => join(path, e.name)).sort();
/// ```
fn directories_of(path: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            if is_directory(&entry) {
                found.push(entry.path());
            }
        }
    }
    found.sort();
    return found;
}

/// What:
/// `pub fn list_trees(base: &Path) -> Vec<Tree>` lists every tree under a build base in both layouts.
/// Why:
/// The shard directories (two characters) and the keyed directory are the only children it reads;
/// the trash directory and anything else is not a tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function listTrees(base: string): Tree[]
/// ```
pub fn list_trees(base: &Path) -> Vec<Tree> {
    let mut trees: Vec<Tree> = Vec::new();
    for child in directories_of(base) {
        let name: String = name_of(&child);
        if name == KEYED_DIRECTORY {
            for toolchain in directories_of(&child) {
                let toolchain_name: String = name_of(&toolchain);
                for shard in directories_of(&toolchain) {
                    for tree in directories_of(&shard) {
                        trees.push(Tree {
                            path: tree,
                            kind: TreeKind::Keyed(toolchain_name.clone()),
                        });
                    }
                }
            }
        } else if name.len() == 2 && all_hex(&name) {
            for tree in directories_of(&child) {
                trees.push(Tree {
                    path: tree,
                    kind: TreeKind::Legacy,
                });
            }
        }
    }
    return trees;
}

/// What:
/// `pub fn profile_dirs_of(tree: &Path) -> Vec<PathBuf>` finds the profile directories of a tree:
/// the directories that hold a Cargo lock file.
/// Why:
/// They are what the locks are taken on.
/// The walk stops at a profile directory and never enters its working directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function profileDirsOf(tree: string): string[]
/// ```
pub fn profile_dirs_of(tree: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = Vec::new();
    let mut stack: Vec<(PathBuf, usize)> = vec![(tree.to_path_buf(), 0)];
    while let Some((directory, depth)) = stack.pop() {
        let mut has_lock: bool = false;
        for lock_name in LOCK_FILE_NAMES {
            if directory.join(lock_name).exists() {
                has_lock = true;
            }
        }
        if has_lock && depth > 0 {
            found.push(directory);
            continue;
        }
        if depth >= PROFILE_DEPTH {
            continue;
        }
        for child in directories_of(&directory) {
            let name: String = name_of(&child);
            if depth > 0 && INSIDE_PROFILE.contains(&name.as_str()) {
                continue;
            }
            stack.push((child, depth + 1));
        }
    }
    found.sort();
    return found;
}

/// What:
/// `fn newest_in(directory: &Path, newest: &mut i64)` raises `newest` to the modification time of the directory and of every
/// entry one level down.
/// Why:
/// A unit's `invoked.timestamp` and a new unit's directory carry the time of the last build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newestIn(directory: string, newest: { value: number }): void
/// ```
fn newest_in(
    directory: &Path,
    newest: &mut i64,
) {
    if let Ok(metadata) = fs::symlink_metadata(directory) {
        *newest = (*newest).max(metadata.mtime());
    }
    if let Ok(entries) = fs::read_dir(directory) {
        for entry in entries.flatten() {
            if let Ok(metadata) = entry.metadata() {
                *newest = (*newest).max(metadata.mtime());
            }
        }
    }
}

/// What:
/// `pub fn last_activity(tree: &Path, deadline: &Deadline) -> Option<i64>` is the newest write time found in the tree:
/// its directories,
/// its profile directories' working directories,
/// and the `invoked.timestamp` of every unit.
/// Why:
/// Idleness is "no write in any profile directory".
/// `None` means the deadline passed before the answer was known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function lastActivity(tree: string, deadline: Deadline): number | undefined
/// ```
pub fn last_activity(
    tree: &Path,
    deadline: &Deadline,
) -> Option<i64> {
    let mut newest: i64 = 0;
    newest_in(tree, &mut newest);
    for profile in profile_dirs_of(tree) {
        newest_in(&profile, &mut newest);
        for name in INSIDE_PROFILE {
            newest_in(&profile.join(name), &mut newest);
        }
        for fingerprints in [profile.join(".fingerprint")] {
            for unit in directories_of(&fingerprints) {
                if deadline.passed() {
                    return None;
                }
                newest_in(&unit, &mut newest);
            }
        }
        for package in directories_of(&profile.join("build")) {
            if deadline.passed() {
                return None;
            }
            for unit in directories_of(&package) {
                newest_in(&unit.join("fingerprint"), &mut newest);
            }
        }
    }
    return Some(newest);
}

/// What:
/// `fn unescaped_paths(listed: &str) -> Vec<String>` is the paths a rule lists after its colon,
/// with the escape both producers write undone.
/// Why:
/// A space inside a path is written as a backslash and a space,
/// and nothing else is escaped
/// (rustc `compiler/rustc_interface/src/passes.rs:573-577`,
/// cargo `src/compiler/output_depinfo.rs:16-20`),
/// so a token that ends in a backslash is half a path and the space it escaped is the cut between two tokens.
/// Cargo's own reader of these files joins such a token to the next one with a space in between
/// (`src/compiler/fingerprint/dep_info.rs:416-427`),
/// and a path read without that join names no file any file system holds.
/// A token whose trailing backslash has nothing after it is what a read that stopped inside a path leaves,
/// so it is dropped rather than answered as a path with a backslash on its end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unescapedPaths(listed: string): string[]
/// ```
fn unescaped_paths(listed: &str) -> Vec<String> {
    // What: `listed.split_whitespace()` is the rule's text cut at every run of spaces, tabs and newlines.
    // Why: The producers separate prerequisites with one space, and a cut at a space is the only splitting they need.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tokens: string[] = listed.split(/\s+/).filter((token) => token.length > 0);
    // ```
    let tokens: Vec<&str> = listed.split_whitespace().collect();
    let mut paths: Vec<String> = Vec::new();
    let mut index: usize = 0;
    while index < tokens.len() {
        let mut path: String = String::new();
        // Whether the path is whole: a token that ends in the escape names half a path.
        let mut whole: bool = false;
        while index < tokens.len() {
            let token: &str = tokens[index];
            index += 1;
            match token.strip_suffix('\\') {
                Some(before) => {
                    path.push_str(before);
                    // What: `index == tokens.len()` means nothing follows the escape.
                    // Why: The read stopped inside this path, so the rest of it is not here and the fragment names nothing.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (index === tokens.length) break;
                    // ```
                    if index == tokens.len() {
                        break;
                    }
                    path.push(' ');
                }
                None => {
                    path.push_str(token);
                    whole = true;
                    break;
                }
            }
        }
        if !whole {
            return paths;
        }
        paths.push(path);
    }
    return paths;
}

/// What:
/// `fn prerequisites_of(line: &str) -> Vec<String>` is the paths one line of a dependency-information file lists
/// after its rule's colon,
/// with their escaping undone.
/// Why:
/// A lead is a prerequisite of a rule and never a rule's head.
/// A tree copied from another tree names the tree it was copied from in its rule heads,
/// and a head is an output the build wrote,
/// never a source anything was built from,
/// so a head read as a lead names a file that does not exist and makes a live tree look abandoned.
/// A comment line lists nothing:
/// rustc writes `# env-dep:` and `# checksum:` lines after the rules
/// (`passes.rs:741-759`,
/// `passes.rs:761-771`) and makes no rule of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prerequisitesOf(line: string): string[]
/// ```
fn prerequisites_of(line: &str) -> Vec<String> {
    // What: `line.trim_start().starts_with('#')` asks whether the line is one of rustc's comments.
    // Why: A comment is not a rule, whatever its text holds after a colon.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (line.trimStart().startsWith('#')) return [];
    // ```
    if line.trim_start().starts_with('#') {
        return Vec::new();
    }
    // What: `line.find(RULE_HEAD_AND_PREREQUISITES)` is the byte index of the colon and space that end a head,
    // and `None` means the line names a head and lists nothing.
    // Why: Only the text after that pair is a prerequisite.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const separator = line.indexOf(RULE_HEAD_AND_PREREQUISITES);
    // ```
    let Some(separator) = line.find(RULE_HEAD_AND_PREREQUISITES) else {
        return Vec::new();
    };
    // What: `&line[separator + RULE_HEAD_AND_PREREQUISITES.len()..]` is the rule's text after the pair; both bytes are ASCII,
    // so the index falls on a character boundary.
    // Why: That is the only part of the line a prerequisite can be in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed = line.slice(separator + RULE_HEAD_AND_PREREQUISITES.length);
    // ```
    let listed: &str = &line[separator + RULE_HEAD_AND_PREREQUISITES.len()..];
    return unescaped_paths(listed);
}

/// What:
/// `fn lead_in(tree: &Path, dependency_file: &Path) -> Option<PathBuf>` is the first prerequisite a rule of a
/// dependency-info file lists
/// outside the tree,
/// the registry,
/// git and the toolchains.
/// Why:
/// It is a lead to the workspace the tree was built for,
/// and the read of the file waits on nothing:
/// a dependency-information file is a name inside a build tree,
/// so a pipe or a device at it must not hold the pass,
/// and the first bytes are all a lead is read from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leadIn(tree: string, dependencyFile: string): string | undefined
/// ```
fn lead_in(
    tree: &Path,
    dependency_file: &Path,
) -> Option<PathBuf> {
    let buffer: Vec<u8> = read_small_bytes(dependency_file, LEAD_BYTES).ok()?;
    let count: usize = buffer.len();
    let read: String = String::from_utf8_lossy(&buffer).to_string();
    // A read that filled the buffer may have cut the last token in two:
    // a cut path names nothing and would look gone,
    // so the text is taken only up to the last whitespace.
    let text: &str = if count == LEAD_BYTES {
        match read.rfind(char::is_whitespace) {
            Some(end) => &read[..end],
            None => "",
        }
    } else {
        &read
    };
    // What: `text.lines()` walks the file one rule at a time, because a rule is a line.
    // Why: A head is the text before a rule's colon, so a reader that walks lines never meets a head among the paths it
    // considers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of text.split('\n')) {
    // ```
    for line in text.lines() {
        for path in prerequisites_of(line) {
            if !path.starts_with('/') || Path::new(&path).starts_with(tree) {
                continue;
            }
            let mut excluded: bool = false;
            for fragment in NOT_A_WORKSPACE {
                if path.contains(fragment) {
                    excluded = true;
                }
            }
            if excluded {
                continue;
            }
            return Some(PathBuf::from(path));
        }
    }
    return None;
}

/// What:
/// `pub fn workspace_of(tree: &Path) -> Workspace` says which workspace a tree was built for.
/// Why:
/// The ledger is authoritative;
/// the dependency information is a lead;
/// otherwise nothing identifies the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function workspaceOf(tree: string): Workspace
/// ```
pub fn workspace_of(tree: &Path) -> Workspace {
    if let Some(root) = read_ledger(tree) {
        return Workspace::Known(root);
    }
    let mut files: Vec<PathBuf> = Vec::new();
    for profile in profile_dirs_of(tree) {
        for package in directories_of(&profile.join("build")) {
            for unit in directories_of(&package) {
                if let Ok(entries) = fs::read_dir(unit.join("out")) {
                    for entry in entries.flatten() {
                        if extension_is(&entry.path(), "d") {
                            files.push(entry.path());
                        }
                    }
                }
            }
            if files.len() >= LEAD_FILES {
                break;
            }
        }
        if let Ok(entries) = fs::read_dir(profile.join("deps")) {
            for entry in entries.flatten().take(LEAD_FILES) {
                if extension_is(&entry.path(), "d") {
                    files.push(entry.path());
                }
            }
        }
    }
    for file in files.iter().take(LEAD_FILES) {
        if let Some(source) = lead_in(tree, file) {
            return Workspace::Lead {
                source,
                file: file.clone(),
            };
        }
    }
    return Workspace::Unidentified;
}

/// The tests of what a tree's dependency information names.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_build_trees_tests.rs"]
mod lean_build_trees_tests;
