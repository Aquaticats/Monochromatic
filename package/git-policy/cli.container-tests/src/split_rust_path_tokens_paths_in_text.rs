//! What:
//!  The `crate::`,
//!  `self::` and `super::` paths one text writes,
//!  with each brace list entry a path of its own.
//! Why:
//!  A path's word counts only where no name touches it,
//!  and a brace list must follow its comment's boundary and the names before it.
//!  Captured from `the-crate-split-rounds-left-paths-in-a-text.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { pathsIn, pathText, writtenBeginningOf } from './the-crate-split-rounds-left-paths-in-a-text.ts';
//! ```

/// Import the shared ASCII name-character predicate.
use crate::crate_loop_source_characters::is_name_code;
/// Import the shared non-code piece type and walk.
use crate::source_placement_code_regions::{
    NonCodePiece,
    non_code_pieces_in,
};
/// Import the characters and name-run helpers.
use crate::split_rust_path_tokens_characters::{
    AT_THE_CRATE_ROOT,
    AT_THE_MODULE_ABOVE,
    AT_THIS_MODULE,
    BRACE_OPEN,
    NAME_SEPARATOR,
    NamesFrom,
    ONE_MODULE_ABOVE,
    is_name_character_at_byte,
    names_from_bytes,
    unit_offset_of_byte,
};
/// Import the brace list read and its byte helper.
use crate::split_rust_path_tokens_entries::{
    BraceRead,
    brace_list_from_bytes,
};
/// Import serde traits for path records.
use serde::{
    Deserialize,
    Serialize,
};

/// The word a path begins with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBeginning = 'crate' | 'self' | 'super';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PathBeginning {
    /// A path read from the crate root.
    Crate,
    /// A path read from the module of the file that holds it.
    #[serde(rename = "self")]
    ThisModule,
    /// A path read from one or more modules above the file's own.
    Super,
}

/// Every beginning a path may carry,
/// in the order a line about them names them.
pub const PATH_BEGINNINGS: [PathBeginning; 3] = [
    PathBeginning::Crate,
    PathBeginning::Super,
    PathBeginning::ThisModule,
];

/// One path a text writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathInText = {
///   beginning: PathBeginning; upSteps: number; segments: readonly string[]; inBraceList: boolean;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PathInText {
    /// The word the path begins with.
    pub beginning: PathBeginning,
    /// How many `super::` words the path begins with.
    pub up_steps: usize,
    /// The names the path writes after its beginning.
    pub segments: Vec<String>,
    /// Whether the path was written as an entry of a brace list.
    pub in_brace_list: bool,
}

/// Where a path begins and which word it begins with,
/// with the place counted in UTF-16 code units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBeginningFound = { at: number; beginning: PathBeginning };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PathBeginningFound {
    /// The place the path's word begins at.
    pub at: usize,
    /// The word the path begins with.
    pub beginning: PathBeginning,
}

/// The written form of a crate or self path's first name.
fn fixed_prefix(beginning: PathBeginning) -> &'static str {
    return match beginning {
        PathBeginning::Crate => AT_THE_CRATE_ROOT,
        PathBeginning::ThisModule => AT_THIS_MODULE,
        PathBeginning::Super => AT_THE_MODULE_ABOVE,
    };
}

/// The spelling a path's first names are written with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writtenBeginningOf({ beginning, upSteps });
/// ```
pub fn written_beginning_of(
    beginning: PathBeginning,
    up_steps: usize,
) -> String {
    if beginning == PathBeginning::Super {
        return AT_THE_MODULE_ABOVE.repeat(up_steps);
    }
    return fixed_prefix(beginning).to_string();
}

/// The path as the file wrote it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pathText({ path });
/// ```
pub fn path_text(path: &PathInText) -> String {
    // The word the path begins with.
    let beginning: String = written_beginning_of(path.beginning, path.up_steps);
    // The names the path writes after that word.
    let names: String = path.segments.join(NAME_SEPARATOR);
    return format!("{beginning}{names}");
}

/// The word a line names a path's beginning by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// beginningText({ beginning });
/// ```
pub fn beginning_text(beginning: PathBeginning) -> String {
    return written_beginning_of(beginning, ONE_MODULE_ABOVE);
}

/// Whether the character before one unit place is part of a name.
///
/// `at` counts UTF-16 code units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// nameTouches({ text, at });
/// ```
pub fn name_touches(
    text: &str,
    at: usize,
) -> bool {
    if at == 0 {
        return false;
    }
    // The UTF-16 unit index walked so far.
    let mut position: usize = 0;
    for unit in text.encode_utf16() {
        if position == at - 1 {
            return is_name_code(u32::from(unit));
        }
        position += 1;
    }
    return false;
}

/// Whether the byte before one byte place is part of a name.
fn name_touches_bytes(
    text: &str,
    at: usize,
) -> bool {
    if at == 0 {
        return false;
    }
    return is_name_character_at_byte(text, at - 1);
}

/// Every byte place a path begins at in one text.
fn beginnings_in_bytes(text: &str) -> Vec<(usize, PathBeginning)> {
    // The beginnings found so far.
    let mut found: Vec<(usize, PathBeginning)> = Vec::new();
    // The text's bytes for prefix checks at any byte place.
    let bytes: &[u8] = text.as_bytes();
    let mut at: usize = 0;
    while at < bytes.len() {
        if !name_touches_bytes(text, at) {
            for beginning in PATH_BEGINNINGS {
                // The bytes every path of this beginning starts with.
                let prefix: &[u8] = fixed_prefix(beginning).as_bytes();
                if bytes[at..].starts_with(prefix) {
                    found.push((at, beginning));
                }
            }
        }
        at += 1;
    }
    return found;
}

/// Every place a path begins at in one text,
/// in the order the text writes them.
///
/// `at` counts UTF-16 code units like the captured TypeScript generator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...beginningsIn({ text })];
/// ```
pub fn beginnings_in(text: &str) -> Vec<PathBeginningFound> {
    // The beginnings found at byte places.
    let found: Vec<(usize, PathBeginning)> = beginnings_in_bytes(text);
    let mut result: Vec<PathBeginningFound> = Vec::new();
    for (byte, beginning) in found {
        result.push(PathBeginningFound {
            at: unit_offset_of_byte(text, byte),
            beginning,
        });
    }
    return result;
}

/// One path reading's answer and the byte place it ended at.
struct OnePathRead {
    /// The paths this one beginning writes.
    paths: Vec<PathInText>,
    /// Where the reading ends,
    /// in bytes.
    end: usize,
}

/// The paths one beginning writes and where the reading ends.
fn one_path_from_bytes(
    text: &str,
    at: usize,
    beginning: PathBeginning,
    pieces: &[NonCodePiece],
) -> OnePathRead {
    // Where the path's names begin after the beginning word.
    let mut from: usize = at + fixed_prefix(beginning).len();
    // How many modules above the file's own the names are read from.
    let mut above: usize = if beginning == PathBeginning::Super {
        ONE_MODULE_ABOVE
    } else {
        0
    };
    if beginning == PathBeginning::Super {
        while text
            .get(from..)
            .is_some_and(|rest| return rest.starts_with(AT_THE_MODULE_ABOVE))
        {
            above += ONE_MODULE_ABOVE;
            from += AT_THE_MODULE_ABOVE.len();
        }
    }
    // The names written on the path's own line before a possible list.
    let read: NamesFrom = names_from_bytes(text, from);
    // Whether the brace after the names opens a use list.
    let opens_a_list: bool = text.as_bytes().get(read.end) == Some(&(BRACE_OPEN as u8))
        && (read.end == from || text.as_bytes().get(read.end - 1) == Some(&b':'));
    if !opens_a_list {
        return OnePathRead {
            paths: vec![PathInText {
                beginning,
                up_steps: above,
                segments: read.segments,
                in_brace_list: false,
            }],
            end: read.end,
        };
    }
    // The entries of the list this path opens.
    let list: BraceRead = brace_list_from_bytes(text, read.end, pieces);
    // The full paths each list entry spells.
    let mut paths: Vec<PathInText> = Vec::new();
    for entry in list.entries {
        // The names of one entry after the path's own names.
        let mut combined: Vec<String> = read.segments.clone();
        combined.extend(entry);
        paths.push(PathInText {
            beginning,
            up_steps: above,
            segments: combined,
            in_brace_list: true,
        });
    }
    return OnePathRead {
        paths,
        end: list.end,
    };
}

/// The paths one text writes,
/// in the order the text writes them,
/// each brace list entry a path of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pathsIn({ text });
/// ```
pub fn paths_in(text: &str) -> Vec<PathInText> {
    // Every literal and comment of the text, read once.
    let pieces: Vec<NonCodePiece> = non_code_pieces_in(text);
    // The paths found so far.
    let mut paths: Vec<PathInText> = Vec::new();
    // The byte place before which a beginning was already read.
    let mut skip_until: usize = 0;
    for (at, beginning) in beginnings_in_bytes(text) {
        if at < skip_until {
            continue;
        }
        // The paths this one beginning writes.
        let read: OnePathRead = one_path_from_bytes(text, at, beginning, &pieces);
        paths.extend(read.paths);
        skip_until = read.end;
    }
    return paths;
}
