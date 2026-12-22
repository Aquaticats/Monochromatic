//! What:
//!  The reader of one Rust `use` tree:
//!  each entry's path segments,
//!  the alias after `as`,
//!  and whether the entry ends in `*`.
//! Why:
//!  A brace list writes one entry per name and each entry inherits the path
//!  written before the braces,
//!  so a use tree is read as one entry per bound name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-use-declaration.ts
//! ```

/// Import the character readers.
use crate::crate_loop_source_characters::{
    after_blanks_chars,
    char_at,
    characters_of,
    name_at_chars,
    starts_a_separator_chars,
};

// The code point of an opening brace.
const OPENING_BRACE: u32 = 123;
// The code point of a closing brace.
const CLOSING_BRACE: u32 = 125;
// The code point of a comma.
const COMMA: u32 = 44;
// The code point of an asterisk.
const ASTERISK: u32 = 42;
// How deep inside brace groups the reader goes before it stops.
const DEEPEST: usize = 8;

/// One entry a use declaration writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UseEntry = { segments: readonly string[]; alias?: string; glob: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct UseEntry {
    // The path segments before any glob marker.
    pub segments: Vec<String>,
    // Whether this entry is the glob of the module its segments name.
    pub glob: bool,
    // The name bound after `as`, absent when none is written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
}

/// What one use tree answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UseTree = { entries: readonly UseEntry[]; after: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct UseTree {
    // The entries in the order the declaration writes them.
    pub entries: Vec<UseEntry>,
    // The place after the tree.
    pub after: usize,
}

// The entries of one brace group, each inheriting the prefix before the group.
fn brace_group_at(
    chars: &[char],
    at: usize,
    prefix: &[String],
    depth: usize,
) -> UseTree {
    let mut entries: Vec<UseEntry> = Vec::new();
    let mut cursor: usize = at;
    loop {
        cursor = after_blanks_chars(chars, cursor);
        if cursor >= chars.len() {
            return UseTree { entries, after: cursor };
        }
        if char_at(chars, cursor) == CLOSING_BRACE {
            cursor += 1;
            return UseTree { entries, after: cursor };
        }
        let entry: UseTree = use_tree_at_chars(chars, cursor, prefix, depth + 1);
        entries.extend(entry.entries);
        cursor = after_blanks_chars(chars, entry.after);
        if char_at(chars, cursor) == COMMA {
            cursor += 1;
            continue;
        }
        if char_at(chars, cursor) == CLOSING_BRACE {
            cursor += 1;
        }
        return UseTree { entries, after: cursor };
    }
}

// The entry a path or glob writes, with its alias after `as` when written.
fn alias_after(
    chars: &[char],
    at: usize,
    segments: Vec<String>,
    glob: bool,
) -> UseTree {
    let (written, after_written) = name_at_chars(chars, at);
    let is_as: bool = match &written {
        Some(name) => name == "as",
        None => false,
    };
    if !is_as {
        return UseTree {
            entries: vec![UseEntry {
                segments,
                glob,
                alias: None,
            }],
            after: at,
        };
    }
    let alias_start: usize = after_blanks_chars(chars, after_written);
    let (alias, after_alias) = name_at_chars(chars, alias_start);
    let alias_name: String = match alias {
        Some(name) => name,
        None => {
            return UseTree {
                entries: vec![UseEntry {
                    segments,
                    glob,
                    alias: None,
                }],
                after: after_written,
            };
        }
    };
    return UseTree {
        entries: vec![UseEntry {
            segments,
            glob,
            alias: Some(alias_name),
        }],
        after: after_alias,
    };
}

// One use tree at a character index.
pub(crate) fn use_tree_at_chars(
    chars: &[char],
    at: usize,
    prefix: &[String],
    depth: usize,
) -> UseTree {
    if depth > DEEPEST {
        return UseTree {
            entries: Vec::new(),
            after: at,
        };
    }
    let mut segments: Vec<String> = prefix.to_vec();
    let mut cursor: usize = after_blanks_chars(chars, at);
    loop {
        if char_at(chars, cursor) == OPENING_BRACE {
            let group: UseTree = brace_group_at(chars, cursor + 1, &segments, depth);
            return UseTree {
                entries: group.entries,
                after: after_blanks_chars(chars, group.after),
            };
        }
        if char_at(chars, cursor) == ASTERISK {
            return alias_after(chars, cursor + 1, segments, true);
        }
        let (segment, after) = name_at_chars(chars, cursor);
        let name: String = match segment {
            Some(found) => found,
            None => break,
        };
        segments.push(name);
        cursor = after_blanks_chars(chars, after);
        if !starts_a_separator_chars(chars, cursor) {
            break;
        }
        cursor = after_blanks_chars(chars, cursor + 2);
    }
    return alias_after(chars, cursor, segments, false);
}

/// The entries of one use tree at one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// useTreeAt({ text, at, prefix, depth });
/// ```
pub fn use_tree_at(text: &str, at: usize, prefix: &[String], depth: usize) -> UseTree {
    let chars: Vec<char> = characters_of(text);
    return use_tree_at_chars(&chars, at, prefix, depth);
}
