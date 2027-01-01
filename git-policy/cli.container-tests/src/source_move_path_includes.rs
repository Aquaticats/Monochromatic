//! What:
//!  The include literals,
//!  braced `use` prefixes and `super::` paths one file's rewrite needs,
//!  and the changed lines between two texts.
//! Why:
//!  Each of these rewrites answers one construct a file writes,
//!  and the mover calls them before its single text pass.
//!  Captured from `native-source-folder-move-includes-and-path-attributes.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { includeRewritesOf, bracedUseRewritesOf, superRewritesOf, changedLines } from './native-source-folder-move-includes-and-path-attributes.ts';
//! ```

/// Import the test for a character JavaScript trims.
use monochromatic_javascript_text::is_javascript_whitespace as is_js_whitespace;

/// Import the byte starts-with scanner.
use crate::source_move_path_lexing::starts_with_at;
/// Import path helpers.
use crate::source_move_path_paths::{
    dirname,
    join_path,
    relative_path,
};
/// One include macro's name and the path literal just after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IncludeMatch = { path: string; pathStart: number; pathEnd: number; end: number };
/// ```
struct IncludeMatch {
    /// The literal path between the quotes.
    path: String,
    /// Where the whole call ends after its closing bracket.
    end: usize,
}

/// What:
///  `INCLUDE_MACROS` names the include macro names the TypeScript scan reads.
///  Its sibling the quoted literal beside it is only a path once one of these names precedes it.
/// Why:
///  only `include_str!`,
///  `include_bytes!` and `include!` take a path a move rewrites.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INCLUDE_MACROS = ['include_str!', 'include_bytes!', 'include!'];
/// ```
const INCLUDE_MACROS: [&str; 3] = ["include_str!", "include_bytes!", "include!"];

/// What:
///  `include_match_at` reads one include macro call at a byte offset,
///  its quoted path and where the whole call ends.
/// Why:
///  the rewrite replaces only the literal of a complete call and resumes after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /include(?:Str|Bytes)?!\(\s*"([^"]+)"\s*\)/.exec(text.slice(at));
/// ```
fn include_match_at(
    text: &str,
    at: usize,
) -> Option<IncludeMatch> {
    let macro_name: &str = INCLUDE_MACROS
        .iter()
        .find(|name| return starts_with_at(text, at, name))?;
    let mut cursor: usize = at + macro_name.len();
    cursor = after_spaces(text, cursor);
    if text.as_bytes().get(cursor) != Some(&b'(') {
        return None;
    }
    cursor = after_spaces(text, cursor + 1);
    if text.as_bytes().get(cursor) != Some(&b'"') {
        return None;
    }
    let path_start: usize = cursor + 1;
    let close_offset: usize = text[path_start..].find('"')?;
    let path_end: usize = path_start + close_offset;
    if path_end == path_start {
        return None;
    }
    cursor = after_spaces(text, path_end + 1);
    if text.as_bytes().get(cursor) != Some(&b')') {
        return None;
    }
    return Some(IncludeMatch {
        path: text[path_start..path_end].to_string(),
        end: cursor + 1,
    });
}

/// What:
///  `after_spaces` advances past JavaScript whitespace characters starting at one byte offset.
/// Why:
///  a call written with spaces around its bracket and quote is still a match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let cursor = at; while (/\s/.test(text[cursor])) cursor++;
/// ```
fn after_spaces(
    text: &str,
    at: usize,
) -> usize {
    let mut cursor: usize = at;
    for character in text[at..].chars() {
        if !is_js_whitespace(character) {
            break;
        }
        cursor += character.len_utf8();
    }
    return cursor;
}

/// The relative `include_str!`,
/// `include_bytes!` and `include!` paths one file needs rewritten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// includeRewritesOf({ source, newSource, text, movedPaths });
/// ```
pub fn include_rewrites_of(
    source: &str,
    new_source: &str,
    text: &str,
    moved_paths: &[(String, String)],
) -> Vec<(String, String)> {
    let mut rewrites: Vec<(String, String)> = Vec::new();
    let mut at: usize = 0;
    while at < text.len() {
        let matched: Option<IncludeMatch> = include_match_at(text, at);
        let include: IncludeMatch = match matched {
            Some(value) => value,
            None => {
                at += 1;
                continue;
            }
        };
        at = include.end;
        if include.path.is_empty() || include.path.starts_with('/') {
            continue;
        }
        let target: String = join_path(&dirname(source), &include.path);
        let after: String = moved_paths
            .iter()
            .find(|(key, _value)| return key == &target)
            .map(|(_key, value)| return value.clone())
            .unwrap_or_else(|| return target.clone());
        let rewritten: String = relative_path(&dirname(new_source), &after).replace('\\', "/");
        if rewritten == include.path {
            continue;
        }
        match rewrites
            .iter_mut()
            .find(|(named, _value)| return named == &include.path)
        {
            Some((_named, value)) => *value = rewritten,
            None => rewrites.push((include.path.clone(), rewritten)),
        }
    }
    return rewrites;
}

/// The lines whose text changed between two readings of one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// changedLines({ before, after });
/// ```
pub fn changed_lines(
    before: &str,
    after: &str,
) -> Vec<usize> {
    let was: Vec<&str> = before.split('\n').collect();
    let now: Vec<&str> = after.split('\n').collect();
    let count: usize = std::cmp::max(was.len(), now.len());
    let mut lines: Vec<usize> = Vec::new();
    for position in 0..count {
        if was.get(position) != now.get(position) {
            lines.push(position + 1);
        }
    }
    return lines;
}
