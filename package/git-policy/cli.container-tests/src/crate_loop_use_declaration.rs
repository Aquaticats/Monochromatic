//! What:
//!  The reader of one Rust `use` tree:
//!  each entry's path segments,
//!  the alias after `as`,
//!  and whether the entry ends in `*`.
//! Why:
//!  A brace list writes one entry per name and each entry inherits the path written before the braces,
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

/// What:
///  `OPENING_BRACE` is the code point of `{` (123),
///  which opens a brace list of entries.
/// Why:
///  `use_tree_at_chars` reads the entries inside a brace group with the prefix written before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '{'.charCodeAt(0);
/// ```
const OPENING_BRACE: u32 = 123;
/// What:
///  `CLOSING_BRACE` is the code point of `}` (125),
///  which ends a brace list.
/// Why:
///  `brace_group_at` stops reading entries at it and answers the index after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '}'.charCodeAt(0);
/// ```
const CLOSING_BRACE: u32 = 125;
/// What:
///  `COMMA` is the code point of `,` (44),
///  which separates entries of one brace list.
/// Why:
///  `brace_group_at` reads another entry after each comma and ends the list at anything else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ','.charCodeAt(0);
/// ```
const COMMA: u32 = 44;
/// What:
///  `ASTERISK` is the code point of `*` (42),
///  which makes one entry a glob of its module.
/// Why:
///  `use_tree_at_chars` answers an entry marked `glob` when it meets it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '*'.charCodeAt(0);
/// ```
const ASTERISK: u32 = 42;
/// What:
///  `DEEPEST` is how many brace groups deep the reader goes before it stops reading entries (8).
/// Why:
///  the reader recurses through brace groups,
///  so a fixed bound keeps a hostile source text from running out of stack.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEEPEST = 8;
/// ```
const DEEPEST: usize = 8;

/// One entry a use declaration writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UseEntry = { segments: readonly string[]; alias?: string; glob: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct UseEntry {
    /// The path segments before any glob marker,
    /// including the prefix written before a brace group.
    pub segments: Vec<String>,
    /// Whether this entry is the glob of the module its segments name,
    /// as in `use a::b::*`.
    pub glob: bool,
    /// The name bound after `as`,
    /// absent when the declaration writes no alias.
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
    /// The entries in the order the declaration writes them.
    pub entries: Vec<UseEntry>,
    /// The index after the tree:
    /// after the last name,
    /// the alias,
    /// or the closing brace.
    pub after: usize,
}

/// What:
///  read every entry of one brace group starting just after its `{`,
///  each entry inheriting the prefix written before the group,
///  and answer the entries with the index after the closing brace.
/// Why:
///  `use a::{b, c::d}` writes two entries that share `a`,
///  and the reader reports one entry per bound name.
/// An unclosed or too-deep group also answers what it read so far.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (cursor < text.length && text[cursor] !== '}') { entries.push(...useTreeAt(cursor, prefix)); if (text[cursor] === ',') cursor++; }
/// ```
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
            return UseTree {
                entries,
                after: cursor,
            };
        }
        if char_at(chars, cursor) == CLOSING_BRACE {
            cursor += 1;
            return UseTree {
                entries,
                after: cursor,
            };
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
        return UseTree {
            entries,
            after: cursor,
        };
    }
}

/// What:
///  build the single entry a path or glob writes,
///  reading an `as` alias name after it when one is written.
/// Why:
///  `use a::b as c` binds the name `c` not `b`,
///  and the folded walk needs the name the file actually binds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return text.startsWith('as ', at) ? [{ segments, glob, alias: readName(at + 3) }] : [{ segments, glob }];
/// ```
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

/// What:
///  read one use tree starting at `at` with `prefix` already inherited,
///  following `::` segments into A brace group,
///  a glob or an alias,
///  and answer its entries with the index after them;
///  nothing when the tree is nested deeper than `DEEPEST`.
/// Why:
///  `read_use_at` turns one `use` declaration into entries in a single forward pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (segments.length) { if (text[cursor] === '{') return braceGroupAt(...); if (text[cursor] === '*') return aliasAfter(...); push(name); if (!text.startsWith('::')) break; }
/// ```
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
pub fn use_tree_at(
    text: &str,
    at: usize,
    prefix: &[String],
    depth: usize,
) -> UseTree {
    let chars: Vec<char> = characters_of(text);
    return use_tree_at_chars(&chars, at, prefix, depth);
}
