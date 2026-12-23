//! What:
//!  The inline module bodies one Rust text writes,
//!  every name a body declares by an item keyword,
//!  the body each line and declaration stands in,
//!  and the macro and published-import records the re-export walk reads.
//! Why:
//!  A `mod name { ... }` body can hold a path that a re-export names inside the same file,
//!  while a `mod name;` names another file,
//!  and a macro body's text declares nothing here.
//!  The text is expected to have comments and literals blanked already.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-inline-modules-in-a-text.ts
//! ```

/// Import character readers for blanks,
/// code points,
/// names and literal steps.
use crate::crate_loop_source_characters::{
    DOUBLE_QUOTE_CODE,
    after_blanks_chars,
    char_at,
    characters_of,
    name_at_chars,
    starts_a_name,
};
/// Import the literal reader that skips an `extern "C"` spelling.
use crate::crate_loop_source_literals::after_literal_chars;
/// Import serialization for captured fixture records.
use serde::{
    Deserialize,
    Serialize,
};

/// The code point of an opening brace.
const OPENING_BRACE: u32 = 123;
/// The code point of a closing brace.
const CLOSING_BRACE: u32 = 125;
/// The code point of an opening parenthesis.
const OPENING_PARENTHESIS: u32 = 40;
/// The code point of a closing parenthesis.
const CLOSING_PARENTHESIS: u32 = 41;
/// The code point of an opening square bracket.
const OPENING_BRACKET: u32 = 91;
/// The code point of a closing square bracket.
const CLOSING_BRACKET: u32 = 93;
/// The code point of a semicolon.
const SEMICOLON: u32 = 59;
/// The code point of a line feed.
const LINE_FEED: u32 = 10;
/// The item keywords that declare a name inside a body.
const ITEM_KEYWORDS: [&str; 8] = [
    "const", "enum", "fn", "static", "struct", "trait", "type", "union",
];
/// The words a declaration may write between its keyword and its name.
const WORDS_BEFORE_A_NAME: [&str; 6] = ["async", "const", "extern", "fn", "mut", "unsafe"];
/// The words a function writes after a leading `const`.
const WORDS_OF_A_FUNCTION_AFTER_CONST: [&str; 4] = ["async", "extern", "fn", "unsafe"];

/// One `mod` declaration a text writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ModuleDeclaration = { name: string; namesAFile: boolean; enclosing: number; body: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleDeclaration {
    /// The module's name.
    pub name: String,
    /// Whether the declaration is `mod name;` and names another file.
    pub names_a_file: bool,
    /// The bracket whose body the declaration stands in,
    /// or -1 at file top level.
    pub enclosing: isize,
    /// The bracket the declaration's own body opens,
    /// or -1 for a file module.
    pub body: isize,
}

/// One name a body declares by an item keyword.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ItemDeclaration = { name: string; enclosing: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemDeclaration {
    /// The declared name.
    pub name: String,
    /// The bracket of the body that writes the declaration.
    pub enclosing: isize,
}

/// What the `mod` declarations,
/// item keywords,
/// macro bodies and published imports of one text say.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ModuleShape = {
///   declarations: readonly ModuleDeclaration[];
///   enclosingOfLine: readonly number[];
///   offsetOfLine: readonly number[];
///   macroHeldBy: readonly number[];
///   items: readonly ItemDeclaration[];
///   publishedImportsHeldBy: readonly number[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleShape {
    /// The `mod` declarations in source order.
    pub declarations: Vec<ModuleDeclaration>,
    /// The bracket each line starts inside.
    pub enclosing_of_line: Vec<isize>,
    /// The character offset each line starts at.
    pub offset_of_line: Vec<usize>,
    /// The body bracket each `macro_rules!` body stands in.
    pub macro_held_by: Vec<isize>,
    /// The names declared by item keywords,
    /// in source order.
    pub items: Vec<ItemDeclaration>,
    /// The body bracket of every body holding a `use` with a visibility.
    pub published_imports_held_by: Vec<isize>,
}

/// Whether a word is in a fixed list.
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

/// Whether a code point opens one of the three bracket pairs.
fn is_opening_delimiter(code: u32) -> bool {
    return code == OPENING_BRACE || code == OPENING_PARENTHESIS || code == OPENING_BRACKET;
}

/// Whether a code point closes one of the three bracket pairs.
fn is_closing_delimiter(code: u32) -> bool {
    return code == CLOSING_BRACE || code == CLOSING_PARENTHESIS || code == CLOSING_BRACKET;
}

/// The place of the next bracket opened after one place.
fn place_of_the_next_bracket(
    chars: &[char],
    at: usize,
) -> Option<usize> {
    for place in at..chars.len() {
        if is_opening_delimiter(char_at(chars, place)) {
            return Some(place);
        }
    }
    return None;
}

/// The name an item keyword declares,
/// past the words and optional `extern "C"` literal before it.
fn declared_name_at(
    chars: &[char],
    at: usize,
) -> Option<String> {
    let mut cursor: usize = after_blanks_chars(chars, at);
    loop {
        let (word, after_word) = name_at_chars(chars, cursor);
        let name = word?;
        if !word_in(&WORDS_BEFORE_A_NAME, &name) {
            return Some(name);
        }
        cursor = after_blanks_chars(chars, after_word);
        if char_at(chars, cursor) == DOUBLE_QUOTE_CODE {
            if let Some(after_literal) = after_literal_chars(chars, cursor) {
                cursor = after_blanks_chars(chars, after_literal);
            } else {
                cursor = after_blanks_chars(chars, cursor);
            }
        }
    }
}

/// Whether one name stands inside a bracket that is a macro body or inside one.
fn stood_in_a_macro_body(
    stack: &[isize],
    macro_bodies: &[isize],
) -> bool {
    for index in stack {
        if macro_bodies.contains(index) {
            return true;
        }
    }
    return false;
}

/// Read the `mod` declarations,
/// item names,
/// macro bodies,
/// published imports and line bodies of one blanked code text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// moduleShapeOf({ text });
/// ```
pub fn module_shape_of(text: &str) -> ModuleShape {
    let chars: Vec<char> = characters_of(text);
    let mut declarations: Vec<ModuleDeclaration> = Vec::new();
    let mut enclosing_of_line: Vec<isize> = vec![-1];
    let mut offset_of_line: Vec<usize> = vec![0];
    let mut enclosing: Vec<isize> = Vec::new();
    let mut stack: Vec<isize> = Vec::new();
    let mut macro_bodies: Vec<isize> = Vec::new();
    let mut macro_held_by: Vec<isize> = Vec::new();
    let mut items: Vec<ItemDeclaration> = Vec::new();
    let mut published_imports_held_by: Vec<isize> = Vec::new();
    let mut publication_stands: bool = false;
    let mut at: usize = 0;
    let mut macro_bracket_at: isize = -1;
    while at < chars.len() {
        let code: u32 = char_at(&chars, at);
        if code == LINE_FEED {
            enclosing_of_line.push(stack.last().copied().unwrap_or(-1));
            offset_of_line.push(at + 1);
            at += 1;
            continue;
        }
        if is_opening_delimiter(code) {
            if code == OPENING_BRACE {
                publication_stands = false;
            }
            let index: isize = enclosing.len() as isize;
            let parent: isize = stack.last().copied().unwrap_or(-1);
            enclosing.push(parent);
            stack.push(index);
            if at as isize == macro_bracket_at {
                macro_bodies.push(index);
                macro_held_by.push(parent);
                macro_bracket_at = -1;
            }
            at += 1;
            continue;
        }
        if is_closing_delimiter(code) {
            if code == CLOSING_BRACE {
                publication_stands = false;
            }
            stack.pop();
            at += 1;
            continue;
        }
        if code == SEMICOLON {
            publication_stands = false;
        }
        if !starts_a_name(code) {
            at += 1;
            continue;
        }
        let (word, after_word) = name_at_chars(&chars, at);
        let Some(word_name) = word else {
            at += 1;
            continue;
        };
        at = after_word;
        if word_name == "macro_rules" {
            if let Some(bracket_at) = place_of_the_next_bracket(&chars, at) {
                macro_bracket_at = bracket_at as isize;
                at = bracket_at;
            }
            continue;
        }
        if word_name == "pub" {
            publication_stands = true;
            continue;
        }
        if word_name == "use" {
            if !publication_stands {
                continue;
            }
            published_imports_held_by.push(stack.last().copied().unwrap_or(-1));
            publication_stands = false;
            continue;
        }
        if word_in(&ITEM_KEYWORDS, &word_name) {
            if stood_in_a_macro_body(&stack, &macro_bodies) {
                continue;
            }
            let following_at: usize = after_blanks_chars(&chars, at);
            let (following, _) = name_at_chars(&chars, following_at);
            let is_the_const_of_a_function: bool = word_name == "const"
                && following
                    .as_deref()
                    .is_some_and(|name| return word_in(&WORDS_OF_A_FUNCTION_AFTER_CONST, name));
            if is_the_const_of_a_function {
                continue;
            }
            if let Some(declared_name) = declared_name_at(&chars, at) {
                items.push(ItemDeclaration {
                    name: declared_name,
                    enclosing: stack.last().copied().unwrap_or(-1),
                });
            }
            continue;
        }
        if word_name != "mod" {
            continue;
        }
        if stood_in_a_macro_body(&stack, &macro_bodies) {
            continue;
        }
        let named_at: usize = after_blanks_chars(&chars, at);
        let (named, after_named) = name_at_chars(&chars, named_at);
        let Some(module_name) = named else {
            continue;
        };
        let terminator_at: usize = after_blanks_chars(&chars, after_named);
        let terminator: u32 = char_at(&chars, terminator_at);
        if terminator != OPENING_BRACE && terminator != SEMICOLON {
            continue;
        }
        declarations.push(ModuleDeclaration {
            name: module_name,
            names_a_file: terminator == SEMICOLON,
            enclosing: stack.last().copied().unwrap_or(-1),
            body: if terminator == OPENING_BRACE {
                enclosing.len() as isize
            } else {
                -1
            },
        });
    }
    return ModuleShape {
        declarations,
        enclosing_of_line,
        offset_of_line,
        macro_held_by,
        items,
        published_imports_held_by,
    };
}
