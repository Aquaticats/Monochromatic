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
//! one file longer than `DEPENDENCY_FILE_BYTES` is not read,
//! and a pass past its deadline stops reading.
//! A file either bound leaves unread keeps the tree,
//! and the line that keeps it says which file and why.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function leadsIn(tree: string, scopes: SourceScopes, dependencyFile: string): string[]  // throws when the file could not be read whole
//! export function leadFiles(tree: string): string[]
//! ```

/// The scopes of the pass and the listing of a tree's profile directories they are asked about,
/// and the answer a folder this pass could not list gives.
use super::{
    NotRead,
    SourceScopes,
    directories_read,
    entries_of,
    profile_dirs_read,
};
/// The names read of a path's extension
/// and the answer to whether a path is still there.
use crate::lean_identity::missing;
/// The named read of a file's bytes and the test of a path's extension.
use crate::lean_text::{
    extension_is,
    read_small_bytes,
};
/// The owners of a path and of a name that may not be text,
/// and the file system the stamp of a file is read from.
use std::{
    ffi::OsString,
    fs,
    io,
    os::unix::{
        ffi::OsStringExt,
        fs::MetadataExt,
    },
    path::{
        Path,
        PathBuf,
    },
};

/// What:
/// `pub const DEPENDENCY_FILE_BYTES: usize = 4 * 1024 * 1024` is the most one dependency-information file may hold and still be
/// read whole.
/// Why:
/// The whole file has to be read,
/// because a lead the reader never reached is what removed a live tree
/// (Medium 1 of the alpha.21 read),
/// and the bytes still need a bound,
/// because a file of another kind at a `.d` name would otherwise be read until it ends.
/// The bound is thirteen times the largest dependency-information file measured on this account's base
/// (320,950 bytes,
/// in the 647 files of `~/.cargo/build/0a/3bfbb92db6d7c3`,
/// read 2026-11-28),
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
/// `struct Prerequisite` is one prerequisite a rule lists,
/// with every way its bytes can be read.
/// Why:
/// The three kinds of reading are not the same evidence:
/// the path the producer wrote and the whole path a C compiler's escaping gives the same bytes each name a source on their own,
/// while a token the bytes break into at an escaped space may be half of a path,
/// and taking one for a source removed a tree nothing identifies on a name no build listed
/// (High 1 of the second-pass read of `0.1.5-alpha.24`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Prerequisite = { written?: string; compiler_readings: string[]; fragments: string[] };
/// ```
struct Prerequisite {
    /// The path the producer wrote,
    /// and `None` for a rule whose bytes end inside an escape.
    written: Option<PathBuf>,
    /// The whole paths the same bytes name under a C compiler's escaping.
    compiler_readings: Vec<PathBuf>,
    /// The tokens the bytes break into at an escaped space,
    /// each as it was written.
    fragments: Vec<PathBuf>,
}

/// What:
/// `fn paths_of(listed: &[u8]) -> Vec<Prerequisite>` is the prerequisites one rule lists after its colon,
/// each with every way the bytes can be read:
/// the path the producer wrote,
/// the whole paths a C compiler's escaping gives the same bytes,
/// and the tokens the bytes break into where a space was escaped.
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
/// The tokens are kept apart from the two whole readings,
/// because a token that ends in a backslash is either half of an escaped space or a whole path:
/// only a file there says which,
/// and a fragment of a path that names nothing may not decide that a tree is abandoned
/// (High 1 of the second-pass read of `0.1.5-alpha.24`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathsOf = (listed: Buffer): Prerequisite[] => {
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
fn paths_of(listed: &[u8]) -> Vec<Prerequisite> {
    let mut tokens: Vec<&[u8]> = Vec::new();
    for token in listed.split(|byte| {
        return *byte == SEPARATOR;
    }) {
        if !token.is_empty() {
            tokens.push(token);
        }
    }
    let mut paths: Vec<Prerequisite> = Vec::new();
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
            // What: `Prerequisite` is one prerequisite and the readings of its bytes: the path as the producer wrote it when the
            // bytes spell a whole one (`written`, `None` for a rule cut inside an escape), the whole paths a C compiler's escaping
            // gives them (`compiler_readings`), and the tokens they break into at an escaped space (`fragments`).
            // Why: a fragment may be half of a path, so it is kept apart from the two readings that are whole paths and is read as
            // a lead only where a file proves it is one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // type Prerequisite = { written?: string; compiler_readings: string[]; fragments: string[] };
            // ```
            // What: a rule that ends inside an escape still names the tokens it broke into, so each is answered as a fragment.
            // Why: a file whose own last character is a backslash is spelled exactly like the start of an escaped space, and a live
            // one was read as the gone path before it (Low 6 of the second-pass read of `0.1.5-alpha.24`).
            // Nothing after an unfinished escape is read: the rest of the line belongs to that one token.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // paths.push({ compiler_readings: [], fragments: fragments.map((f) => Buffer.from(f).toString('latin1')) });
            // return paths;
            // ```
            paths.push(Prerequisite {
                written: None,
                compiler_readings: Vec::new(),
                fragments: path_readings(&fragments),
            });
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
        let c_native: Vec<Vec<u8>> = c_readings(&joined);
        // What: `written` holds the path the producer wrote, which is the reading every other one is weighed against.
        // Why: a prerequisite is one path, and whether it is absolute is asked of the reading the producer wrote rather than of a
        // fragment of it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const written: string = joined;
        // ```
        let written: PathBuf = PathBuf::from(OsString::from_vec(joined));
        // What: `c_readings(&joined)` adds the reading a C compiler's own escaping gives the same bytes.
        // Why: rustc escapes the space and nothing else, while GCC's `munge` writes `$$` for `$`, `\#` for `#` and a backslash
        // before a tab (`libcpp/mkdeps.cc:132-189` of GCC 15) and clang's `PrintFilename` writes `\#` and `$$`
        // (`clang/lib/Frontend/DependencyFile.cpp:332-343` of clang 20), so one byte string is a path under one producer's escaping
        // and another path under the other's.
        // Both are answered, because a live source read as gone removes a tree
        // (Low 10 of the alpha.21 read).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const reading of cReadings(joined)) compiler_readings.push(reading);
        // ```
        let mut compiler_readings: Vec<PathBuf> = Vec::new();
        for reading in c_native {
            compiler_readings.push(PathBuf::from(OsString::from_vec(reading)));
        }
        // What: `fragments` is the other reading of the same bytes: each token kept as it was written, backslashes and all,
        // so a path whose own last character is a backslash is named by the first of them.
        // Why: The joined reading names a file no file system holds for such a path, and a live source read as gone removes a
        // tree (Medium 2 of the alpha.20 read).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // paths.push({ written, compiler_readings, fragments: ambiguous ? fragments : [] });
        // ```
        let kept_fragments: Vec<Vec<u8>> = if ambiguous { fragments } else { Vec::new() };
        paths.push(Prerequisite {
            written: Some(written),
            compiler_readings,
            fragments: path_readings(&kept_fragments),
        });
    }
    return paths;
}

/// What:
/// `fn path_readings(tokens: &[Vec<u8>]) -> Vec<PathBuf>` is each token a rule broke into, as a path.
/// Why:
/// A token read through a lossy conversion names no file, and one of these is answered only when a file is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathReadings = (tokens: Buffer[]): string[] => tokens.map((t) => Buffer.from(t).toString('latin1'));
/// ```
fn path_readings(tokens: &[Vec<u8>]) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = Vec::new();
    for token in tokens {
        // What: `OsString::from_vec` keeps the bytes as they are, so a name that is not UTF-8 stays the name the file system holds.
        // Why: the answer is whether a file is there, and a replacement character would name none.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // paths.push(Buffer.from(token).toString('latin1'));
        // ```
        paths.push(PathBuf::from(OsString::from_vec(token.clone())));
    }
    return paths;
}

/// What:
/// `fn c_readings(written: &[u8]) -> Vec<Vec<u8>>` is the path the bytes name under a C compiler's own escaping,
/// when that is not the path they spell as they are.
/// Why:
/// A C compiler escapes the characters make reads as syntax:
/// `$` is written `$$`,
/// `#` is written `\#`,
/// a tab is written as a backslash and a tab,
/// and a backslash before a space is doubled
/// (`libcpp/mkdeps.cc:132-189` of GCC 15;
/// `clang/lib/Frontend/DependencyFile.cpp:332-343` of clang 20).
/// rustc and cargo escape the space alone,
/// so a path that holds one of those characters is written two ways by the two kinds of producer,
/// and a reader that understood one of them answered a name no file system holds for the other.
/// The bytes as written stay the first reading,
/// so a rustc path that really holds `$$` is still named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cReadings = (written: Buffer): Buffer[] => { const out: number[] = []; let changed = false; for (let i = 0; i < written.length; i += 1) { const c = written[i]; if (c === 0x24 && written[i + 1] === 0x24) { out.push(0x24); i += 1; changed = true; continue; } if (c === 0x5c && written[i + 1] === 0x23) { out.push(0x23); i += 1; changed = true; continue; } if (c === 0x5c && written[i + 1] === 0x09) { out.push(0x09); i += 1; changed = true; continue; } out.push(c); } return changed ? [Buffer.from(out)] : []; };
/// ```
fn c_readings(written: &[u8]) -> Vec<Vec<u8>> {
    let mut reading: Vec<u8> = Vec::with_capacity(written.len());
    let mut changed: bool = false;
    let mut index: usize = 0;
    while index < written.len() {
        let byte: u8 = written[index];
        match written.get(index + 1) {
            Some(b'$') if byte == b'$' => {
                reading.push(b'$');
                index += 2;
                changed = true;
            }
            Some(b'#') if byte == b'\\' => {
                reading.push(b'#');
                index += 2;
                changed = true;
            }
            Some(b'\t') if byte == b'\\' => {
                reading.push(b'\t');
                index += 2;
                changed = true;
            }
            _ => {
                reading.push(byte);
                index += 1;
            }
        }
    }
    return if changed { vec![reading] } else { Vec::new() };
}

/// What:
/// `fn joined_lines(text: &[u8]) -> Vec<Vec<u8>>` is a file's lines with a rule that was broken across lines put back together.
/// Why:
/// Both kinds of producer break a long rule after a space and a backslash
/// (GCC writes `" \\\n"`,
/// `libcpp/mkdeps.cc:395-399`,
/// and clang counts its columns the same way),
/// and a reader that stopped at the line ending never saw the prerequisites after the break
/// (Low 10 of the alpha.21 read).
/// The lines as they are stay a reading of the file,
/// because a rustc prerequisite can end in a backslash and then the break is not one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const joinedLines = (text: Buffer): Buffer[] => { const lines = linesOf(text).map((line) => Buffer.from(line)); const joined: Buffer[] = []; let held: number[] | undefined; for (const line of lines) { const endsWithBackslash = line.length > 0 && line[line.length - 1] === 0x5c; if (held !== undefined) { held.push(...line); } else { held = [...line]; } if (endsWithBackslash) { held.pop(); continue; } joined.push(Buffer.from(held)); held = undefined; } if (held !== undefined) joined.push(Buffer.from(held)); return joined; };
/// ```
fn joined_lines(text: &[u8]) -> Vec<Vec<u8>> {
    let mut joined: Vec<Vec<u8>> = Vec::new();
    let mut held: Option<Vec<u8>> = None;
    for line in lines_of(text) {
        let mut current: Vec<u8> = match held.take() {
            Some(previous) => {
                let mut carried: Vec<u8> = previous;
                carried.extend_from_slice(line);
                carried
            }
            None => line.to_vec(),
        };
        // What: `current.last() == Some(&b'\\')` is the backslash a producer writes at the end of a line it broke.
        // Why: the rule continues on the next line, and the backslash and the line ending are not part of it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (current.length > 0 && current[current.length - 1] === 0x5c) { current.pop(); held = current; continue; }
        // ```
        if current.last() == Some(&b'\\') {
            current.pop();
            held = Some(current);
            continue;
        }
        joined.push(current);
    }
    if let Some(last) = held {
        joined.push(last);
    }
    return joined;
}

/// What:
/// `fn takes_a_fragment_lead(tree: &Path, scopes: &SourceScopes, fragment: &Path, leads: &mut Vec<PathBuf>)` adds a token a rule
/// broke into to the leads,
/// and only when a file is there at it.
/// Why:
/// A token is a piece of a path at one reading of the same bytes,
/// and a piece that names nothing is not a source any build listed:
/// taking one for a source removed a tree nothing identifies at seven days on the leading fragment of an escaped-space path
/// (High 1 of the second-pass read of `0.1.5-alpha.24`).
/// A token a file is there at is the other reading of the same bytes,
/// the path whose own last character is a backslash,
/// so it is kept as a lead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const takeFragmentLead = (fragment: string): void => { if (!fragment.startsWith('/')) return; if (fragment.startsWith(tree)) return; if (!scopes.namesAWorkspaceSource(fragment)) return; if (missing(fragment)) return; leads.push(fragment); };
/// ```
fn takes_a_fragment_lead(
    tree: &Path,
    scopes: &SourceScopes,
    fragment: &Path,
    leads: &mut Vec<PathBuf>,
) {
    // What: `fragment.has_root()` asks whether the token starts at the file system's root.
    // Why: a token of a relative path is a relative name this reader cannot resolve, so it names no lead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!fragment.startsWith('/')) return;
    // ```
    if !fragment.has_root() {
        return;
    }
    if fragment.starts_with(tree) {
        return;
    }
    if !scopes.names_a_workspace_source(fragment) {
        return;
    }
    // What: `missing(fragment)` is true only when the entry at the token's name is confirmed absent.
    // Why: a token whose own last character is a backslash is the leading half of a space-escaped path at the reading every
    // producer wrote, so it is a lead only where a file proves it is a whole path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (missing(fragment)) return;
    // ```
    if missing(fragment) {
        return;
    }
    leads.push(fragment.to_path_buf());
}

/// What:
/// `fn paths_a_rule_lists(line: &[u8]) -> Vec<Prerequisite>` is the paths one line of a dependency-information file lists after its
/// rule's colon,
/// each with every way its bytes can be read.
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
/// function pathsARuleLists(line: Buffer): Prerequisite[]
/// ```
fn paths_a_rule_lists(line: &[u8]) -> Vec<Prerequisite> {
    // What: `line.iter().position(|byte| *byte != b' ' && *byte != b'\t')` skips the spaces before a rule's head.
    // Why: A rule is written at the start of its line, and a comment is recognised before anything else is read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const from = line.findIndex((b) => b !== 0x20 && b !== 0x09);
    // ```
    let Some(from) = line.iter().position(|byte| {
        return *byte != SEPARATOR && *byte != b'\t';
    }) else {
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

/// What one read of a dependency-information file found.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Leads {
    /// The prerequisites that name a source outside the tree and outside this pass's scopes.
    pub leads: Vec<PathBuf>,
    /// Whether a prerequisite named a path that is not absolute.
    /// Why it is kept:
    /// such a path is named against the compiler's directory and this reader cannot resolve it,
    /// so it names no lead here,
    /// and whether a tree's files listed one is what an owner needs to weigh the seven-day bar.
    pub lists_relative_prerequisites: bool,
}

/// `pub(super) fn leads_in(tree: &Path, scopes: &SourceScopes, dependency_file: &Path) -> Result<Leads, String>` is every path a
/// rule of a dependency-information file lists that names a source outside the tree,
/// the build base,
/// the registry,
/// git and the toolchains,
/// and whether one of them named a path that is not absolute.
/// Why:
/// Each is a lead to the workspace the tree was built for,
/// and the read of the file waits on nothing:
/// a dependency-information file is a name inside a build tree,
/// so a pipe or a device at it must not hold the pass,
/// and the whole file is read,
/// because a rule the reader never reached is a lead it never weighed.
/// `Err` is the reason the file could not be read whole,
/// and a tree with one such file is kept rather than judged on the leads the other files name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leadsIn(tree: string, scopes: SourceScopes, dependencyFile: string): string[]  // throws when unread
/// ```
/// What:
/// `fn stamp_of(path: &Path) -> io::Result<(u64, i64, i64)>` is a file's length and modification time,
/// as one value a read compares with the same value read again.
/// Why:
/// A file a build is writing while the pass reads it can end in the middle of a path,
/// and a path read from half a line names nothing or names another file
/// (Low 4 of the alpha.22 read).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stampOf = (path: string): [number, number, number] => { const s = lstatSync(path); return [s.size, s.mtimeMs, 0]; };
/// ```
fn stamp_of(path: &Path) -> io::Result<(u64, i64, i64)> {
    let metadata: fs::Metadata = fs::symlink_metadata(path)?;
    return Ok((metadata.len(), metadata.mtime(), metadata.mtime_nsec()));
}

/// What:
/// `pub(super) fn leads_in(tree: &Path, scopes: &SourceScopes, dependency_file: &Path) -> Result<Leads, String>` is every path a
/// rule of a dependency-information file lists that names a source outside the tree,
/// the build base,
/// the registry,
/// git and the toolchains,
/// and whether one of them named a path that is not absolute.
/// Why:
/// Each is a lead to the workspace the tree was built for,
/// and the read of the file waits on nothing:
/// a dependency-information file is a name inside a build tree,
/// so a pipe or a device at it must not hold the pass,
/// and the whole file is read,
/// because a rule the reader never reached is a lead it never weighed.
/// `Err` is the reason the file could not be read whole,
/// and a tree with one such file is kept rather than judged on the leads the other files name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leadsIn(tree: string, scopes: SourceScopes, dependencyFile: string): Leads  // throws when unread
/// ```
pub(super) fn leads_in(
    tree: &Path,
    scopes: &SourceScopes,
    dependency_file: &Path,
) -> Result<Leads, String> {
    // What: `DEPENDENCY_FILE_BYTES.saturating_add(1)` asks for one byte past the bound, so a file longer than the bound answers as
    // longer instead of being read as a file that ends there.
    // Why: A prefix of a file is not the file: the rules after the cut are exactly the leads a cut reader misses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buffer = readSmallBytes(dependencyFile, DEPENDENCY_FILE_BYTES + 1);
    // if (buffer.length > DEPENDENCY_FILE_BYTES) throw new Error(`longer than ${DEPENDENCY_FILE_BYTES} bytes`);
    // ```
    // What: `stamp_of` is read before the file and again after it, and a file whose length or time moved was not read whole.
    // Why: a build script writing the file while the pass reads it leaves a path cut in the middle, which names nothing or names
    // another file, and the leads of that file were never weighed (Low 4 of the alpha.22 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const before = stampOf(dependencyFile);  // throws when the file cannot be stamped
    // ```
    let before: (u64, i64, i64) = match stamp_of(dependency_file) {
        Ok(found) => found,
        Err(error) => return Err(error.to_string()),
    };
    let buffer: Vec<u8> =
        match read_small_bytes(dependency_file, DEPENDENCY_FILE_BYTES.saturating_add(1)) {
            Ok(bytes) => bytes,
            Err(error) => return Err(error.to_string()),
        };
    // What: `crate::failpoints::change_the_file_during_its_read` appends a byte to a file a control armed for this.
    // Why: the change has to land between the read and the stamp after it, which no test can time from outside.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // changeTheFileDuringItsRead(dependencyFile);
    // ```
    #[cfg(test)]
    crate::failpoints::idle_tree_reads::change_the_file_during_its_read(dependency_file);
    let after: (u64, i64, i64) = match stamp_of(dependency_file) {
        Ok(found) => found,
        Err(error) => return Err(error.to_string()),
    };
    if before != after {
        return Err(String::from(
            "it changed while it was read, so the rules it holds were not read whole",
        ));
    }
    if buffer.len() > DEPENDENCY_FILE_BYTES {
        return Err(format!(
            "it is longer than the {DEPENDENCY_FILE_BYTES} bytes one dependency-information file may hold and be read whole"
        ));
    }
    let text: &[u8] = &buffer;
    // What: the lines as they are and the rules a continuation put back together are both read.
    // Why: one rule broken across lines names no prerequisite at any single line, and a rustc file whose path ends in a backslash must not
    // lose the path it holds (Low 10 of the alpha.21 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const physical = linesOf(text).map((line) => pathsARuleLists(line));
    // const joined = joinedLines(text).map((line) => pathsARuleLists(line));
    // ```
    let mut listed: Vec<Prerequisite> = Vec::new();
    for line in lines_of(text) {
        listed.extend(paths_a_rule_lists(line));
    }
    for line in joined_lines(text) {
        listed.extend(paths_a_rule_lists(&line));
    }
    let mut leads: Vec<PathBuf> = Vec::new();
    let mut lists_relative_prerequisites: bool = false;
    for prerequisite in listed {
        // What: `written` is the path the producer wrote, and it decides whether the prerequisite is relative.
        // Why: the other readings are of the same bytes, and a fragment of an absolute path is a relative name that the rule does
        // not list as a prerequisite.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const written = prerequisite.written;
        // ```
        let Some(written) = prerequisite.written else {
            // What: a rule whose bytes end inside an escape names no whole path, and each token it broke into is answered as a
            // fragment below.
            // Why: that is how a file whose own name ends in a backslash is named, which is the only reading such a line has
            // (Low 6 of the second-pass read of `0.1.5-alpha.24`).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const fragment of prerequisite.fragments) takeFragmentLead(fragment);
            // continue;
            // ```
            for fragment in &prerequisite.fragments {
                takes_a_fragment_lead(tree, scopes, fragment, &mut leads);
            }
            continue;
        };
        // What: `written.has_root()` asks whether the path starts at the file system's root.
        // Why: a relative prerequisite is named against the directory the compiler ran in, and this reader cannot resolve it, so the
        // file's answer says one was listed and no lead is taken from it
        // (Medium 3 of the alpha.22 read).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!written.startsWith('/')) { listsRelativePrerequisites = true; continue; }
        // ```
        if !written.has_root() {
            lists_relative_prerequisites = true;
            continue;
        }
        // What: every whole reading of this prerequisite is answered, and the file system says which of them names a file, and a
        // reading that does not start at the file system's root names no lead.
        // Why: a path that ends in a backslash has two readings, and a C compiler's escaping gives the same bytes another path
        // (Medium 2 of the alpha.20 read and Low 10 of the alpha.21 read).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const path of [written, ...prerequisite.compiler_readings]) { if (!path.startsWith('/')) continue; if (path.startsWith(tree)) continue; if (!scopes.namesAWorkspaceSource(path)) continue; leads.push(path); }
        // ```
        for path in std::iter::once(&written).chain(prerequisite.compiler_readings.iter()) {
            // What: `path.has_root()` asks whether this reading starts at the file system's root, as the reading the producer wrote
            // was asked.
            // Why: a reading that is relative names a path against the compiler's directory, which this reader cannot resolve, so it
            // names no lead either.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!path.startsWith('/')) continue;
            // ```
            if !path.has_root() {
                continue;
            }
            if path.starts_with(tree) {
                continue;
            }
            if !scopes.names_a_workspace_source(path) {
                continue;
            }
            leads.push(path.clone());
        }
        // What: each token the rule broke into is weighed alone, and only a file there makes it a lead.
        // Why: a token that ends in a backslash is the first half of an escaped space or a whole path, and the other reading of
        // the bytes is a fragment that names nothing: taking it for a source removed a tree nothing identifies on a name no build
        // listed (High 1 of the second-pass read of `0.1.5-alpha.24`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const fragment of prerequisite.fragments) takeFragmentLead(fragment);
        // ```
        for fragment in &prerequisite.fragments {
            takes_a_fragment_lead(tree, scopes, fragment, &mut leads);
        }
    }
    return Ok(Leads {
        leads,
        lists_relative_prerequisites,
    });
}

/// What:
/// `pub(super) fn lead_files(tree: &Path) -> Result<Vec<PathBuf>, NotRead>` is every dependency-information file of every profile
/// directory of a tree,
/// in one order,
/// and answers a folder it could not list.
/// Why:
/// Every one of them is read before a tree is removed on its leads,
/// because a live source named by a file the reader never reached is exactly the case that removed a live tree
/// (Medium 1 of the alpha.21 read):
/// the first files of a tree are the oldest units',
/// and a tree built again in another workspace has its newer units' sources in the files that sort last.
/// Nothing counts them:
/// the bounds are one file's bytes and the pass's own deadline,
/// and either of them leaves the tree kept instead of deciding a removal.
/// The order is still sorted,
/// and still not the file system's:
/// two files of one directory came back in different orders on this host (`doc/directory-listing-order.md`),
/// and one sorted order is the one a person can check a pass against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const leadFiles = (tree: string): string[] | NotRead => profileDirsRead(tree).flatMap((profile) => [...buildOuts(profile), ...deps(profile)]).sort();
/// ```
pub(super) fn lead_files(tree: &Path) -> Result<Vec<PathBuf>, NotRead> {
    let mut files: Vec<PathBuf> = Vec::new();
    for profile in profile_dirs_read(tree)? {
        // What: every listing here answers a folder it could not list, and a profile directory with no `build` or no `deps`
        // folder is an empty listing rather than a failure.
        // Why: the files behind a failed listing are files no lead was read for, and a tree whose `deps` folder denies the way
        // was removed on the leads of its other folders (Medium 1 of the alpha.22 read).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const package of directoriesRead(join(profile, 'build'))) { for (const unit of directoriesRead(package)) { for (const entry of entriesOf(join(unit, 'out'))) { if (entry.name.endsWith('.d')) files.push(entry.path); } } }
        // ```
        for package in directories_read(&profile.join("build"))? {
            for unit in directories_read(&package)? {
                for entry in entries_of(&unit.join("out"))? {
                    if extension_is(&entry.path(), "d") {
                        files.push(entry.path());
                    }
                }
            }
        }
        for entry in entries_of(&profile.join("deps"))? {
            if extension_is(&entry.path(), "d") {
                files.push(entry.path());
            }
        }
    }
    files.sort();
    return Ok(files);
}
