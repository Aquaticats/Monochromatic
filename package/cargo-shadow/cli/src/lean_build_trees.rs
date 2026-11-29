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
//! so a lead is read from the prerequisites the rules of its dependency-information files list
//! that name a source outside the tree,
//! the build base,
//! the registry,
//! git and toolchain directories:
//! a rule's head names an output the build wrote and never a source a tree was built from,
//! a prerequisite under the build base is another build output and not a source either,
//! a lead is not ownership,
//! and such a tree is judged on idleness as well.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function listTrees(base: string): Tree[]
//! ```

/// Files and directories.
use std::{
    ffi::OsString,
    fs,
    os::unix::{
        ffi::OsStringExt,
        fs::MetadataExt,
    },
    path::{
        Path,
        PathBuf,
    },
};

/// The deadline of walks and the lock file name.
use crate::lean_identity::{
    Deadline,
    missing,
};
/// The ledger and the keyed directory name.
use crate::lean_keyed_folder::{
    KEYED_DIRECTORY,
    read_ledger,
    workspace_key,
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
/// `const RULE_HEAD_AND_PREREQUISITES: &[u8] = b": "` is what stands between a rule's head and the paths it lists:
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
/// const RULE_HEAD_AND_PREREQUISITES = Buffer.from(': ');
/// ```
const RULE_HEAD_AND_PREREQUISITES: [u8; 2] = *b": ";

/// The one byte both producers use to separate prerequisites,
/// and the one they escape with a backslash.
const SEPARATOR: u8 = b' ';



/// Path fragments of sources that are not a workspace,
/// beside the two that come from the `CARGO_HOME` of the run.
/// Why:
/// A registry source is a lead to a directory Cargo's own garbage collection deletes,
/// and a toolchain is no workspace at all,
/// so neither may decide whether a tree is abandoned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOT_A_WORKSPACE = ['/.cargo/registry/', '/.cargo/git/', '/rustlib/', '/.rustup/', '/toolchains/'];
/// ```
const NOT_A_WORKSPACE: [&str; 5] = [
    "/.cargo/registry/",
    "/.cargo/git/",
    "/rustlib/",
    "/.rustup/",
    "/toolchains/",
];

/// What:
/// `pub struct SourceScopes` is where a tree's sources can lie:
/// the build base every tree is under,
/// and the path fragments of the registry,
/// the git checkouts and the toolchains.
/// Why:
/// A prerequisite under the build base names a file a build wrote into some tree,
/// never a workspace source,
/// and a tree copied from another tree lists its origin's `OUT_DIR` files as prerequisites:
/// a lead read from one made a live copy look abandoned the moment the origin or that file went
/// (Medium 1 of the alpha.20 read).
/// The registry fragments come from the `CARGO_HOME` the run was given,
/// because a cargo home spelled otherwise than `~/.cargo` was read as sources
/// (Low 5 of the same read).
pub struct SourceScopes {
    /// The build base.
    base: PathBuf,
    /// The path fragments whose sources are not a workspace.
    not_a_workspace: Vec<String>,
}

/// The reader's answer to where a source lies.
impl SourceScopes {
    /// What:
    /// `pub fn new(base: &Path, cargo_home: &Path) -> SourceScopes` is the scopes of one pass over a base.
    /// Why:
    /// The base and the cargo home are read once and every judgement of the pass shares them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// export const sourceScopes = (base: string, cargoHome: string): SourceScopes => ({ base, notAWorkspace: [`${cargoHome}/registry/`, `${cargoHome}/git/`, ...NOT_A_WORKSPACE] });
    /// ```
    pub fn new(
        base: &Path,
        cargo_home: &Path,
    ) -> SourceScopes {
        // What: `format!("{}/registry/", cargo_home.display())` is the directory registry sources are under, with a slash on each
        // side so that a name that merely starts with those letters cannot match.
        // Why: A cargo home that is not `~/.cargo` puts them somewhere the fixed fragments below never match.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fragments = [`${cargoHome}/registry/`, `${cargoHome}/git/`, ...NOT_A_WORKSPACE];
        // ```
        let mut fragments: Vec<String> = vec![
            format!("{}/registry/", cargo_home.display()),
            format!("{}/git/", cargo_home.display()),
        ];
        for fragment in NOT_A_WORKSPACE {
            // What: `fragments.iter().any(|known| known == fragment)` asks whether the cargo home already spelled this fragment.
            // Why: A run whose cargo home is `~/.cargo` would otherwise hold the same fragment twice.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!fragments.includes(fragment)) fragments.push(fragment);
            // ```
            if !fragments.iter().any(|known| {
                return known == fragment;
            }) {
                fragments.push(String::from(fragment));
            }
        }
        return SourceScopes {
            base: base.to_path_buf(),
            not_a_workspace: fragments,
        };
    }

    /// Where the build base is.
    pub fn base(&self) -> &Path {
        return &self.base;
    }

    /// What:
    /// `fn names_a_workspace_source(&self, path: &Path) -> bool` says whether a prerequisite names a source a tree could have
    /// been built for,
    /// which is a path outside the build base,
    /// the registry and the toolchains.
    /// Why:
    /// A path under the build base is a build output,
    /// so it says nothing about a workspace and may never decide that a tree is abandoned.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const namesAWorkspaceSource = (scopes: SourceScopes, path: string): boolean => !(path === scopes.base || path.startsWith(`${scopes.base}/`)) && !scopes.notAWorkspace.some((f) => path.includes(f));
    /// ```
    fn names_a_workspace_source(
        &self,
        path: &Path,
    ) -> bool {
        // What: `path.starts_with(&self.base)` compares whole path components, so `/x/build-other` does not start with `/x/build`.
        // Why: A fragment match would read a sibling directory of the base as the base itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (path === scopes.base || path.startsWith(`${scopes.base}/`)) return false;
        // ```
        if path.starts_with(&self.base) {
            return false;
        }
        let text: String = path.display().to_string();
        for fragment in &self.not_a_workspace {
            // What: `text.contains(fragment)` asks whether the fragment appears anywhere in the path, which is how the fixed
            // fragments have always been read.
            // Why: A registry source is named by a path whose middle holds the fragment, whatever the tree root is.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (text.includes(fragment)) return false;
            // ```
            if text.contains(fragment.as_str()) {
                return false;
            }
        }
        return true;
    }
}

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
/// `fn paths_of(listed: &[u8]) -> Vec<PathBuf>` is the paths one rule lists after its colon,
/// every way the bytes can be read.
/// Why:
/// Both producers escape the ASCII space and nothing else,
/// a space inside a path being written as a backslash and a space
/// (rustc `compiler/rustc_interface/src/passes.rs:573-577`,
/// cargo `src/compiler/output_depinfo.rs:16-20`),
/// so a tab or a no-break space inside a path is part of that path,
/// and a reader that cuts the line at every run of whitespace answers a fragment of it that names nothing.
/// A token that ends in a backslash has two readings:
/// the first half of an escaped space, which Cargo's own reader joins to the next token with a space
/// (`src/compiler/fingerprint/dep_info.rs:416-427`),
/// and a path whose own last character is a backslash,
/// which the same bytes spell and which the join turns into a name no file system holds.
/// Both are answered, in that order,
/// and which of them names a file is left to the file system,
/// because a live source read as gone removes a tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathsOf = (listed: Buffer): string[] => {
///   const tokens = listed.toString('latin1').split(' ').filter((t) => t.length > 0);
///   const paths: string[] = [];
///   let index = 0;
///   while (index < tokens.length) {
///     const joined: string[] = [];
///     const fragments: string[] = [];
///     let ambiguous = false;
///     let closed = false;
///     while (index < tokens.length) {
///       const token = tokens[index++];
///       if (token.endsWith('\\')) {
///         ambiguous = true;
///         fragments.push(token);
///         joined.push(token.slice(0, -1));
///         if (index === tokens.length) break;
///         joined.push(' ');
///         continue;
///       }
///       fragments.push(token);
///       joined.push(token);
///       closed = true;
///       break;
///     }
///     if (!closed) break;
///     paths.push(joined.join(''));
///     if (ambiguous) paths.push(...fragments);
///   }
///   return paths;
/// };
/// ```
fn paths_of(listed: &[u8]) -> Vec<PathBuf> {
    let mut tokens: Vec<&[u8]> = Vec::new();
    for token in listed.split(|byte| {
        return *byte == SEPARATOR;
    }) {
        if !token.is_empty() {
            tokens.push(token);
        }
    }
    let mut paths: Vec<PathBuf> = Vec::new();
    let mut index: usize = 0;
    while index < tokens.len() {
        let mut joined: Vec<u8> = Vec::new();
        let mut fragments: Vec<Vec<u8>> = Vec::new();
        let mut ambiguous: bool = false;
        let mut closed: bool = false;
        while index < tokens.len() {
            let token: &[u8] = tokens[index];
            index += 1;
            match token.split_last() {
                Some((byte, before)) if *byte == b'\\' => {
                    // What: `before.to_vec()` with a backslash put back is this token as it was written, which is one reading of
                    // the path it is half of.
                    // Why: A path whose own last character is a backslash is spelled exactly like the first half of a space
                    // escaped with one.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // ambiguous = true; fragments.push(token);
                    // ```
                    ambiguous = true;
                    let mut fragment: Vec<u8> = before.to_vec();
                    fragment.push(b'\\');
                    fragments.push(fragment);
                    joined.extend_from_slice(before);
                    if index == tokens.len() {
                        // What: `closed` stays false here only while the escape has nothing after it.
                        // Why: The read of a file that stopped inside this path leaves a fragment that names nothing, and a
                        // fragment of a path must never decide that a tree is abandoned.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // break;
                        // ```
                        break;
                    }
                    joined.push(SEPARATOR);
                }
                _ => {
                    fragments.push(token.to_vec());
                    joined.extend_from_slice(token);
                    closed = true;
                    break;
                }
            }
        }
        if !closed {
            return paths;
        }
        // What: `OsString::from_vec` keeps the bytes as they are,
        // so a name that is not UTF-8 is the name the file system holds rather than a replacement character.
        // Why: A path read through a lossy conversion names no file, so an existing source would look gone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // paths.push(joined.join(''));
        // ```
        paths.push(PathBuf::from(OsString::from_vec(joined)));
        if ambiguous {
            // What: `fragments` is the other reading of the same bytes: each token kept as it was written, backslashes and all,
            // so a path whose own last character is a backslash is named by the first of them.
            // Why: The joined reading names a file no file system holds for such a path, and a live source read as gone removes a
            // tree (Medium 2 of the alpha.20 read).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // paths.push(...fragments);
            // ```
            for fragment in fragments {
                paths.push(PathBuf::from(OsString::from_vec(fragment)));
            }
        }
    }
    return paths;
}

/// What:
/// `fn paths_a_rule_lists(line: &[u8]) -> Vec<PathBuf>` is the paths one line of a dependency-information file lists after its
/// rule's colon.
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
/// function pathsARuleLists(line: Buffer): string[]
/// ```
fn paths_a_rule_lists(line: &[u8]) -> Vec<PathBuf> {
    // What: `line.iter().position(|byte| *byte != b' ' && *byte != b'\t')` skips the spaces before a rule's head.
    // Why: A rule is written at the start of its line, and a comment is recognised before anything else is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const from = line.findIndex((b) => b !== 0x20 && b !== 0x09);
    // ```
    let Some(from) = line
        .iter()
        .position(|byte| {
            return *byte != SEPARATOR && *byte != b'\t';
        })
    else {
        return Vec::new();
    };
    if line[from] == b'#' {
        return Vec::new();
    }
    // What: `line.windows(2).position(|pair| pair == RULE_HEAD_AND_PREREQUISITES)` is where the colon and the space that end a
    // head are, and nothing means the line names a head and lists nothing.
    // Why: Only the text after that pair is a prerequisite, and a head may itself hold a colon (a path with one in it).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = line.findIndex((_, i) => line[i] === 0x3a && line[i + 1] === 0x20);
    // if (at < 0) return [];
    // ```
    let Some(at) = line
        .windows(RULE_HEAD_AND_PREREQUISITES.len())
        .position(|pair| {
            return pair == RULE_HEAD_AND_PREREQUISITES;
        })
    else {
        return Vec::new();
    };
    return paths_of(&line[at + RULE_HEAD_AND_PREREQUISITES.len()..]);
}

/// What:
/// `fn lines_of(text: &[u8]) -> Vec<&[u8]>` is a file's text cut into lines,
/// with the carriage return of a Windows line ending taken off.
/// Why:
/// A rule is a line,
/// and both producers' files are read here as bytes so that a name that is not UTF-8 stays the name it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const linesOf = (text: Buffer): Buffer[] => text.toString('latin1').split('\n').map((line) => Buffer.from(line.endsWith('\r') ? line.slice(0, -1) : line, 'latin1'));
/// ```
fn lines_of(text: &[u8]) -> Vec<&[u8]> {
    let mut lines: Vec<&[u8]> = Vec::new();
    for line in text.split(|byte| {
        return *byte == b'\n';
    }) {
        match line.split_last() {
            Some((b'\r', before)) => lines.push(before),
            _ => lines.push(line),
        }
    }
    return lines;
}

/// What:
/// `fn leads_in(tree: &Path, scopes: &SourceScopes, dependency_file: &Path) -> Vec<PathBuf>` is every path a rule of a
/// dependency-information file lists that names a source outside the tree,
/// the build base,
/// the registry,
/// git and the toolchains.
/// Why:
/// Each is a lead to the workspace the tree was built for,
/// and the read of the file waits on nothing:
/// a dependency-information file is a name inside a build tree,
/// so a pipe or a device at it must not hold the pass,
/// and the first bytes are all a lead is read from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leadsIn(tree: string, scopes: SourceScopes, dependencyFile: string): string[]
/// ```
fn leads_in(
    tree: &Path,
    scopes: &SourceScopes,
    dependency_file: &Path,
) -> Vec<PathBuf> {
    let Ok(buffer) = read_small_bytes(dependency_file, LEAD_BYTES) else {
        return Vec::new();
    };
    // What: `buffer.len() < LEAD_BYTES` says whether the whole file was read.
    // Why: A read that filled the buffer may have cut its last rule in two, and half a rule names nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const whole = buffer.length < LEAD_BYTES;
    // ```
    let whole: bool = buffer.len() < LEAD_BYTES;
    // What: `text` is the buffer cut back to the last whole line, or to the last space when it holds no line ending at all.
    // Why: A rule cut in two is not a rule, and the tokens before it are whole ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = whole ? buffer : buffer.slice(0, buffer.lastIndexOf('\n') + 1 || buffer.lastIndexOf(' '));
    // ```
    let text: &[u8] = if whole {
        &buffer
    } else {
        match buffer.iter().rposition(|byte| {
            return *byte == b'\n';
        }) {
            Some(end) => &buffer[..=end],
            None => match buffer.iter().rposition(|byte| {
                return *byte == SEPARATOR;
            }) {
                Some(end) => &buffer[..end],
                None => &[],
            },
        }
    };
    let mut leads: Vec<PathBuf> = Vec::new();
    for line in lines_of(text) {
        for path in paths_a_rule_lists(line) {
            // What: `path.has_root()` asks whether the path starts at the file system's root, which is the one spelling a
            // prerequisite of a rule has; a relative one is a name inside the tree's own output and names no workspace.
            // Why: Only an absolute path can be checked against the file system from anywhere.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!path.startsWith('/') || path.startsWith(`${tree}/`)) continue;
            // ```
            if !path.has_root() || path.starts_with(tree) {
                continue;
            }
            if !scopes.names_a_workspace_source(&path) {
                continue;
            }
            leads.push(path);
        }
    }
    return leads;
}

/// What:
/// `fn lead_files(tree: &Path) -> Vec<PathBuf>` is the dependency-information files of a tree a lead is read from,
/// in one order.
/// Why:
/// A lead is read from the first bytes of each of them,
/// and the order must not be the file system's:
/// two files of one directory came back in different orders on this host (`doc/directory-listing-order.md`),
/// and a pass whose verdict turned on which came first would answer differently on the same tree
/// (Medium 3 of the alpha.20 read).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leadFiles = (tree: string): string[] => profileDirsOf(tree).flatMap((profile) => [...buildOuts(profile), ...deps(profile)]).sort().slice(0, LEAD_FILES);
/// ```
fn lead_files(tree: &Path) -> Vec<PathBuf> {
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
    files.sort();
    files.truncate(LEAD_FILES);
    return files;
}

/// What:
/// `fn ledger_of(tree: &Tree) -> Option<PathBuf>` is the workspace root the ledger names,
/// when the ledger is this tree's own record.
/// Why:
/// A keyed folder's own name is the key of the workspace it was made for
/// (`workspace_key`),
/// so a ledger whose root hashes to another key was written for another workspace and says nothing about this folder
/// (Low 3 of the alpha.20 read).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ledgerOf = (tree: Tree): string | undefined => {
///   const root = readLedger(tree.path);
///   if (root === undefined) return undefined;
///   if (tree.kind.layout !== 'keyed') return root;
///   const [shard, key] = workspaceKey(root);
///   return basename(dirname(tree.path)) === key && basename(dirname(dirname(tree.path))) === shard ? root : undefined;
/// };
/// ```
fn ledger_of(tree: &Tree) -> Option<PathBuf> {
    let root: PathBuf = read_ledger(&tree.path)?;
    match &tree.kind {
        TreeKind::Legacy => {
            // What: A tree of Cargo's own template is named by a hash of a configuration, never by a workspace key.
            // Why: A ledger in one is the record of whatever wrote it, and there is nothing in the name to check it against.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return root;
            // ```
            return Some(root);
        }
        TreeKind::Keyed(_) => {
            let (shard, key) = workspace_key(&root);
            // What: `tree.path` is `<base>/toolchain/<toolchain>/<shard>/<key>`, so the folder itself carries the key and its parent
            // carries the shard.
            // Why: Those two names are what the shadow computed from the workspace root, and a ledger of another workspace cannot
            // match them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const sharded = dirname(tree.path);
            // ```
            let sharded: &Path = tree.path.parent()?;
            return if name_of(&tree.path) == key && name_of(sharded) == shard {
                Some(root)
            } else {
                None
            };
        }
    }
}

/// What:
/// `pub fn workspace_of(tree: &Tree, scopes: &SourceScopes) -> Workspace` says which workspace a tree was built for.
/// Why:
/// The ledger is authoritative;
/// the dependency information is a lead;
/// otherwise nothing identifies the tree.
/// Every lead of the tree is read,
/// and one that exists keeps the tree,
/// because a tree whose first file lists a source that is gone and whose second lists one that is there is a live tree
/// (Medium 3 of the alpha.20 read).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function workspaceOf(tree: Tree, scopes: SourceScopes): Workspace
/// ```
pub fn workspace_of(
    tree: &Tree,
    scopes: &SourceScopes,
) -> Workspace {
    if let Some(root) = ledger_of(tree) {
        return Workspace::Known(root);
    }
    let mut unheld: Option<(PathBuf, PathBuf)> = None;
    for file in lead_files(&tree.path) {
        for source in leads_in(&tree.path, scopes, &file) {
            // What: `!missing(&source)` keeps the tree for a source that is there or cannot be shown to be gone.
            // Why: A lead is the only evidence a tree from before the ledger has, and a live source read as gone removes a tree.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!missing(source)) return { lead: { source, file } };
            // if (unheld === undefined) unheld = { source, file };
            // ```
            if !missing(&source) {
                return Workspace::Lead {
                    source,
                    file,
                };
            }
            if unheld.is_none() {
                unheld = Some((source, file.clone()));
            }
        }
    }
    return match unheld {
        Some((source, file)) => Workspace::Lead {
            source,
            file,
        },
        None => Workspace::Unidentified,
    };
}

/// The tests of what a tree's dependency information names.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_build_trees_tests.rs"]
mod lean_build_trees_tests;
