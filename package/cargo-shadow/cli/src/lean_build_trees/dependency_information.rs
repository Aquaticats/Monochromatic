//! What:
//! The dependency information a tree left behind,
//! read for a lead to the workspace it was built for.
//! Why:
//! A tree from before the ledger has no record of its workspace,
//! and the only evidence left is the prerequisite list of the rules in its `build/<package>/<unit>/out` files:
//! a lead is a prerequisite and never a rule's head,
//! and a prerequisite under the build base or in the registry names no workspace.
//! The reader is its own file because it is the part a wrong verdict comes from,
//! and because the tree listing is already long.
//! Every dependency-information file of every profile directory is read before a tree is removed on its leads,
//! because the first files of a tree are the oldest units' and a live source can be named by the last one
//! (Medium 1 of the alpha.21 read):
//! a tree whose reader stopped short was removed while a file it never read named a source that exists.
//! Nothing counts the files,
//! and the two bounds the read keeps are on memory and on time:
//! one file longer than `DEPENDENCY_FILE_BYTES` is not read, and a pass past its deadline stops reading.
//! A file either bound leaves unread keeps the tree, and the line that keeps it says which file and why.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function leadsIn(tree: string, scopes: SourceScopes, dependencyFile: string): string[]  // throws when the file could not be read whole
//! export function leadFiles(tree: string): string[]
//! ```

/// The scopes of the pass and the listing of a tree's profile directories they are asked about.
use super::{
    SourceScopes,
    directories_of,
    profile_dirs_of,
};
/// The named read of a file's bytes and the test of a path's extension.
use crate::lean_text::{
    extension_is,
    read_small_bytes,
};
/// The owners of a path and of a name that may not be text.
use std::{
    ffi::OsString,
    fs,
    os::unix::ffi::OsStringExt,
    path::{
        Path,
        PathBuf,
    },
};

/// What:
/// `pub const DEPENDENCY_FILE_BYTES: usize = 4 * 1024 * 1024` is the most one dependency-information file may hold and still be
/// read whole.
/// Why:
/// The whole file has to be read, because a lead the reader never reached is what removed a live tree
/// (Medium 1 of the alpha.21 read),
/// and the bytes still need a bound, because a file of another kind at a `.d` name would otherwise be read until it ends.
/// The bound is thirteen times the largest dependency-information file measured on this account's base
/// (320,950 bytes, in the 647 files of `~/.cargo/build/0a/3bfbb92db6d7c3`, read 2026-11-28),
/// so a file of the shape both producers write is read whole and a tree with one that is not is kept rather than judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEPENDENCY_FILE_BYTES = 4 * 1024 * 1024;
/// ```
pub const DEPENDENCY_FILE_BYTES: usize = 4 * 1024 * 1024;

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
/// the first half of an escaped space,
/// which Cargo's own reader joins to the next token with a space
/// (`src/compiler/fingerprint/dep_info.rs:416-427`),
/// and a path whose own last character is a backslash,
/// which the same bytes spell and which the join turns into a name no file system holds.
/// Both are answered,
/// in that order,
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
/// `pub(super) fn leads_in(tree: &Path, scopes: &SourceScopes, dependency_file: &Path) -> Result<Vec<PathBuf>, String>` is every path a
/// rule of a
/// dependency-information file lists that names a source outside the tree,
/// the build base,
/// the registry,
/// git and the toolchains.
/// Why:
/// Each is a lead to the workspace the tree was built for,
/// and the read of the file waits on nothing:
/// a dependency-information file is a name inside a build tree,
/// so a pipe or a device at it must not hold the pass,
/// and the whole file is read, because a rule the reader never reached is a lead it never weighed.
/// `Err` is the reason the file could not be read whole,
/// and a tree with one such file is kept rather than judged on the leads the other files name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leadsIn(tree: string, scopes: SourceScopes, dependencyFile: string): string[]  // throws when unread
/// ```
pub(super) fn leads_in(
    tree: &Path,
    scopes: &SourceScopes,
    dependency_file: &Path,
) -> Result<Vec<PathBuf>, String> {
    // What: `DEPENDENCY_FILE_BYTES.saturating_add(1)` asks for one byte past the bound, so a file longer than the bound answers as
    // longer instead of being read as a file that ends there.
    // Why: A prefix of a file is not the file: the rules after the cut are exactly the leads a cut reader misses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buffer = readSmallBytes(dependencyFile, DEPENDENCY_FILE_BYTES + 1);
    // if (buffer.length > DEPENDENCY_FILE_BYTES) throw new Error(`longer than ${DEPENDENCY_FILE_BYTES} bytes`);
    // ```
    let buffer: Vec<u8> = match read_small_bytes(dependency_file, DEPENDENCY_FILE_BYTES.saturating_add(1)) {
        Ok(bytes) => bytes,
        Err(error) => return Err(error.to_string()),
    };
    if buffer.len() > DEPENDENCY_FILE_BYTES {
        return Err(format!(
            "it is longer than the {DEPENDENCY_FILE_BYTES} bytes one dependency-information file may hold and be read whole"
        ));
    }
    let text: &[u8] = &buffer;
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
    return Ok(leads);
}

/// What:
/// `pub(super) fn lead_files(tree: &Path) -> Vec<PathBuf>` is every dependency-information file of every profile directory of a
/// tree, in one order.
/// Why:
/// Every one of them is read before a tree is removed on its leads,
/// because a live source named by a file the reader never reached is exactly the case that removed a live tree
/// (Medium 1 of the alpha.21 read):
/// the first files of a tree are the oldest units', and a tree built again in another workspace has its newer units' sources
/// in the files that sort last.
/// Nothing counts them:
/// the bounds are one file's bytes and the pass's own deadline,
/// and either of them leaves the tree kept instead of deciding a removal.
/// The order is still sorted, and still not the file system's:
/// two files of one directory came back in different orders on this host (`doc/directory-listing-order.md`),
/// and one sorted order is the one a person can check a pass against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leadFiles = (tree: string): string[] => profileDirsOf(tree).flatMap((profile) => [...buildOuts(profile), ...deps(profile)]).sort();
/// ```
pub(super) fn lead_files(tree: &Path) -> Vec<PathBuf> {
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
        }
        if let Ok(entries) = fs::read_dir(profile.join("deps")) {
            for entry in entries.flatten() {
                if extension_is(&entry.path(), "d") {
                    files.push(entry.path());
                }
            }
        }
    }
    files.sort();
    return files;
}
