//! What:
//!  The line,
//!  name,
//!  path and folding readers the split's syntax scans share.
//! Why:
//!  The lines,
//!  comments,
//!  declarations and code-scan helpers all split text the same way,
//!  and the Rust port must keep the TypeScript regular-expression-free scans and UTF-16 positions.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-lines.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { entryLines, firstFew, isNameCharacter, lastSegmentOf, linesOf, nameInTree, oneLine, wordsOf } from './the-crate-split-rounds-left-lines.ts';
//! ```

/// Import the already ported line splitter and word scanner.
/// What:
///     `lines_of` splits a text on line feeds and `words_of` collects the Rust names on one line.
///     The siblings `split_syntax_in_code_text` and `split_whitespace` would either copy them or apply Rust whitespace rules.
/// Why:
///     Both helpers already match the captured `split('\n')` and ASCII name-character scans,
///     so reusing them keeps one implementation for later consumers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { linesOf, wordsOf } from './the-crate-split-rounds-left-lines.ts';
/// ```
pub use crate::source_placement_text_lines::{
    lines_of,
    words_of,
};
/// Import the existing ASCII name-character test under a distinct local name.
/// What:
///     `is_name_character` from the placement line module accepts one byte and tests ASCII letters,
/// digits and underscore.
///     The sibling in this module accepts a line and a UTF-16 code-unit position instead.
/// Why:
///     Reusing its byte predicate keeps the accepted character set in one place while this module supplies the code-unit lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isNameCharacter as isNameCharacterByte } from './the-crate-split-rounds-left-lines.ts';
/// ```
use crate::source_placement_text_lines::is_name_character as is_name_byte;
/// Import the already ported Node POSIX base-name helper.
/// What:
///     `basename_posix` keeps the last slash-separated component,
/// or empty text for a root or empty path.
///     Its sibling `Path::file_name` returns `None` for `..` and resolves no trailing slash rules.
/// Why:
///     The captured `lastSegmentOf` calls `node:path` `basename`,
///     so this helper supplies the same answers for root,
/// empty and slash-ended paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basename } from 'node:path';
/// basename(path);
/// ```
use crate::guest_script_host_paths::basename_posix;
/// Import the existing path-based Node POSIX `relative` helper.
/// What:
///     `relative_path` normalizes two paths lexically and joins parent steps with `/`.
///     The sibling `source_move_model_node_paths::node_relative` takes strings and treats mixed absolute kinds specially.
/// Why:
///     The captured `nameInTree` works on paths and returns a tree-relative name,
///     so the `Path`-based helper matches both the signature preference and the captured relative output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { relative } from 'node:path';
/// relative(root, path).split(sep).join('/');
/// ```
use crate::source_move_visibility_source_paths::relative_path;
/// Import the shared ECMAScript trimming rule.
/// What:
///     `trim_javascript_whitespace` removes ECMAScript WhiteSpace and LineTerminator code points from both ends.
///     The sibling `str::trim` uses Rust's Unicode whitespace,
/// which keeps U+FEFF and trims U+0085 differently.
/// Why:
///     The captured helpers call JavaScript `String.prototype.trim` and `trimStart`,
///     so entry lines and re-export indents must use the ECMAScript set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim();
/// ```
use crate::rented_options_javascript_text::trim_javascript_whitespace;
/// Import filesystem path types for borrowed path input.
/// What:
///     `Path` is a borrowed filesystem path view and `PathBuf` is its owned sibling.
///     `Path` avoids copying the caller's path while `PathBuf` would take ownership.
/// Why:
///     The path helpers take borrowed inputs,
/// as the repository's API preference asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path: string;
/// ```
use std::path::Path;

/// The space,
/// tab,
/// line-feed,
/// carriage-return,
/// form-feed and vertical-tab bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WHITESPACE = new Set([' ', '\t', '\n', '\r', '\f', '\v']);
/// ```
const FOLDED_WHITESPACE: [u8; 6] = [
    b' ',
    b'\t',
    b'\n',
    b'\r',
    0x0c,
    0x0b,
];

/// How many names `firstFew` prints before it adds an ellipsis.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAMED = 3;
/// ```
const NAMED_NAMES: usize = 3;

/// Whether one UTF-16 code unit may stand in a Rust name.
///
/// What:
///     accepts ASCII letters,
///     digits and underscore through the shared byte predicate;
///     every unit above ASCII,
///     including a surrogate half,
///     is rejected.
/// Why:
///     JavaScript `String.prototype.at` reads one code unit,
///     so non-ASCII code units can never match the captured ASCII character set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isNameUnit(unit: number): boolean { return unit < 128 && isNameCharacterByte(unit); }
/// ```
pub(crate) fn is_name_unit(unit: u16) -> bool {
    if unit > 0x7f {
        return false;
    }
    // What: `unit as u8` narrows an already checked ASCII code unit to the byte predicate's input.
    // Why:  the shared predicate accepts one byte and the UTF-16 unit is known to be ASCII.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // isNameCharacterByte(unit);
    // ```
    return is_name_byte(unit as u8);
}

/// Strip leading ECMAScript whitespace and keep the trailing whitespace.
///
/// What:
///     borrows the input after its first non-JavaScript-whitespace character,
///     or empty text when every character is whitespace.
/// Why:
///     The captured `trimStart` calls keep trailing spaces while the shared helper trims both ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trimStartJavaScript(text: string): string { return text.trimStart(); }
/// ```
pub(crate) fn trim_start_javascript(text: &str) -> &str {
    // What: `trimmed` borrows the both-ends-trimmed slice through the shared ECMAScript trim.
    // Why:  finding that slice in the original gives the first non-whitespace byte offset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = trimJavaScriptWhitespace(text);
    // ```
    let trimmed: &str = trim_javascript_whitespace(text);
    if trimmed.is_empty() {
        return "";
    }
    // What: `start` is the byte offset of the first non-whitespace character.
    // Why:  leading whitespace cannot match the trimmed slice's first character, so the first occurrence is that start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = text.indexOf(trimmed);
    // ```
    let start: usize = text.find(trimmed).unwrap_or_default();
    return &text[start..];
}

/// Whether the character at one UTF-16 position of a line may stand in a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isNameCharacter({ line, index }): boolean { return NAME_CHARACTERS.has(line.at(index) ?? ''); }
/// ```
pub fn is_name_character(
    line: &str,
    index: usize,
) -> bool {
    // What: `unit` is the UTF-16 code unit at that position, or nothing past the line's end.
    // Why:  JavaScript `String.prototype.at` reads one code unit, not a UTF-8 byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = line.at(index) ?? '';
    // ```
    let unit: Option<u16> = line.encode_utf16().nth(index);
    return match unit {
        Some(found) => is_name_unit(found),
        None => false,
    };
}

/// The non-comment,
/// non-blank entry lines of one record file,
/// each trimmed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryLines({ text }): string[] { return linesOf({ text }).map((line) => line.trim()).filter((line) => line !== '' && !line.startsWith('#')); }
/// ```
pub fn entry_lines(text: &str) -> Vec<String> {
    // The trimmed entry lines found so far.
    let mut entries: Vec<String> = Vec::new();
    for line in lines_of(text) {
        // What: `trimmed` borrows the line without leading and trailing ECMAScript whitespace.
        // Why:  blank lines and indented `#` comments are recognized after trimming.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trimmed = line.trim();
        // ```
        let trimmed: &str = trim_javascript_whitespace(&line);
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        entries.push(trimmed.to_string());
    }
    return entries;
}

/// One text with every run of the captured whitespace set folded into one space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oneLine({ text }): string { return text.split(/[ \t\n\r\f\v]+/).filter(Boolean).join(' '); }
/// ```
pub fn one_line(text: &str) -> String {
    // The byte slice, whose ASCII whitespace bytes can never stand inside a UTF-8 sequence.
    let bytes: &[u8] = text.as_bytes();
    // The word slices found so far.
    let mut words: Vec<&str> = Vec::new();
    // Where the current word began, or nothing between words.
    let mut open: Option<usize> = None;
    let mut index: usize = 0;
    while index < bytes.len() {
        if FOLDED_WHITESPACE.contains(&bytes[index]) {
            if let Some(start) = open {
                words.push(&text[start..index]);
                open = None;
            }
            index += 1;
            continue;
        }
        if open.is_none() {
            open = Some(index);
        }
        index += 1;
    }
    if let Some(start) = open {
        words.push(&text[start..]);
    }
    return words.join(" ");
}

/// The last name segment of a borrowed path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastSegmentOf(path: string): string { return basename(path); }
/// ```
pub fn last_segment_of(path: &Path) -> String {
    // What: `displayed` is the path's lossy UTF-8 text for the string-only POSIX helper.
    // Why:  the captured TypeScript path is a JavaScript string, and fixture paths are UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // path.toString();
    // ```
    let displayed = path.to_string_lossy();
    return basename_posix(displayed.as_ref());
}

/// A borrowed path named relative to a borrowed root with forward slashes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nameInTree({ root, path }): string { return relative(root, path).split(sep).join('/'); }
/// ```
pub fn name_in_tree(
    root: &Path,
    path: &Path,
) -> String {
    return relative_path(root, path);
}

/// The first few names of one list,
/// with an ellipsis when more exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstFew(names: readonly string[]): string { return names.length <= 3 ? names.join(', ') : `${names.slice(0, 3).join(', ')}, ...`; }
/// ```
pub fn first_few(names: &[String]) -> String {
    if names.len() <= NAMED_NAMES {
        return names.join(", ");
    }
    // What: `&names[..NAMED_NAMES]` borrows the first three names for the joined prefix.
    // Why:  the captured sentence prints those three and an ellipsis.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // names.slice(0, 3).join(', ');
    // ```
    let shown: String = names[..NAMED_NAMES].join(", ");
    return format!("{shown}, ...");
}
