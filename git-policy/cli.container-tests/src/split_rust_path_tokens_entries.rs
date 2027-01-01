//! What:
//!  The entries of one `use` brace list,
//!  read from its opening brace to the brace that closes it.
//! Why:
//!  Each entry is a path of its own and inherits the names written before the list,
//!  and a list opened inside a comment must end with that comment.
//!  Captured from `the-crate-split-rounds-left-entries-in-a-brace-list.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { braceListFrom } from './the-crate-split-rounds-left-entries-in-a-brace-list.ts';
//! ```

/// Import the shared non-code piece type and its walk.
use crate::source_placement_code_regions::{
    NonCodePiece,
    non_code_pieces_in,
};
/// Import the path characters and both name-run readers.
use crate::split_rust_path_tokens_characters::{
    ATTRIBUTE_END,
    BLOCK_COMMENT,
    BRACE_CLOSE,
    BRACE_OPEN,
    ENTRY_SEPARATOR,
    GLOB,
    LINE_COMMENT,
    NamesFrom,
    byte_offset_of_unit,
    character_length_at_byte,
    is_name_character_at_byte,
    names_from_bytes,
    unit_offset_of_byte,
};
/// Import the comment-place reader and its kind.
use crate::split_rust_path_tokens_comment_places::{
    CommentHeld,
    CommentKind,
    block_comment_end_of,
    comment_held_at,
    is_the_comments_margin,
};
/// Import JavaScript whitespace trimming for one character.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;
/// Import serde traits for fixture answer records.
use serde::{
    Deserialize,
    Serialize,
};

/// The names each entry of one brace list spells and where the list ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BraceRead = { entries: readonly (readonly string[])[]; end: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BraceRead {
    /// The names of each entry in list order.
    pub entries: Vec<Vec<String>>,
    /// Where the reading of the list ends,
    /// in UTF-16 code units for public calls and bytes for internal calls.
    pub end: usize,
}

/// Where the reading of one list frame stands and the names it has read.
struct ListFrame {
    /// The names written before this list,
    /// which every entry of it follows.
    prefix: Vec<String>,
    /// The names read of the entry under way.
    names: Vec<String>,
    /// The byte place the frame reads from.
    at: usize,
}

/// Skip whitespace,
/// comments and attributes standing at one byte place up to one limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function triviaSkipped({ text, at, limit, comment }): number {
///   while (at < limit) {
///     const character = text.charAt(at);
///     if (character.trim() === '') { at += 1; continue; }
///     if (comment === 'block' && isTheCommentsMargin({ text, at })) { at += 1; continue; }
///     if (text.startsWith('//', at)) {
///       if (comment !== 'none') { at += 2; continue; }
///       const end = text.indexOf('\n', at);
///       at = end === -1 ? limit : Math.min(end, limit);
///       continue;
///     }
///     if (text.startsWith('/*', at)) {
///       const end = blockCommentEndOf({ text, open: at });
///       at = Math.min(end + 2, limit);
///       continue;
///     }
///     if (text.startsWith('#[', at)) {
///       const end = text.indexOf(']', at);
///       at = end === -1 ? limit : Math.min(end + 1, limit);
///       continue;
///     }
///     break;
///   }
///   return at;
/// }
/// ```
fn trivia_skipped_bytes(
    text: &str,
    at: usize,
    limit: usize,
    comment: CommentKind,
) -> usize {
    // The place the reading has reached.
    let mut place: usize = at;
    while place < limit {
        // The character at this place.
        let character: char = match text
            .get(place..)
            .and_then(|rest| return rest.chars().next())
        {
            Some(found) => found,
            None => '\0',
        };
        // The one character as its own slice for JavaScript trimming.
        let own: &str = text
            .get(place..(place + character.len_utf8()))
            .unwrap_or_default();
        if !trim_javascript_whitespace(own).is_empty() {
            if comment == CommentKind::Block && is_the_comments_margin(text, place) {
                place += 1;
                continue;
            }
            if text[place..].starts_with(LINE_COMMENT) {
                if comment != CommentKind::None {
                    place += LINE_COMMENT.len();
                    continue;
                }
                // Where the line the comment stands on ends.
                let end: Option<usize> =
                    text[place..].find('\n').map(|offset| return place + offset);
                place = match end {
                    Some(found) => found.min(limit),
                    None => limit,
                };
                continue;
            }
            if text[place..].starts_with(BLOCK_COMMENT) {
                // Where the block comment opening here ends.
                let end: usize = block_comment_end_of(text, place);
                place = (end + 2).min(limit);
                continue;
            }
            if text[place..].starts_with("#[") {
                // Where the attribute's bracket closes.
                let end: Option<usize> = text[place..]
                    .find(ATTRIBUTE_END)
                    .map(|offset| return place + offset);
                place = match end {
                    Some(found) => (found + 1).min(limit),
                    None => limit,
                };
                continue;
            }
        }
        if trim_javascript_whitespace(own).is_empty() {
            place += character.len_utf8();
            continue;
        }
        break;
    }
    return place;
}

/// Write one entry when the names read so far spell one.
fn write_entry(
    entries: &mut Vec<Vec<String>>,
    prefix: &[String],
    names: &[String],
) {
    if names.is_empty() {
        return;
    }
    // The entry combines the list prefix and the entry's own names.
    let mut entry: Vec<String> = prefix.to_vec();
    entry.extend(names.iter().cloned());
    entries.push(entry);
}

/// The words of one brace list read with an explicit stack,
/// in byte positions.
fn entries_within_bytes(
    text: &str,
    at: usize,
    limit: usize,
    prefix: &[String],
    comment: CommentKind,
) -> BraceRead {
    // The entries found so far.
    let mut entries: Vec<Vec<String>> = Vec::new();
    // The open list frames, the outermost first.
    let mut stack: Vec<ListFrame> = vec![ListFrame {
        prefix: prefix.to_vec(),
        names: Vec::new(),
        at: at.saturating_add(1),
    }];
    loop {
        // The index of the innermost open frame.
        let top: usize = stack.len() - 1;
        if stack[top].at >= limit {
            if stack.len() == 1 {
                return BraceRead {
                    entries,
                    end: limit,
                };
            }
            stack.pop();
            let parent: usize = stack.len() - 1;
            stack[parent].at = limit;
            stack[parent].names.clear();
            continue;
        }
        // Where the frame reads after skipping trivia.
        let skipped: usize = trivia_skipped_bytes(text, stack[top].at, limit, comment);
        stack[top].at = skipped;
        if skipped >= limit {
            continue;
        }
        // The character at the skipped place.
        let character: char = match text
            .get(skipped..)
            .and_then(|rest| return rest.chars().next())
        {
            Some(found) => found,
            None => '\0',
        };
        if character == BRACE_CLOSE {
            write_entry(&mut entries, &stack[top].prefix, &stack[top].names);
            // The place after the closing brace.
            let next: usize = skipped + 1;
            if stack.len() == 1 {
                return BraceRead {
                    entries,
                    end: next,
                };
            }
            stack.pop();
            let parent: usize = stack.len() - 1;
            stack[parent].at = next;
            stack[parent].names.clear();
            continue;
        }
        if character == ENTRY_SEPARATOR {
            write_entry(&mut entries, &stack[top].prefix, &stack[top].names);
            stack[top].names.clear();
            stack[top].at = skipped + 1;
            continue;
        }
        if character == GLOB {
            // A glob entry always writes its module,
            // whether it named segments or wrote only the star.
            let mut entry: Vec<String> = stack[top].prefix.clone();
            entry.extend(stack[top].names.iter().cloned());
            entries.push(entry);
            stack[top].names.clear();
            stack[top].at = skipped + 1;
            continue;
        }
        if character == BRACE_OPEN {
            // The prefix the nested list's entries inherit.
            let mut inner_prefix: Vec<String> = stack[top].prefix.clone();
            inner_prefix.extend(stack[top].names.iter().cloned());
            stack[top].names.clear();
            stack.push(ListFrame {
                prefix: inner_prefix,
                names: Vec::new(),
                at: skipped + 1,
            });
            continue;
        }
        if is_name_character_at_byte(text, skipped) {
            // The names this run spells.
            let read: NamesFrom = names_from_bytes(text, skipped);
            if read.segments.len() == 1 && read.segments[0] == "as" {
                // The name after `as` renames the entry and is no path of its own.
                let alias_start: usize = trivia_skipped_bytes(text, read.end, limit, comment);
                let alias: NamesFrom = names_from_bytes(text, alias_start);
                stack[top].at = alias.end;
            } else {
                stack[top].names.extend(read.segments);
                stack[top].at = read.end;
            }
            continue;
        }
        stack[top].at = skipped + character_length_at_byte(text, skipped);
    }
}

/// The entries of one brace list at one byte place using already-read pieces.
pub(crate) fn brace_list_from_bytes(
    text: &str,
    at: usize,
    pieces: &[NonCodePiece],
) -> BraceRead {
    // The comment the list stands in and where that comment ends.
    let held: CommentHeld = comment_held_at(text, at, pieces);
    return entries_within_bytes(text, at, held.end, &[], held.kind);
}

/// The entries of one brace list using pieces already read from the text.
///
/// `at` and the returned `end` count UTF-16 code units,
/// while `pieces` holds the shared byte offsets of `non_code_pieces_in`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// braceListFrom({ text, at, pieces });
/// ```
pub fn brace_list_from_with_pieces(
    text: &str,
    at: usize,
    pieces: &[NonCodePiece],
) -> BraceRead {
    // The byte place matching the requested unit position.
    let byte_at: usize = byte_offset_of_unit(text, at);
    // The list read at that byte place.
    let read: BraceRead = brace_list_from_bytes(text, byte_at, pieces);
    return BraceRead {
        entries: read.entries,
        end: unit_offset_of_byte(text, read.end),
    };
}

/// The names each entry of one brace list spells,
/// with the names before the list put in front of each.
///
/// `at` and the returned `end` count UTF-16 code units,
/// matching the captured TypeScript function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// braceListFrom({ text, at });
/// ```
pub fn brace_list_from(
    text: &str,
    at: usize,
) -> BraceRead {
    // Every literal and comment of the text, read once.
    let pieces: Vec<NonCodePiece> = non_code_pieces_in(text);
    return brace_list_from_with_pieces(text, at, &pieces);
}
