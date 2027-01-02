//! What:
//!  Reads a hit's language,
//!  finds the function with its checksum in the committer's own tree,
//!  and words the one sentence a person reads for one copied body.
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
/// The five-line floor and the counted-path language the commit check shares with the service's index.
/// Why:
///  One floor and one path rule keep the note and the index naming the same functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FEWEST_CODE_LINES, language_of_source_path } from './what-counts-as-a-copied-function.ts';
/// ```
use crate::the_background_commit_helper::after_commit_work_of_the_service::what_counts_as_a_copied_function::{
    FEWEST_CODE_LINES,
    language_of_source_path,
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
///  How many paths one message names before it leaves the rest out,
///  which this crate's printed refusals and slot reports share.
/// Why:
///  One copied body can stand in dozens of files,
///  and a line that listed every one of them would be unreadable,
///  so the place list uses the package's own bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SHARED_PATHS_NAMED } from '@monochromatic-dev/waits-logs-and-checksums';
/// ```
use monochromatic_waits_logs_and_checksums::lines_printed_for_the_person::how_many_paths_a_message_names::SHARED_PATHS_NAMED;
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
    let language = language_of_source_path(path)?;
    let bytes = tree_bytes(path, root, changed, changed_paths)?;
    let found = function_with_checksum(bytes.as_ref(), language, checksum)?;
    return Some((found.name, found.first_line));
}

/// What:
///  One place a copied body stands,
///  carrying its path bytes,
///  the function's name there and its first line.
/// Why:
///  A sentence names each place with the same three values,
///  and the places outlive the index records they came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NamedPlace = { path: Uint8Array; name: string; line: number };
/// ```
pub(crate) struct NamedPlace {
    /// The place's repository-relative path as raw bytes.
    pub(crate) path: Vec<u8>,
    /// The name of the function at that place.
    pub(crate) name: String,
    /// The one-based line where that function starts.
    pub(crate) line: usize,
}

/// What:
///  One place written as `` `name` in path:line ``.
///  `String` owns the text because the sentence joins it with the other places.
/// Why:
///  Every place in one sentence is written the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placeWords = (place: NamedPlace) => `\`${place.name}\` in ${display(place.path)}:${place.line}`;
/// ```
fn place_words(place: &NamedPlace) -> String {
    let path: String = String::from_utf8_lossy(place.path.as_slice()).into_owned();
    return format!("`{}` in {path}:{}", place.name, place.line);
}

/// What:
///  The one sentence naming a copied body at its new places first and where it stood before last,
///  and what the person can do.
///  `String` owns the built sentence because it outlives the borrowed places.
/// Why:
///  One wording serves every note,
///  a place list longer than `SHARED_PATHS_NAMED` is shortened with no number,
///  and a body that stood nowhere before does not offer "the one that is there".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copySentence = (newPlaces: NamedPlace[], oldPlaces: NamedPlace[]): string => {
///   const places = [...newPlaces, ...oldPlaces];
///   const shown = places.slice(0, SHARED_PATHS_NAMED);
///   const others = shown.slice(1).map(placeWords);
///   const listed = places.length > shown.length ? `${others.join(', ')} and more` : joinWithAnd(others);
///   const advice = oldPlaces.length === 0 ? 'Use one of them, or move it into a package both use.' : 'Use the one that is there, or move it into a package both use.';
///   return `${placeWords(shown[0])} is the same, word for word, as ${listed}. ${advice}`;
/// };
/// ```
pub(crate) fn copy_sentence(
    new_places: &[NamedPlace],
    old_places: &[NamedPlace],
) -> String {
    // What: the first new place is the subject of the sentence, so a body that stood before is compared against its new place.
    // Why:  a commit always brings at least one new place, and the new places come first.
    let subject: &NamedPlace = &new_places[0];
    // What: the number of places the line shows, at most the package's shared bound.
    // Why:  a body in dozens of files would turn the one line into a list nobody reads.
    let total: usize = new_places.len() + old_places.len();
    let shown_count: usize = SHARED_PATHS_NAMED.min(total);
    // What: the shown places after the subject, written out.
    // Why:  they become the list after `as`.
    let mut others: Vec<String> = Vec::new();
    for place in new_places
        .iter()
        .chain(old_places.iter())
        .skip(1)
        .take(shown_count.saturating_sub(1))
    {
        others.push(place_words(place));
    }
    // What: the places after `as`, joined with commas and the last with ` and `, or ` and more` without a count.
    // Why:  a reader sees every shown place and that the list is shortened.
    let listed: String = if total > shown_count {
        format!("{} and more", others.join(", "))
    } else if others.len() == 1 {
        // What: copy the one other place's text out of the list.
        // Why:  the sentence owns its text.
        others[0].clone()
    } else {
        // What: all but the last other place with commas, then ` and ` and the last.
        // Why:  a person reads the last place as the end of the list.
        let last_index: usize = others.len() - 1;
        format!(
            "{} and {}",
            others[..last_index].join(", "),
            others[last_index]
        )
    };
    // What: the advice says to use the one that is there only when the body stood somewhere before.
    // Why:  with every place new, there is no old one to point at.
    let advice: &str = if old_places.is_empty() {
        "Use one of them, or move it into a package both use."
    } else {
        "Use the one that is there, or move it into a package both use."
    };
    return format!(
        "{} is the same, word for word, as {listed}. {advice}",
        place_words(subject)
    );
}
