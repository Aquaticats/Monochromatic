//! What:
//!  The single linear pass over one Rust source file that reads its declared names,
//!  its `use` paths and every other crate-rooted path it writes.
//! Why:
//!  Uses are followed to a defining file only when that file's declarations are known,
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

/// What:
///  `SEMICOLON` is the code point of `;` (59).
/// Why:
///  a use declaration ends at this character and the scan advances past it,
///  so the words after it are not read as part of the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ';'.charCodeAt(0);
/// ```
const SEMICOLON: u32 = 59;
/// What:
///  `OPENING_BRACE` is the code point of `{` (123).
/// Why:
///  the scan resets its `pub` state at a brace,
///  so a publication standing before one file block does not leak into the next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '{'.charCodeAt(0);
/// ```
const OPENING_BRACE: u32 = 123;
/// What:
///  `CLOSING_BRACE` is the code point of `}` (125).
/// Why:
///  the scan resets its `pub` state at a closing brace too,
///  so a `mod` block's end does not leave a publication behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '}'.charCodeAt(0);
/// ```
const CLOSING_BRACE: u32 = 125;
/// What:
///  `EXCLAMATION` is the code point of `!` (33).
/// Why:
///  a `macro_rules!` declaration writes the macro name after the exclamation mark,
///  and the scan steps over it to read that name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '!'.charCodeAt(0);
/// ```
const EXCLAMATION: u32 = 33;
/// What:
///  `WORDS_BEFORE_A_NAME` are the qualifier words a declaration may write between its keyword and its name
///  (`async`,
///  `const`,
///  `extern`,
///  `fn`,
///  `mut`,
///  `unsafe`).
/// Why:
///  `declared_name_at_chars` skips them so `fn name` reads `name` and `async fn name` also does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORDS_BEFORE_A_NAME = ['async', 'const', 'extern', 'fn', 'mut', 'unsafe'];
/// ```
const WORDS_BEFORE_A_NAME: [&str; 6] = ["async", "const", "extern", "fn", "mut", "unsafe"];
/// What:
///  `DECLARING_KEYWORDS` are the nine keywords after which a declaration writes the name it defines
///  (`const`,
///  `enum`,
///  `fn`,
///  `mod`,
///  `static`,
///  `struct`,
///  `trait`,
///  `type`,
///  `union`).
/// Why:
///  `scan_chars` records the name after each of these as a definition of the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DECLARING_KEYWORDS = ['const', 'enum', 'fn', 'mod', 'static', 'struct', 'trait', 'type', 'union'];
/// ```
const DECLARING_KEYWORDS: [&str; 9] = [
    "const", "enum", "fn", "mod", "static", "struct", "trait", "type", "union",
];
/// What:
///  `PUBLICATION_RESET_WORDS` are the twelve keywords after which a `pub` standing before them no longer applies
///  (the nine declaring keywords plus `impl`,
///  `let` and `macro_rules`).
/// Why:
///  `scan_chars` clears its `pub` state at each of them,
///  so a use is recorded as exported only when `pub` stands directly before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PUBLICATION_RESET_WORDS = [...DECLARING_KEYWORDS, 'impl', 'let', 'macro_rules'];
/// ```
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
    /// The path as the file wrote it,
    /// with `::*` at the end of a glob.
    pub written: String,
    /// The path's segments,
    /// root word first;
    /// the resolver walks these through the module tree.
    pub segments: Vec<String>,
    /// Whether the path ends in a glob,
    /// which can name any item of the module;
    /// false for a named end.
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
    /// The path as the `use` declaration wrote it,
    /// with `::*` at the end of a glob.
    pub written: String,
    /// The path's segments,
    /// root word first;
    /// the resolver walks these through the module tree.
    pub segments: Vec<String>,
    /// Whether the path ends in a glob,
    /// which can name any item of the module;
    /// false for a named end.
    pub glob: bool,
    /// The name the file binds it to:
    /// the alias when written,
    /// `*` for a glob,
    /// otherwise the path's last segment.
    pub local_name: String,
    /// Whether a `pub` stood before the declaration,
    /// which makes the binding a re-export the walk follows.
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
    /// Every name a declaration of this file defines,
    /// in first-seen order;
    /// an item listed here is defined by this file.
    pub definitions: Vec<String>,
    /// Each path a `use` declaration writes,
    /// in source order,
    /// with its bound name and whether it is exported.
    pub named: Vec<NamedPath>,
    /// Every other crate-rooted path the file writes,
    /// in source order,
    /// which the reading counts as the file's dependency on that path.
    pub paths: Vec<PathWritten>,
    /// The macro names exported at the crate root with `#[macro_export]`,
    /// because such a macro's defining file answers no ordinary path lookup.
    pub root_macros: Vec<String>,
}

/// What:
///  add `value` to `list` only when it is not already listed.
/// Why:
///  one file may declare the same name through two declaration forms,
///  and the scan keeps first-seen order without duplicates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!list.includes(value)) list.push(value);
/// ```
pub(crate) fn push_unique(
    list: &mut Vec<String>,
    value: String,
) {
    if !list.contains(&value) {
        list.push(value);
    }
}

/// What:
///  answer whether `name` equals one of the fixed words.
/// Why:
///  the scan asks this of the qualifier,
///  declaring and publication-reset word lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// words.includes(name);
/// ```
fn word_in(
    words: &[&str],
    name: &str,
) -> bool {
    for word in words {
        if *word == name {
            return true;
        }
    }
    return false;
}

/// What:
///  answer whether `code` is the code point of a character that may open a string,
///  character or byte literal
///  (a double quote,
///  single quote,
///  `r` or `b`).
/// Why:
///  the scan skips literals so a `use` or a path written inside text is not counted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['"', "'", 'r', 'b'].includes(String.fromCharCode(code));
/// ```
fn may_open_literal(code: u32) -> bool {
    return (code == MAY_OPEN_DOUBLE_QUOTE)
        || (code == MAY_OPEN_SINGLE_QUOTE)
        || (code == MAY_OPEN_LOWERCASE_R)
        || (code == MAY_OPEN_LOWERCASE_B);
}

/// What:
///  read the declared name that stands after a declaring keyword at `at`,
///  skipping blank space,
///  literals (such as `#[derive]` paths) and qualifier words,
///  and answer the name and where it ended.
/// Why:
///  a declaration's name can stand behind attributes or `async`/`unsafe` qualifiers,
///  and `scan_chars` needs the position after the name to keep its one pass linear.
/// Answers `None` when the next word is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let cursor = skipBlanks(chars, at);
/// for (;;) { skip literal; const [word, after] = nameAt(chars, cursor); if (!word) return [null, cursor]; if (WORDS_BEFORE_A_NAME.includes(word)) { cursor = skipBlanks(chars, after); continue; } return [word, skipBlanks(chars, after)]; }
/// ```
pub(crate) fn declared_name_at_chars(
    chars: &[char],
    at: usize,
) -> (Option<String>, usize) {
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

/// What:
///  read one `use` declaration's tree starting at `at`
///  and answer each path it writes with its bound name and whether it is exported,
///  plus the position after the declaration's semicolon.
/// Why:
///  `scan_chars` turns every entry into a `NamedPath`,
///  so a re-export chain can be followed item by item.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tree = useTreeAt(chars, at);
/// return [tree.entries.map((e) => ({ written: e.segments.join('::') + (e.glob ? '::*' : ''), ...e, localName: ..., exported: published })), end];
/// ```
fn read_use_at(
    chars: &[char],
    at: usize,
    published: bool,
) -> (Vec<NamedPath>, usize) {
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

/// What:
///  answer whether a `pub` standing before `code` no longer applies:
///  a semicolon,
///  an opening brace or a closing brace ends the declaration.
/// Why:
///  `scan_chars` clears its publication state at these three characters,
///  so `pub` on one line does not mark a later `use` as exported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// code === ';' || code === '{' || code === '}';
/// ```
fn resets_publication(code: u32) -> bool {
    return (code == SEMICOLON) || (code == OPENING_BRACE) || (code == CLOSING_BRACE);
}

/// What:
///  make one forward pass over a file's characters and record every name its declarations define,
///  every path its `use` declarations write,
///  every other crate-rooted path it mentions,
///  and the macro names it exports at the crate root.
/// Why:
///  the loop reading follows re-exports through this scan,
///  and the pass must be O(1) stack and linear in the file's length.
/// A literal is skipped whole,
///  so a path written in text is not counted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let at = 0; at < chars.length;) { skip literals; read word; record definition or path; }
/// ```
pub(crate) fn scan_chars(
    chars: &[char],
    crate_names: &[String],
) -> OneFileScan {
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
pub fn scan_of(
    text: &str,
    crate_names: &[String],
) -> OneFileScan {
    let chars: Vec<char> = characters_of(text);
    return scan_chars(&chars, crate_names);
}
