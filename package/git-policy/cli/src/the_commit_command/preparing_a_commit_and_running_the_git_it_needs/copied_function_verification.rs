//! What:
//!  Reads a hit's language,
//!  finds the function with its checksum in the committer's own tree,
//!  and words the sentence a person reads for one copy.
//! Why:
//!  An index may name a place that stands only on another branch or has changed since;
//!  checking the file in the committer's tree before naming it keeps the note true.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const found = functionWithChecksum(bytes, languageOfPath(path), checksum);
//! const sentence = copySentence(incoming, placePath, found);
//! ```

/// What:
///  The scanner's function record and its two languages.
/// Why:
///  Verification scans the hit file with the same scanner that made the index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { functionsIn, type Function as FunctionRecord, type Language } from 'monochromatic-copied-functions';
/// ```
use monochromatic_copied_functions::{
    Function,
    Language,
    functions_in,
};
/// What:
///  The shared byte-level path helper that turns raw Git path bytes into a filesystem name.
/// Why:
///  A hit path arrives as bytes from the index,
///  and only this helper builds the name the platform takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { os_from_path_bytes } from '@monochromatic-dev/waits-logs-and-checksums';
/// ```
use monochromatic_waits_logs_and_checksums::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes;
/// What:
///  The plain-file reader that opens without blocking,
///  refuses a link or pipe,
///  and stops at the caller's byte bound.
/// Why:
///  A hit file is read from the worktree and another process can replace it with a pipe,
///  so the read goes through the one plain-file reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readPlainFile } from '@monochromatic-dev/waits-logs-and-checksums';
/// ```
use monochromatic_waits_logs_and_checksums::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file;
/// What:
///  The largest file the program accepts.
/// Why:
///  A hit file larger than any file the program reads is left unnamed rather than read whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_FIXED_BYTES } from '@monochromatic-dev/waits-logs-and-checksums';
/// ```
use monochromatic_waits_logs_and_checksums::the_largest_fixed_file_the_wrapper_accepts::max_fixed_bytes::MAX_FIXED_BYTES;
/// What:
///  The ordered set of paths changed by this commit,
///  including deletions.
/// Why:
///  A path that this commit deletes is absent from the committer's tree even if the worktree still holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BTreeSet } from './sorted-set.ts';
/// ```
use std::collections::BTreeSet;
/// What:
///  The shared immutable byte list a candidate's content is held in.
/// Why:
///  The changed files' new bytes are already in memory and need no file open for verification.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rc } from './shared-handle.ts';
/// ```
use std::rc::Rc;
/// What:
///  A borrowed filesystem path.
/// Why:
///  The repository root is borrowed from the invocation's capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// What:
///  The fewest code lines a function needs to count,
///  as the decision sets it for the commit check.
///  The commit note and its hit check share this one value,
///  as the service's index of `main` uses the same five-line floor.
/// Why:
///  Shorter helpers are not the copies the note is about,
///  and two sides that counted different floors would disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FEWEST_CODE_LINES = 5;
/// ```
pub(super) const FEWEST_CODE_LINES: usize = 5;

/// What:
///  The language of a path by its extension,
///  or nothing for another file.
///  `Option<Language>` is one language or nothing.
/// Why:
///  Only `.rs` and `.ts` files are scanned,
///  both for the commit's input and for a hit's check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const languageOfPath = (path: Uint8Array): Language | undefined => path.endsWith('.rs') ? 'rust' : path.endsWith('.ts') ? 'typescript' : undefined;
/// ```
pub(crate) fn language_of_path(path: &[u8]) -> Option<Language> {
    if path.ends_with(b".rs") {
        return Some(Language::Rust);
    }
    if path.ends_with(b".ts") {
        return Some(Language::TypeScript);
    }
    return None;
}

/// What:
///  The first function in `bytes` whose body checksum equals `checksum`,
///  or nothing.
///  `Option<Function>` is the present record or nothing.
/// Why:
///  A hit is named only when the committer's own file really holds a function with that body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function functionWithChecksum(bytes: Uint8Array, language: Language, checksum: bigint): FunctionRecord | undefined
/// ```
fn function_with_checksum(
    bytes: &[u8],
    language: Language,
    checksum: u64,
) -> Option<Function> {
    for found in functions_in(bytes, language, FEWEST_CODE_LINES) {
        if found.body_checksum == checksum {
            return Some(found);
        }
    }
    return None;
}

/// What:
///  The bytes of a hit's path in the committer's tree:
///  the commit's new bytes when this commit changes the path,
///  nothing when it deletes it,
///  and otherwise the file standing in the worktree.
///  `Option<Rc<[u8]>>` is the bytes or nothing.
/// Why:
///  The commit's own content is authoritative for a changed path,
///  and an unchanged path needs no Git process to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function treeBytes(path: Uint8Array, root: Path, changed: Map<Uint8Array, Rc<[u8]>>, changedPaths: Set<Uint8Array>): Rc<[u8]> | undefined
/// ```
fn tree_bytes(
    path: &[u8],
    root: &Path,
    changed: &std::collections::BTreeMap<Vec<u8>, Rc<[u8]>>,
    changed_paths: &BTreeSet<Vec<u8>>,
) -> Option<Rc<[u8]>> {
    if let Some(found) = changed.get(path) {
        return Some(Rc::clone(found));
    }
    if changed_paths.contains(path) {
        return None;
    }
    let full = root.join(os_from_path_bytes(path));
    return read_plain_file(full.as_path(), MAX_FIXED_BYTES as u64)
        .ok()
        .map(Rc::from);
}

/// What:
///  The name and first line of the function at `path` in the committer's tree whose checksum is `checksum`,
///  or nothing when that place is not there.
///  `Option<(String, usize)>` is the found name and line or nothing.
/// Why:
///  This is the one check that keeps a place on another branch or an old version out of the note.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function verifiedFunctionAt(path: Uint8Array, checksum: bigint, root: Path, changed: Map<Uint8Array, Rc<[u8]>>, changedPaths: Set<Uint8Array>): [string, number] | undefined
/// ```
pub(crate) fn verified_function_at(
    path: &[u8],
    checksum: u64,
    root: &Path,
    changed: &std::collections::BTreeMap<Vec<u8>, Rc<[u8]>>,
    changed_paths: &BTreeSet<Vec<u8>>,
) -> Option<(String, usize)> {
    let language = language_of_path(path)?;
    let bytes = tree_bytes(path, root, changed, changed_paths)?;
    let found = function_with_checksum(bytes.as_ref(), language, checksum)?;
    return Some((found.name, found.first_line));
}

/// What:
///  The sentence naming both places of one copied function and what the person can do.
///  `String` owns the built sentence because it outlives the borrowed records.
/// Why:
///  One wording serves every note so a reader sees the same advice at every call site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copySentence = (incoming, other) => `\`${incoming.name}\` in ${display(incoming.path)}:${incoming.line} is the same, word for word, as \`${other.name}\` in ${display(other.path)}:${other.line}. Use the one that is there, or move it into a package both use.`;
/// ```
pub(crate) fn copy_sentence(
    incoming_path: &[u8],
    incoming_name: &str,
    incoming_line: usize,
    other_path: &[u8],
    other_name: &str,
    other_line: usize,
) -> String {
    let from: String = String::from_utf8_lossy(incoming_path).into_owned();
    let to: String = String::from_utf8_lossy(other_path).into_owned();
    return format!(
        "`{incoming_name}` in {from}:{incoming_line} is the same, word for word, as `{other_name}` in {to}:{other_line}. Use the one that is there, or move it into a package both use."
    );
}
