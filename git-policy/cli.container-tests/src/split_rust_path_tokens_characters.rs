//! What:
//!  The characters a Rust path is written with,
//!  the names a run of a text spells,
//!  and the byte and UTF-16 position conversions the reading needs.
//! Why:
//!  The path reader and the brace list reader ask the same separator,
//!  brace,
//!  comment and name questions,
//!  so one module holds those constants and the one name-run scanner.
//!  Captured from `the-crate-split-rounds-left-path-characters.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { isNameCharacter } from './the-crate-split-rounds-left-lines.ts';
//! ```

/// Import the shared ASCII name-character predicate.
use crate::crate_loop_source_characters::is_name_code;
/// Import JavaScript UTF-16 length for position bounds.
use crate::module_index_text_units::utf16_len;
/// Import serde traits for fixture request and answer records.
use serde::{
    Deserialize,
    Serialize,
};

/// The characters that separate one name of a path from the next.
pub const NAME_SEPARATOR: &str = "::";

/// The characters that separate one module of a chain from the next.
pub const CHAIN_SEPARATOR: &str = NAME_SEPARATOR;

/// The spelling of a path from the crate root.
pub const AT_THE_CRATE_ROOT: &str = "crate::";

/// The spelling of a path from the module of the file that holds it.
pub const AT_THIS_MODULE: &str = "self::";

/// The spelling of a path from the module one step above the file's own.
pub const AT_THE_MODULE_ABOVE: &str = "super::";

/// How many modules above its own a plain `super::` path is read from.
pub const ONE_MODULE_ABOVE: usize = 1;

/// How much one bracket or one brace adds to an open count.
pub const ONE_BRACKET: usize = 1;

/// The character that opens a brace list of a `use` statement.
pub const BRACE_OPEN: char = '{';

/// The character that closes a brace list and one of its entries.
pub const BRACE_CLOSE: char = '}';

/// The character that separates the entries of a brace list.
pub const ENTRY_SEPARATOR: char = ',';

/// The character a glob entry stands behind.
pub const GLOB: char = '*';

/// The character that opens an attribute before an entry.
pub const ATTRIBUTE_OPEN: char = '#';

/// The character that opens the brackets of an attribute.
pub const ATTRIBUTE_BEGIN: char = '[';

/// The character that closes the brackets of an attribute.
pub const ATTRIBUTE_END: char = ']';

/// The characters that open a comment running to its line's end.
pub const LINE_COMMENT: &str = "//";

/// The characters that open a block comment.
pub const BLOCK_COMMENT: &str = "/*";

/// The characters that close a block comment.
pub const BLOCK_COMMENT_END: &str = "*/";

/// The character a line comment ends at.
pub const LINE_END: char = '\n';

/// The names one run of a text spells and the place the run ends at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NamesFrom = { segments: readonly string[]; end: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamesFrom {
    /// The names the run spells,
    /// with empty pieces between repeated separators dropped.
    pub segments: Vec<String>,
    /// The place after the run,
    /// in UTF-16 code units for public calls and bytes for internal calls.
    pub end: usize,
}

/// The UTF-16 code unit position of a text as a byte offset.
///
/// A position inside a surrogate pair clamps to that character's first byte.
/// A position past the end clamps to the text's length.
pub(crate) fn byte_offset_of_unit(
    text: &str,
    unit: usize,
) -> usize {
    // The UTF-16 units seen before the character at this place.
    let mut seen_units: usize = 0;
    for (byte, character) in text.char_indices() {
        if seen_units >= unit {
            return byte;
        }
        // How many UTF-16 units this character occupies.
        let width: usize = character.len_utf16();
        if unit < seen_units + width {
            return byte;
        }
        seen_units += width;
    }
    return text.len();
}

/// The UTF-16 code unit position of one byte offset.
///
/// A byte inside a character answers the position after that whole character.
pub(crate) fn unit_offset_of_byte(
    text: &str,
    byte: usize,
) -> usize {
    // The UTF-16 units seen before the current character.
    let mut seen_units: usize = 0;
    for (offset, character) in text.char_indices() {
        if offset >= byte {
            return seen_units;
        }
        seen_units += character.len_utf16();
    }
    return seen_units;
}

/// Whether the byte at one offset may stand in a Rust name.
pub(crate) fn is_name_character_at_byte(
    text: &str,
    byte: usize,
) -> bool {
    return text
        .as_bytes()
        .get(byte)
        .is_some_and(|found| return is_name_code(u32::from(*found)));
}

/// How many bytes the character at one byte offset occupies.
///
/// One byte is the fallback past the text's end.
pub(crate) fn character_length_at_byte(
    text: &str,
    byte: usize,
) -> usize {
    return match text.get(byte..).and_then(|rest| return rest.chars().next()) {
        Some(character) => character.len_utf8(),
        None => 1,
    };
}

/// Where one run of path characters ends,
/// in byte offsets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nameRunEnd({ text, from }): number {
///   let end = from;
///   while (end < text.length) {
///     const at = text.charAt(end);
///     if (at !== ':' && !isNameCharacter({ line: text, index: end })) break;
///     end += 1;
///   }
///   return end;
/// }
/// ```
pub(crate) fn name_run_end_bytes(
    text: &str,
    from: usize,
) -> usize {
    // The place the run has reached.
    let mut end: usize = from;
    while end < text.len() {
        // The byte at this place of the run.
        let byte: u8 = text.as_bytes()[end];
        if (byte != b':') && !is_name_character_at_byte(text, end) {
            break;
        }
        end += 1;
    }
    return end;
}

/// The names one byte run spells and the byte offset where it ends.
pub(crate) fn names_from_bytes(
    text: &str,
    from: usize,
) -> NamesFrom {
    // Where the run of path characters ends.
    let end: usize = name_run_end_bytes(text, from);
    // The text slice from the start to the end of the run.
    let run: &str = if from <= end && end <= text.len() {
        &text[from..end]
    } else {
        ""
    };
    // The names the run spells, empty segments removed.
    let segments: Vec<String> = run
        .split(':')
        .filter(|segment| return !segment.is_empty())
        .map(|segment| return segment.to_string())
        .collect();
    return NamesFrom {
        segments,
        end,
    };
}

/// The names one run of a text spells,
/// read the way paths write names.
///
/// `from` and the returned `end` count UTF-16 code units,
/// matching the captured TypeScript function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namesFrom({ text, from });
/// ```
pub fn names_from(
    text: &str,
    from: usize,
) -> NamesFrom {
    if from > utf16_len(text) {
        return NamesFrom {
            segments: Vec::new(),
            end: from,
        };
    }
    // The byte offset matching the requested unit position.
    let byte_from: usize = byte_offset_of_unit(text, from);
    // The run read at that byte offset.
    let read: NamesFrom = names_from_bytes(text, byte_from);
    return NamesFrom {
        segments: read.segments,
        end: unit_offset_of_byte(text, read.end),
    };
}
