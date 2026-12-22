//! What:
//!  The declaration of one item in one file's code and every item name a code text declares.
//! Why:
//!  Step 2 of the crate split names item declarations and their signatures,
//!  and a comment,
//!  doc line,
//!  string or `use` line must not count as a declaration.
//!  The captured scanner reads lines through modifiers and reports UTF-16 code-unit positions,
//!  so this port walks code units without regular expressions.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-declarations-in-a-text.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { declarationOf, declaredItemsIn, type ItemDeclaration } from './the-crate-split-rounds-left-declarations-in-a-text.ts';
//! ```

/// Import the line splitter,
/// word scanner and name-unit predicate shared with the syntax scans.
/// What:
///     `lines_of` and `words_of` come from the placement line module,
///     and `is_name_unit` tests one ASCII UTF-16 code unit as a Rust name character.
///     A local scan would duplicate the captured ASCII name rules.
/// Why:
///     The declaration scanner walks the same lines and words as its sibling scans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { linesOf, wordsOf } from './the-crate-split-rounds-left-lines.ts';
/// ```
use crate::split_syntax_in_code_lines::{
    is_name_unit,
    lines_of,
    words_of,
};
/// Import UTF-16 position helpers matching JavaScript string indexing.
/// What:
///     `js_slice` slices between UTF-16 positions and `slice_from_unit` takes the suffix from one position.
///     Their sibling `str::get` counts UTF-8 bytes instead.
/// Why:
///     Declaration positions and signature slices follow the captured JavaScript code-unit offsets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// code.slice(at, end);
/// ```
use crate::module_index_text_units::{
    js_slice,
    slice_from_unit,
    utf16_len,
};
/// Import the shared ECMAScript trimming rule.
/// What:
///     `trim_javascript_whitespace` removes the ECMAScript whitespace set from both ends.
///     The sibling `str::trim` differs on U+FEFF and U+0085.
/// Why:
///     The captured `signatureFrom` ends with `trim()` on the slice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// signature.trim();
/// ```
use crate::rented_options_javascript_text::trim_javascript_whitespace;

/// Keywords that open an item declaration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ITEM_KEYWORDS = new Set(['const', 'enum', 'fn', 'mod', 'static', 'struct', 'trait', 'type', 'union']);
/// ```
const ITEM_KEYWORDS: [&str; 9] = [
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

/// Words that may stand before an item keyword in a declaration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEFORE_AN_ITEM = new Set(['pub', 'crate', 'super', 'self', 'in', 'const', 'unsafe', 'async', 'default', 'dyn', 'extern', 'impl', 'move']);
/// ```
const BEFORE_AN_ITEM: [&str; 13] = [
    "pub",
    "crate",
    "super",
    "self",
    "in",
    "const",
    "unsafe",
    "async",
    "default",
    "dyn",
    "extern",
    "impl",
    "move",
];

/// One item declaration with its place and signature text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ItemDeclaration = { at: number; signature: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemDeclaration {
    /// The UTF-16 code-unit position in the code where the declaration keyword begins.
    pub at: usize,
    /// The text from the keyword to the body's opening brace or semicolon.
    pub signature: String,
}

/// One word of a line with its UTF-16 code-unit start and end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacedWord = { text: string; at: number; after: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
struct PlacedWord {
    /// The word's name characters.
    text: String,
    /// The UTF-16 position where the word begins.
    at: usize,
    /// The UTF-16 position just after the word ends.
    after: usize,
}

/// Every word of one line with its UTF-16 code-unit start and end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placedWordsOf({ line }): PlacedWord[]
/// ```
fn placed_words_of(line: &str) -> Vec<PlacedWord> {
    // What: `units` is the line's UTF-16 code units, matching JavaScript positions.
    // Why:  each placed word records code-unit offsets and the captured predicate reads code units.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // line.length;
    // ```
    let units: Vec<u16> = line.encode_utf16().collect();
    // The words found so far, in line order.
    let mut words: Vec<PlacedWord> = Vec::new();
    // Where the current word began, or nothing between words.
    let mut open: Option<usize> = None;
    let mut index: usize = 0;
    while index <= units.len() {
        // What: `in_name` says whether the code unit at `index` may stand in a Rust name.
        // Why:  a closing position past the line's end is never a name character.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const inName = index < line.length && isNameCharacter({ line, index });
        // ```
        let in_name: bool = match units.get(index) {
            Some(found) => is_name_unit(*found),
            None => false,
        };
        if in_name {
            if open.is_none() {
                open = Some(index);
            }
            index += 1;
            continue;
        }
        if let Some(start) = open {
            // What: `text` decodes the ASCII name-unit run between the word's bounds.
            // Why:  every accepted name unit is ASCII, so the slice is a valid Rust string.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // line.slice(start, index);
            // ```
            let text: String = String::from_utf16_lossy(&units[start..index]);
            words.push(PlacedWord {
                text,
                at: start,
                after: index,
            });
            open = None;
        }
        index += 1;
    }
    return words;
}

/// The UTF-16 position of the word declaring an item of one name on one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function declarationWordIn({ line, name }): { at?: number }
/// ```
fn declaration_word_in(
    line: &str,
    name: &str,
) -> Option<usize> {
    let words: Vec<PlacedWord> = placed_words_of(line);
    for (index, keyword) in words.iter().enumerate() {
        if !ITEM_KEYWORDS.contains(&keyword.text.as_str()) {
            continue;
        }
        // What: `next` is the word after the keyword, which must spell the asked name.
        // Why:  the keyword declares the name when the following word equals it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = words[index + 1];
        // if (next?.text !== name) continue;
        // ```
        let next: Option<&PlacedWord> = words.get(index + 1);
        let is_named: bool = match next {
            Some(found) => found.text == name,
            None => false,
        };
        if !is_named {
            continue;
        }
        // Whether every word before the keyword is an allowed declaration modifier.
        let allowed: bool = words[..index]
            .iter()
            .all(|word| return BEFORE_AN_ITEM.contains(&word.text.as_str()));
        if !allowed {
            continue;
        }
        return Some(keyword.at);
    }
    return None;
}

/// Convert a code-unit position to the signed position the shared slice helper takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const signed = at;
/// ```
fn unit_position(value: usize) -> isize {
    // What: `isize::try_from` widens or narrows the unsigned position to `isize`.
    // Why:  the shared JavaScript slice helper takes signed positions for its clamping rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const signed: number = value;
    // ```
    let signed: isize = isize::try_from(value).expect("UTF-16 position fits in isize");
    return signed;
}

/// What one declaration writes from its keyword to its body or semicolon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signatureFrom({ code, at }): string
/// ```
fn signature_from(
    code: &str,
    at: usize,
) -> String {
    // What: `suffix` is the text from the declaration's start through the code's end.
    // Why:  `Array.from` in the captured function walks code points of that suffix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const suffix = code.slice(at);
    // ```
    let suffix: String = slice_from_unit(code, at);
    let characters: Vec<char> = suffix.chars().collect();
    // How many parenthesis lists the scan stands inside.
    let mut depth: i32 = 0;
    // Where the scan stops, when it finds a body brace or semicolon outside parentheses.
    let mut stop: Option<usize> = None;
    for (index, character) in characters.iter().enumerate() {
        if *character == '(' {
            depth += 1;
            continue;
        }
        if *character == ')' {
            depth -= 1;
            continue;
        }
        if depth > 0 {
            continue;
        }
        if *character == '{' || *character == ';' {
            stop = Some(index);
            break;
        }
    }
    // What: `end` is the UTF-16 end position the captured slice uses, or the code's whole length.
    // Why:  a found stop is a code-point count added to the code-unit start, as the captured code does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const end = stop === -1 ? code.length : at + stop;
    // ```
    let end: usize = match stop {
        Some(index) => at + index,
        None => utf16_len(code),
    };
    // What: `written` is the code-unit slice between the start and end positions.
    // Why:  JavaScript `slice` clamps both bounds in code units before trimming.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = code.slice(at, end);
    // ```
    let written: String = js_slice(code, unit_position(at), unit_position(end));
    return trim_javascript_whitespace(&written).to_string();
}

/// The declaration of one item read from one file's code,
/// or nothing when no line declares it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function declarationOf({ code, name }): { declaration?: ItemDeclaration }
/// ```
pub fn declaration_of(
    code: &str,
    name: &str,
) -> Option<ItemDeclaration> {
    let lines: Vec<String> = lines_of(code);
    // Where each line begins in UTF-16 code units.
    let mut starts: Vec<usize> = Vec::new();
    let mut offset: usize = 0;
    for line in &lines {
        starts.push(offset);
        offset += utf16_len(line) + 1;
    }
    for (line_index, line) in lines.iter().enumerate() {
        let found: Option<usize> = declaration_word_in(line, name);
        if let Some(at_in_line) = found {
            // What: `line_start` is where the declaring line begins in the whole code.
            // Why:  the declaration's position adds the keyword's offset to that line start.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const lineStart = place.starts[found] ?? 0;
            // ```
            let line_start: usize = match starts.get(line_index) {
                Some(found_start) => *found_start,
                None => 0,
            };
            let at: usize = line_start + at_in_line;
            return Some(ItemDeclaration {
                at,
                signature: signature_from(code, at),
            });
        }
    }
    return None;
}

/// Every item name one file's code declares,
/// in line and word order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function declaredItemsIn({ code }): string[]
/// ```
pub fn declared_items_in(code: &str) -> Vec<String> {
    // The item names found so far.
    let mut names: Vec<String> = Vec::new();
    for line in lines_of(code) {
        let words: Vec<String> = words_of(&line);
        // What: `limit` is the last index that still has a following word for the name.
        // Why:  a keyword with no following word declares no name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let index = 0; index < words.length - 1; index += 1)
        // ```
        let limit: usize = words.len().saturating_sub(1);
        for index in 0..limit {
            let keyword: &String = &words[index];
            if !ITEM_KEYWORDS.contains(&keyword.as_str()) {
                continue;
            }
            let allowed: bool = words[..index]
                .iter()
                .all(|word| return BEFORE_AN_ITEM.contains(&word.as_str()));
            if !allowed {
                continue;
            }
            // What: `next` is the word after the keyword, which is the name it declares.
            // Why:  the keyword declares that word's text as an item name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const declared = words[index + 1]?.text;
            // if (declared !== undefined) names.push(declared);
            // ```
            let next: Option<&String> = words.get(index + 1);
            if let Some(declared) = next {
                names.push(declared.clone());
            }
        }
    }
    return names;
}
