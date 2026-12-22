//! What:
//!  The single linear pass over one Rust source file that reads its declared
//!  names,
//!  its `use` paths and every other crate-rooted path it writes.
//! Why:
//!  Uses are followed to a defining file only when that file's declarations are
//!  known,
//!  and a use written inside a comment or literal must not count.
//!  One forward pass keeps the walk linear and stack-constant.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-written-in-one-file.ts
//! ```

/// Import the character readers.
use crate::crate_loop_source_characters::{
    after_blanks_chars,
    chain_after_chars,
    char_at,
    characters_of,
    name_at_chars,
    starts_a_name,
};
/// Import the literal reader and the code points that may open one.
use crate::crate_loop_source_literals::{
    MAY_OPEN_DOUBLE_QUOTE,
    MAY_OPEN_LOWERCASE_B,
    MAY_OPEN_LOWERCASE_R,
    MAY_OPEN_SINGLE_QUOTE,
    after_literal_chars,
};
/// Import the use-tree reader.
use crate::crate_loop_use_declaration::use_tree_at_chars;

// The code point of a semicolon.
const SEMICOLON: u32 = 59;
// The code point of an opening brace.
const OPENING_BRACE: u32 = 123;
// The code point of a closing brace.
const CLOSING_BRACE: u32 = 125;
// The code point of an exclamation mark.
const EXCLAMATION: u32 = 33;
// The words a declaration may write between its keyword and its own name.
const WORDS_BEFORE_A_NAME: [&str; 6] = ["async", "const", "extern", "fn", "mut", "unsafe"];
// The keywords that declare a name.
const DECLARING_KEYWORDS: [&str; 9] = [
    "const",
    "enum",
    "fn",
    "mod",
    "static",
    "struct",
    "trait",
    "type",
    "union",
];
// The keywords that reset a `pub` standing before them.
const PUBLICATION_RESET_WORDS: [&str; 12] = [
    "const",
    "enum",
    "fn",
    "mod",
    "static",
    "struct",
    "trait",
    "type",
    "union",
    "impl",
    "let",
    "macro_rules",
];

/// One path as a source file writes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathWritten = { written: string; segments: readonly string[]; glob: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct PathWritten {
    // The path as written, with `*` at the end of a glob.
    pub written: String,
    // The path's segments.
    pub segments: Vec<String>,
    // Whether the path ends in a glob.
    pub glob: bool,
}

/// One path a `use` declaration writes,
/// with the name it binds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NamedPath = PathWritten & { localName: string; exported: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NamedPath {
    // The path as written.
    pub written: String,
    // The path's segments.
    pub segments: Vec<String>,
    // Whether the path ends in a glob.
    pub glob: bool,
    // The name bound in the file that writes the declaration.
    pub local_name: String,
    // Whether the use is public in any visibility.
    pub exported: bool,
}

/// What one source file's text holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OneFileScan = { definitions: Set<string>; named: NamedPath[]; paths: PathWritten[]; rootMacros: Set<string> };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OneFileScan {
    // Every name a declaration of this file defines, in first-seen order.
    pub definitions: Vec<String>,
    // Each path a use declaration writes, in source order.
    pub named: Vec<NamedPath>,
    // Every other crate-rooted path the file writes, in source order.
    pub paths: Vec<PathWritten>,
    // The macro names exported at the crate root with `#[macro_export]`.
    pub root_macros: Vec<String>,
}

// Add a name to a list once, keeping first-seen order.
pub(crate) fn push_unique(list: &mut Vec<String>, value: String) {
    if !list.contains(&value) {
        list.push(value);
    }
}

// Whether a word is in a fixed list.
fn word_in(words: &[&str], name: &str) -> bool {
    for word in words {
        if *word == name {
            return true;
        }
    }
    return false;
}

// Whether a code point may open a literal.
fn may_open_literal(code: u32) -> bool {
    return (code == MAY_OPEN_DOUBLE_QUOTE)
        || (code == MAY_OPEN_SINGLE_QUOTE)
        || (code == MAY_OPEN_LOWERCASE_R)
        || (code == MAY_OPEN_LOWERCASE_B);
}

// Read the name a declaration writes after its keyword.
pub(crate) fn declared_name_at_chars(chars: &[char], at: usize) -> (Option<String>, usize) {
    let mut cursor: usize = after_blanks_chars(chars, at);
    loop {
        if may_open_literal(char_at(chars, cursor))
            && let Some(after) = after_literal_chars(chars, cursor)
        {
            cursor = after_blanks_chars(chars, after);
            continue;
        }
        let (word, after) = name_at_chars(chars, cursor);
        let name: String = match word {
            Some(found) => found,
            None => return (None, cursor),
        };
        cursor = after_blanks_chars(chars, after);
        if word_in(&WORDS_BEFORE_A_NAME, &name) {
            continue;
        }
        return (Some(name), cursor);
    }
}

// Read one use declaration over a character slice.
fn read_use_at(chars: &[char], at: usize, published: bool) -> (Vec<NamedPath>, usize) {
    let tree = use_tree_at_chars(chars, after_blanks_chars(chars, at), &[], 0);
    let after: usize = after_blanks_chars(chars, tree.after);
    let mut named: Vec<NamedPath> = Vec::new();
    for entry in tree.entries {
        let local_name: String = match entry.alias {
            Some(alias) => alias,
            None => {
                if entry.glob {
                    "*".to_string()
                } else {
                    match entry.segments.last() {
                        Some(last) => last.clone(),
                        None => String::new(),
                    }
                }
            }
        };
        let mut written: String = entry.segments.join("::");
        if entry.glob {
            written.push_str("::*");
        }
        named.push(NamedPath {
            written,
            segments: entry.segments,
            glob: entry.glob,
            local_name,
            exported: published,
        });
    }
    let end: usize = if char_at(chars, after) == SEMICOLON {
        after + 1
    } else {
        after
    };
    return (named, end);
}

// Reset the publication state at a code point.
fn resets_publication(code: u32) -> bool {
    return (code == SEMICOLON) || (code == OPENING_BRACE) || (code == CLOSING_BRACE);
}

// One scan pass over a character slice.
pub(crate) fn scan_chars(chars: &[char], crate_names: &[String]) -> OneFileScan {
    let mut definitions: Vec<String> = Vec::new();
    let mut named: Vec<NamedPath> = Vec::new();
    let mut paths: Vec<PathWritten> = Vec::new();
    let mut root_macros: Vec<String> = Vec::new();
    let mut at: usize = 0;
    let mut published: bool = false;
    let mut exporting: bool = false;
    while at < chars.len() {
        at = after_blanks_chars(chars, at);
        if at >= chars.len() {
            break;
        }
        let code: u32 = char_at(chars, at);
        if may_open_literal(code)
            && let Some(after) = after_literal_chars(chars, at)
        {
            at = after;
            continue;
        }
        if resets_publication(code) {
            published = false;
            exporting = false;
        }
        if !starts_a_name(code) {
            at += 1;
            continue;
        }
        let (word, after_word) = name_at_chars(chars, at);
        let word_text: String = match word {
            Some(found) => found,
            None => {
                at += 1;
                continue;
            }
        };
        at = after_word;
        if word_text == "pub" {
            published = true;
            continue;
        }
        if word_text == "macro_export" {
            exporting = true;
            continue;
        }
        if word_text == "use" {
            let (written, after_use) = read_use_at(chars, at, published);
            named.extend(written);
            published = false;
            at = after_use;
            continue;
        }
        if word_in(&PUBLICATION_RESET_WORDS, &word_text) {
            published = false;
        }
        if word_text == "macro_rules" {
            let name_place: usize = if char_at(chars, at) == EXCLAMATION {
                at + 1
            } else {
                at
            };
            let (macro_name, after_name) =
                name_at_chars(chars, after_blanks_chars(chars, name_place));
            if let Some(name) = macro_name {
                push_unique(&mut definitions, name.clone());
                if exporting {
                    push_unique(&mut root_macros, name);
                }
                at = after_name;
                exporting = false;
                continue;
            }
            exporting = false;
            at = name_place;
            continue;
        }
        if word_in(&DECLARING_KEYWORDS, &word_text) {
            let (declared, after_declared) = declared_name_at_chars(chars, at);
            if let Some(name) = declared {
                push_unique(&mut definitions, name);
            }
            at = after_declared;
            continue;
        }
        let root_name: bool = word_text == "crate"
            || word_text == "self"
            || word_text == "super"
            || crate_names.contains(&word_text);
        if root_name {
            let chain = chain_after_chars(chars, at);
            if !chain.rest.is_empty() {
                let mut segments: Vec<String> = vec![word_text];
                segments.extend(chain.rest);
                paths.push(PathWritten {
                    written: segments.join("::"),
                    segments,
                    glob: false,
                });
            }
            at = chain.after;
        }
    }
    return OneFileScan {
        definitions,
        named,
        paths,
        root_macros,
    };
}

/// Read one source file's declarations and paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// scanOf({ text, crateNames });
/// ```
pub fn scan_of(text: &str, crate_names: &[String]) -> OneFileScan {
    let chars: Vec<char> = characters_of(text);
    return scan_chars(&chars, crate_names);
}
