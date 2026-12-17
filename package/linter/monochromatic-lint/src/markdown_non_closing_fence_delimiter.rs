//! What:
//!  Report a fence delimiter inside a larger fenced code block that carries an info string.
//! Why:
//!  A closing fence has only its marker characters,
//!  so a shorter labelled line inside a longer fence stays code content and can swallow headings and prose that were
//!  meant to follow it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Scan each fenced node's authored lines as nested fences and report the first unclosed labelled delimiter.
//! ```

/// Import the diagnostic and severity types this rule reports through.
use crate::diagnostic::{
    Diagnostic,
    Severity,
};
/// Import the fence opener check that excludes indented code.
use crate::markdown_code::fence_marker_end;
/// Import the located finding constructor.
use crate::markdown_finding::finding_at;
/// Import the parsed Markdown source with exact authored bytes.
use crate::markdown_source::MarkdownSource;
/// Import the node kind that marks a fenced code block.
use satteri_ast::mdast::MdastNodeType;

/// The rule identifier and its remedy.
pub(crate) const ID: &str = "markdown/non-closing-fence-delimiter";

/// What the finding tells the author,
/// without guessing which fence was intended.
const MESSAGE: &str = "A fence delimiter inside a code block carries an info string; a backtick or tilde line with a language label cannot close an open fence, so later prose stays code.";

/// One authored line's relative byte offset and text without its line feed.
fn authored_lines(written: &str) -> Vec<(usize, &str)> {
    let mut lines: Vec<(usize, &str)> = Vec::<(usize, &str)>::new();
    let mut offset: usize = 0;
    for part in written.split_inclusive('\n') {
        let text: &str = part.strip_suffix('\n').unwrap_or(part);
        lines.push((offset, text));
        offset += part.len();
    }
    return lines;
}

/// A line's fence marker,
///  run length and whether it carries an info string,
///  or nothing when the line has four or more leading spaces or no marker run of three.
fn fence_parts(line: &str) -> Option<(char, usize, bool)> {
    let text: &str = line.strip_suffix('\r').unwrap_or(line);
    let mut indent: usize = 0;
    for byte in text.bytes() {
        if byte == b' ' && indent < 4 {
            indent += 1;
        } else {
            break;
        }
    }
    if indent > 3 {
        return None;
    }
    let rest: &str = &text[indent..];
    let marker: char = rest.chars().next()?;
    if marker != '`' && marker != '~' {
        return None;
    }
    let mut run: usize = 0;
    for character in rest.chars() {
        if character != marker {
            break;
        }
        run += 1;
    }
    if run < 3 {
        return None;
    }
    let info: bool = !rest[run..].trim().is_empty();
    return Some((marker, run, info));
}

/// What:
///  The authored line index and relative offset of the first delimiter that looks like a closer of an open fence
///  but carries an info string,
///  so it cannot close that fence.
/// Why:
///  A labelled line with at least the open fence's run length is an attempted closer of the outer block,
///  and a labelled line seen while an inner labelled fence is open is an attempted closer of that inner fence.
///  A shorter labelled line inside a larger block stays quiet,
///  because a diff or Markdown example legitimately holds such an unpaired fragment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function suspiciousDelimiter(lines, marker, outerLength): { index: number; offset: number } | null;
/// ```
fn suspicious_delimiter(
    lines: &[(usize, &str)],
    marker: char,
    outer_length: usize,
) -> Option<(usize, usize)> {
    let mut inner: Option<usize> = None;
    for (index, entry) in lines.iter().enumerate().skip(1) {
        let (offset, line): (usize, &str) = *entry;
        let Some((line_marker, length, info)) = fence_parts(line) else {
            continue;
        };
        if line_marker != marker {
            continue;
        }
        if info && length >= outer_length {
            return Some((index, offset));
        }
        match inner {
            None => {
                if info {
                    inner = Some(length);
                }
            }
            Some(inner_length) => {
                if !info && length >= inner_length {
                    inner = None;
                } else if info && length >= inner_length {
                    return Some((index, offset));
                }
            }
        }
    }
    return None;
}

/// Report each fenced code block whose authored body holds a labelled delimiter that cannot close an open fence.
pub fn non_closing_fence_delimiter(
    context: &MarkdownSource,
    severity: Severity,
) -> Vec<Diagnostic> {
    let mut findings: Vec<Diagnostic> = Vec::<Diagnostic>::new();
    for id in context.visible_nodes() {
        if context.kind(*id) != MdastNodeType::Code || fence_marker_end(context, *id).is_none() {
            continue;
        }
        let written: &str = context.slice(*id);
        let lines: Vec<(usize, &str)> = authored_lines(written);
        let Some(first) = lines.first() else {
            continue;
        };
        let Some((marker, outer_length, _)) = fence_parts(first.1) else {
            continue;
        };
        let Some((index, relative)) = suspicious_delimiter(lines.as_slice(), marker, outer_length)
        else {
            continue;
        };
        let (start, _end): (usize, usize) = context.offsets(*id);
        let line_length: usize = lines[index].1.trim_end_matches('\r').len();
        findings.push(finding_at(
            context,
            context.span(start + relative, line_length),
            ID,
            severity,
            String::from(MESSAGE),
            None,
        ));
    }
    return findings;
}

/// Delimiter controls are test-only.
#[cfg(test)]
#[path = "markdown_non_closing_fence_delimiter_tests.rs"]
mod tests;
