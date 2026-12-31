//! What:
//!  The line scans of Rust code the split's rounds read:
//!  a type declaration,
//!  a field,
//!  a parameter,
//!  a re-export,
//!  and one text with its comments and literals blanked.
//! Why:
//!  Round 1 asks for item declarations,
//!  round 4 for the call shapes step 4 left and round 6 for re-exports outside an index file.
//!  Every scan is written out without a regular expression,
//!  and positions count UTF-16 code units like the captured TypeScript.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-code-scans.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { declaresAType, reExportedPathOf, reExportsAName, textOutsideItsCommentsAndLiterals, writesField, writesParameter } from './the-crate-split-rounds-left-code-scans.ts';
//! ```

/// Import the trim of the start as JavaScript does it.
use monochromatic_javascript_text::trim_javascript_start as trim_start_javascript;

/// Import the shared UTF-16 length helper.
/// What:
///     `utf16_len` counts JavaScript string code units.
///     The sibling `str::len` counts UTF-8 bytes and diverges after non-ASCII text.
/// Why:
///     Re-export positions and leading indent widths are UTF-16 code-unit offsets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.length;
/// ```
use crate::module_index_text_units::utf16_len;
/// Import the non-code piece scanner from the comments module.
/// What:
///     `non_code_pieces_in` finds every literal,
/// line comment and block comment with UTF-16 positions.
///     The sibling `source_placement_code_regions::code_in` replaces each piece with one space and drops line feeds,
///     so it would not keep every line at its own length.
/// Why:
///     `textOutsideItsCommentsAndLiterals` blanks each code unit of every piece while keeping line feeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nonCodePiecesIn } from './the-crate-split-rounds-left-comments-of-a-text.ts';
/// ```
use crate::split_syntax_in_code_comments::non_code_pieces_in;
/// Import the word scanner and JavaScript leading-trim helper from the shared line module.
/// What:
///     `words_of` collects ASCII Rust names and `trim_start_javascript` removes ECMAScript leading whitespace.
///     Their sibling `str::split_whitespace` would split on Unicode whitespace and lose punctuation boundaries.
/// Why:
///     The captured declaration and parameter scans read words and trimmed continuations through those rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { trimStartJavaScript, wordsOf } from './the-crate-split-rounds-left-lines.ts';
/// ```
use crate::split_syntax_in_code_lines::words_of;
/// Import the shared ECMAScript trimming rule.
/// What:
///     `trim_javascript_whitespace` trims the JavaScript whitespace set from both ends.
///     The sibling `str::trim` differs on U+FEFF and U+0085.
/// Why:
///     The captured scans call JavaScript `trim` on lines and re-export paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// line.trim();
/// ```
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;

/// Words that may stand before `struct` or `enum` in a type declaration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BEFORE_A_DECLARATION = new Set(['pub', 'crate', 'super', 'self', 'in', 'const', 'unsafe']);
/// ```
const BEFORE_A_DECLARATION: [&str; 7] = ["pub", "crate", "super", "self", "in", "const", "unsafe"];

/// The three visibility spellings a re-export line may carry,
/// with their keyword.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RE_EXPORT_KEYWORDS = ['pub use ', 'pub(crate) use ', 'pub(super) use '];
/// ```
const RE_EXPORT_KEYWORDS: [&str; 3] = ["pub use ", "pub(crate) use ", "pub(super) use "];

/// Code unit of line feed,
/// which a blanked piece keeps so every line stays in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINE_FEED = 10;
/// ```
const LINE_FEED: u16 = 10;
/// Code unit of a space,
/// which replaces every other code unit of a blanked piece.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SPACE = 32;
/// ```
const SPACE: u16 = 32;

/// One line's re-export path and the UTF-16 position where it begins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReExportedPath = { path: string; at: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReExportedPath {
    /// The path text after the visibility and `use` keyword,
    /// trimmed at both ends.
    pub path: String,
    /// The UTF-16 code-unit position in the original line where the path begins.
    pub at: usize,
}

/// Whether one line declares a struct or enum under one of the given names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function declaresAType({ line, names }): boolean
/// ```
pub fn declares_a_type(
    line: &str,
    names: &[&str],
) -> bool {
    // What: `trimmed` is the line without leading and trailing ECMAScript whitespace.
    // Why:  the captured scan trims the line before splitting it into words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = line.trim();
    // ```
    let trimmed: &str = trim_javascript_whitespace(line);
    let words: Vec<String> = words_of(trimmed);
    let limit: usize = words.len().saturating_sub(1);
    for index in 0..limit {
        let keyword: &String = &words[index];
        if keyword != "struct" && keyword != "enum" {
            continue;
        }
        // What: `next` is the word after the keyword, which names the declared type.
        // Why:  only a keyword whose next word is one of the asked names declares that type.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!names.includes(words[index + 1] ?? '')) continue;
        // ```
        let next: Option<&String> = words.get(index + 1);
        let named: bool = match next {
            Some(found) => names.contains(&found.as_str()),
            None => false,
        };
        if !named {
            continue;
        }
        let allowed: bool = words[..index]
            .iter()
            .all(|word| return BEFORE_A_DECLARATION.contains(&word.as_str()));
        if !allowed {
            continue;
        }
        return true;
    }
    return false;
}

/// Whether one line writes a field of one name followed by one type word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writesField({ line, field, type }): boolean
/// ```
pub fn writes_field(
    line: &str,
    field: &str,
    type_name: &str,
) -> bool {
    let words: Vec<String> = words_of(line);
    let limit: usize = words.len().saturating_sub(1);
    for index in 0..limit {
        let at_field: bool = words[index] == field;
        let at_type: bool = words[index + 1] == type_name;
        if at_field && at_type {
            return true;
        }
    }
    return false;
}

/// Whether one line writes a parameter name followed by a colon.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writesParameter({ line, name }): boolean
/// ```
pub fn writes_parameter(
    line: &str,
    name: &str,
) -> bool {
    if name.is_empty() {
        return false;
    }
    // Where the next search for the parameter name begins.
    let mut search_from: usize = 0;
    loop {
        // What: `tail` is the unsearched suffix of the line.
        // Why:  searching the suffix finds the next occurrence after the last match.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const foundAt = line.indexOf(name, from);
        // ```
        let tail: &str = line.get(search_from..).unwrap_or_default();
        let offset: usize = match tail.find(name) {
            Some(found) => found,
            None => return false,
        };
        // Where this occurrence of the name ends.
        let after_name: usize = search_from + offset + name.len();
        // What: `rest` is the line after this occurrence of the name.
        // Why:  a colon after optional ECMAScript whitespace writes the parameter here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const after = line.slice(found.at + name.length).trimStart();
        // if (after.startsWith(':')) return true;
        // ```
        let rest: &str = line.get(after_name..).unwrap_or_default();
        let after: &str = trim_start_javascript(rest);
        if after.starts_with(':') {
            return true;
        }
        search_from = after_name;
    }
}

/// The path one line's re-export writes,
/// with its visibility and keyword taken off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reExportedPathOf(line: string): { path?: string; at?: number }
/// ```
pub fn re_exported_path_of(line: &str) -> Option<ReExportedPath> {
    // What: `unindented` is the line without leading ECMAScript whitespace.
    // Why:  the indent width is the UTF-16 length removed from the original line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unindented = line.trimStart();
    // ```
    let unindented: &str = trim_start_javascript(line);
    let indent: usize = utf16_len(line) - utf16_len(unindented);
    // What: `trimmed` is the line without leading or trailing ECMAScript whitespace.
    // Why:  the visibility keyword is recognized at the start of the trimmed line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = line.trim();
    // ```
    let trimmed: &str = trim_javascript_whitespace(line);
    for keyword in RE_EXPORT_KEYWORDS {
        if !trimmed.starts_with(keyword) {
            continue;
        }
        // What: `rest` is the trimmed line's text after the visibility keyword.
        // Why:  the path and its leading whitespace both begin there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rest = trimmed.slice(keyword.length);
        // ```
        let rest: &str = &trimmed[keyword.len()..];
        let path_start: &str = trim_start_javascript(rest);
        // How many UTF-16 code units of whitespace stand between the keyword and the path.
        let gap: usize = utf16_len(rest) - utf16_len(path_start);
        return Some(ReExportedPath {
            path: trim_javascript_whitespace(rest).to_string(),
            at: indent + keyword.len() + gap,
        });
    }
    return None;
}

/// Whether one line publishes a name with one of the three re-export visibilities.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reExportsAName(line: string): boolean { return reExportedPathOf(line).path !== undefined; }
/// ```
pub fn re_exports_a_name(line: &str) -> bool {
    return re_exported_path_of(line).is_some();
}

/// One text with every literal and comment blanked,
/// keeping every line feed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textOutsideItsCommentsAndLiterals({ text }): string
/// ```
pub fn text_outside_its_comments_and_literals(text: &str) -> String {
    let pieces = non_code_pieces_in(text);
    // What: `units` is the text's UTF-16 code units so each blanked unit keeps its exact width.
    // Why:  JavaScript loops over code units and writes one space per non-line-feed unit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const units = Array.from({ length: text.length }, (_, at) => text.charCodeAt(at));
    // ```
    let units: Vec<u16> = text.encode_utf16().collect();
    // The blanked code units built so far.
    let mut read: Vec<u16> = Vec::with_capacity(units.len());
    // Where the reading resumes after the last piece.
    let mut cursor: usize = 0;
    for piece in pieces {
        read.extend_from_slice(&units[cursor..piece.start]);
        let mut at: usize = piece.start;
        while at < piece.after {
            // What: `unit` is the piece's code unit at this position, or zero past the text.
            // Why:  only a line feed survives blanking; every other unit becomes a space.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // blanks.text += codeAt({ text, at }) === LINE_FEED ? '\n' : ' ';
            // ```
            let unit: u16 = match units.get(at) {
                Some(found) => *found,
                None => 0,
            };
            read.push(if unit == LINE_FEED { LINE_FEED } else { SPACE });
            at += 1;
        }
        cursor = piece.after;
    }
    read.extend_from_slice(&units[cursor..]);
    // What: `String::from_utf16_lossy` turns the code units back into a Rust string.
    // Why:  the code units outside pieces are the original valid text and blanked pieces are ASCII.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return read.join('');
    // ```
    return String::from_utf16_lossy(&read);
}
