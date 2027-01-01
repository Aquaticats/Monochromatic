//! What:
//!  The lines a shelf's index opens with,
//!  the sentence a crate root gives a level,
//!  and the child lines a move writes into shelf indexes.
//! Why:
//!  A crate root's declaration,
//!  a shelf's new index and an existing shelf's child list all read the group record's sentences and order.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-the-top-docs-of-a-shelf.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { docLinesOf, levelSentence, shelfTexts } from './native-source-folder-move-the-top-docs-of-a-shelf.ts';
//! ```

/// Import the UTF-16 slice and length helpers.
use crate::module_index_text_units::{
    js_slice,
    slice_from_unit,
    utf16_len,
};
/// Import the shared placement,
/// group and refusal records.
use crate::source_move_index_types::{
    LIBRARY_SENTENCE_PREFIX,
    LIBRARY_SENTENCE_SUFFIX,
};
/// What:
///  `FilePlacement` is one placed file's source,
///  target folder,
///  module and shelf.
///  Its sibling `PlacementAnswer` holds every placement of one read.
/// Why:
///  the shelf's top docs sentence reads the placement's shelf and target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placement: FilePlacement = answer.placements[0];
/// ```
use crate::source_placement::FilePlacement;
/// What:
///  `TheGroupOfEachTargetFolder` is the recorded group of every target folder a move writes to.
///  Its sibling `FilePlacement` carries one file's shelf rather than each folder's group.
/// Why:
///  a shelf's doc sentence names its group from that record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const group: TheGroupOfEachTargetFolder = { ... };
/// ```
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;

/// Split one sentence at every comma or colon followed by whitespace.
fn sentence_parts(sentence: &str) -> Vec<String> {
    // The parts found so far.
    let mut parts: Vec<String> = Vec::new();
    // The byte position the next part starts at.
    let mut start: usize = 0;
    let characters: Vec<(usize, char)> = sentence.char_indices().collect();
    // The index in the character list being read.
    let mut at: usize = 0;
    while at < characters.len() {
        let (byte_at, character): (usize, char) = characters[at];
        let ends_clause: bool = character == ',' || character == ':';
        if !ends_clause {
            at += 1;
            continue;
        }
        let mut end: usize = at + 1;
        while end < characters.len() && characters[end].1.is_whitespace() {
            end += 1;
        }
        if end == at + 1 {
            at += 1;
            continue;
        }
        let part: &str = &sentence[start..byte_at + character.len_utf8()];
        if !part.is_empty() {
            parts.push(part.to_string());
        }
        start = if end < characters.len() {
            characters[end].0
        } else {
            sentence.len()
        };
        at = end;
    }
    let rest: &str = &sentence[start..];
    if !rest.is_empty() {
        parts.push(rest.to_string());
    }
    return parts;
}

/// The last space position at or before one UTF-16 unit position.
fn last_space_at_or_before(
    text: &str,
    limit: usize,
) -> isize {
    let units: Vec<u16> = text.encode_utf16().collect();
    if units.is_empty() {
        return -1;
    }
    let start: usize = if limit < units.len() {
        limit
    } else {
        units.len() - 1
    };
    // The space position walked back from the limit.
    let mut at: isize = isize::try_from(start).expect("unit position fits in isize");
    while at >= 0 {
        let index: usize = usize::try_from(at).expect("backward position is non-negative");
        if units[index] == u16::from(b' ') {
            return at;
        }
        at -= 1;
    }
    return -1;
}

/// One long sentence as the `///` lines the crate root writes it on,
/// each break at a comma or a colon.
pub fn doc_lines_of(
    sentence: &str,
    limit: usize,
) -> Vec<String> {
    let parts: Vec<String> = sentence_parts(sentence);
    // The lines written so far.
    let mut lines: Vec<String> = Vec::new();
    // The line being filled.
    let mut line: String = String::new();
    for part in parts {
        let joined: String = if line.is_empty() {
            part.clone()
        } else {
            format!("{line} {part}")
        };
        if utf16_len(&joined) <= limit {
            line = joined;
            continue;
        }
        if !line.is_empty() {
            lines.push(line);
        }
        let mut rest: String = part;
        while utf16_len(&rest) > limit {
            let at: isize = last_space_at_or_before(&rest, limit);
            if at <= 0 {
                break;
            }
            let at_text: isize = at;
            lines.push(js_slice(&rest, 0, at_text));
            rest = slice_from_unit(&rest, usize::try_from(at + 1).expect("space position fits"));
        }
        line = rest;
    }
    if !line.is_empty() {
        lines.push(line);
    }
    return lines;
}

/// The one sentence the crate root gives a level it declares,
/// or an empty text when no file gives it one.
pub fn level_sentence(
    placement: &FilePlacement,
    name: &str,
    group: &TheGroupOfEachTargetFolder,
) -> String {
    if let Some(shelf) = group.shelves.get(name) {
        return shelf.purpose.clone();
    }
    if let Some(library) = group.libraries.get(&placement.crate_name)
        && library.spelled_as == name
    {
        return format!("{LIBRARY_SENTENCE_PREFIX}{name}{LIBRARY_SENTENCE_SUFFIX}");
    }
    return String::new();
}
