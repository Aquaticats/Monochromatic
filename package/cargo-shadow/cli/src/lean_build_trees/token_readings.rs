//! What:
//! The tokens one prerequisite of a dependency-information file is written as,
//! and every way those bytes can be read.
//! Why:
//! The readings are not the same evidence,
//! and taking a piece of a path for a source removed a tree nothing identifies
//! (High 1 of the second-pass read of `0.1.5-alpha.24`).
//! It sits in a file of its own because `src/lean_build_trees/dependency_information.rs` has no code line left (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Prerequisite = { written?: string; compiler_readings: string[]; fragments: string[] }
//! export const pathsOf = (listed: Buffer): Prerequisite[]
//! ```

/// The owners of a path and of a name that may not be text.
use std::{
    ffi::OsString,
    os::unix::ffi::OsStringExt,
    path::PathBuf,
};

/// The one byte both producers use to separate prerequisites,
/// and the one they escape with a backslash.
use super::dependency_information::SEPARATOR;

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
pub(super) struct Prerequisite {
    /// The path the producer wrote,
    /// and `None` for a rule whose bytes end inside an escape.
    pub(super) written: Option<PathBuf>,
    /// The whole paths the same bytes name under a C compiler's escaping.
    pub(super) compiler_readings: Vec<PathBuf>,
    /// The tokens the bytes break into at an escaped space,
    /// each as it was written.
    pub(super) fragments: Vec<PathBuf>,
}

/// What:
/// `pub(super) fn paths_of(listed: &[u8]) -> Vec<Prerequisite>` is the prerequisites one rule lists after its colon,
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
pub(super) fn paths_of(listed: &[u8]) -> Vec<Prerequisite> {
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
/// `fn path_readings(tokens: &[Vec<u8>]) -> Vec<PathBuf>` is each token a rule broke into,
/// as a path.
/// Why:
/// A token read through a lossy conversion names no file,
/// and one of these is answered only when a file is there.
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
/// and every backslash that stands directly before a space or a tab is written twice
/// (`libcpp/mkdeps.cc:131-186`,
/// `munge`,
/// of GCC at `d2ad1dba8cb9d4f2a6a585bf3abca6502300c393`;
/// `clang/lib/Basic/MakeSupport.cpp:14-38`,
/// `quoteMakeTarget`,
/// of LLVM at `2768887e5a7482cc8e372ffcbda7a64137076539`,
/// whose own comment at `:66-82` spells the escaping out:
/// the folder `a\ b` is written `a\\\ b`).
/// The space after such a run is escaped as well,
/// so the run a reader of the joined bytes sees holds two backslashes for every backslash of the name,
/// and a space follows it:
/// the run is halved and the space stays.
/// rustc and cargo escape the space alone,
/// so a path that holds one of those characters is written two ways by the two kinds of producer,
/// and a reader that understood one of them answered a name no file system holds for the other.
/// The bytes as written stay the first reading,
/// so a rustc path that really holds `$$` is still named.
///
/// In TS you'd write (pseudocode):
/// const cReadings = (written:
/// Buffer):
/// Buffer[] => { const out:
/// number[] = [];
/// let changed = false;
/// let i = 0;
/// while (i < written.length) { const c = written[i];
/// if (c === 0x24 && written[i + 1] === 0x24) { out.push(0x24);
/// i += 2;
/// changed = true;
/// continue;
/// } if (c === 0x5c && written[i + 1] === 0x23) { out.push(0x23);
/// i += 2;
/// changed = true;
/// continue;
/// } if (c === 0x5c && written[i + 1] === 0x09) { out.push(0x09);
/// i += 2;
/// changed = true;
/// continue;
/// } if (c === 0x5c) { let run = 0;
/// while (written[i + run] === 0x5c) run += 1;
/// if (run % 2 === 0 && written[i + run] === 0x20) { for (let k = 0;
/// k < run / 2;
/// k += 1) out.push(0x5c);
/// out.push(0x20);
/// i += run + 1;
/// changed = true;
/// continue;
/// } } out.push(c);
/// i += 1;
/// } return changed ?
/// [Buffer.from(out)] :
/// [];
/// };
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
            // What: a run of an even number of backslashes that a space follows is half as many backslashes and the space.
            // Why: a C compiler writes each backslash directly before a space twice and then escapes the space, so a folder named
            // `a\ b` is written `a\\\ b` and the joined reading of those bytes holds two backslashes before the space, while the
            // path the file system holds has one. The bytes as written stay the first reading.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (c === 0x5c) { let run = 0; while (written[i + run] === 0x5c) run += 1; if (run % 2 === 0 && written[i + run] === 0x20) { push run/2 backslashes and a space; i += run + 1; changed = true; continue; } }
            // ```
            _ if byte == b'\\' => {
                let run: usize = written[index..]
                    .iter()
                    .take_while(|found| {
                        return **found == b'\\';
                    })
                    .count();
                if run % 2 == 0 && written.get(index + run) == Some(&SEPARATOR) {
                    reading.extend(std::iter::repeat_n(b'\\', run / 2));
                    reading.push(SEPARATOR);
                    index += run + 1;
                    changed = true;
                    continue;
                }
                reading.push(byte);
                index += 1;
            }
            _ => {
                reading.push(byte);
                index += 1;
            }
        }
    }
    return if changed { vec![reading] } else { Vec::new() };
}

/// The tests of the three readings.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "token_readings_tests.rs"]
mod token_readings_tests;
