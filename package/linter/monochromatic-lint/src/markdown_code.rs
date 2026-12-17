//! What:
//!  Code-fence checks over exact authored source:
//!  language normalization and non-closing delimiters.
//! Why:
//!  Indented code stays unchanged,
//!  unlabeled rustdoc fences must retain Rust semantics,
//!  and a labelled line inside a fence must not silently swallow the prose after it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // MD040 inserts text normally, rust inside rustdoc; labelled inner delimiters are reported.
//! ```

/// Import the diagnostic and severity types that code-fence checks report through.
use crate::diagnostic::{
    Diagnostic,
    Severity,
};
/// Import the edit type that a code-fence repair is written as.
use crate::edits::Edit;
/// Import the finding constructors that turn a located problem into a diagnostic.
use crate::markdown_finding::{
    finding,
    finding_at,
};
/// Import the parsed Markdown source that fence positions are read from.
use crate::markdown_source::MarkdownSource;
/// Import native code data and shared finding construction.
use satteri_ast::mdast::{
    MdastNodeType,
    decode_code_data,
};

/// What:
///  Return a fenced opener's absolute marker end,
///  independent of its language label.
/// Why:
///  Native fenced-code spans already begin at the marker,
///  excluding indentation/container prefixes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fenceMarkerEnd(context, id): number | undefined;
/// ```
pub(crate) fn fence_marker_end(
    context: &MarkdownSource,
    id: u32,
) -> Option<usize> {
    // Copy the native start offset and borrow exact authored bytes, not normalized code content.
    let (start, _): (usize, usize) = context.offsets(id);
    let written: &str = context.slice(id);
    if !written.starts_with("```") && !written.starts_with("~~~") {
        // None means indented code, not a fenced opener lacking a language label.
        return None;
    }
    // Marker presence proves this byte exists; its consecutive run determines the insertion boundary.
    let marker: u8 = written.as_bytes()[0];
    let mut width: usize = 0;
    for byte in written.bytes() {
        if byte != marker {
            break;
        }
        width += 1;
    }
    // Some carries the verified absolute boundary after the complete marker run.
    return Some(start + width);
}

/// Add a language label to an unlabeled fence without changing its body or trailing opener whitespace.
pub fn fenced_code_language(
    context: &MarkdownSource,
    severity: Severity,
    rustdoc: bool,
) -> Vec<Diagnostic> {
    let mut findings = Vec::new();
    for id in context.visible_nodes() {
        if context.kind(*id) != MdastNodeType::Code {
            continue;
        }
        let data = decode_code_data(context.data(*id));
        if !data.lang.is_empty() {
            continue;
        }
        let Some(offset) = fence_marker_end(context, *id) else {
            continue;
        };
        let label = if rustdoc { "rust" } else { "text" };
        findings.push(finding(
            context,
            *id,
            "markdown/fenced-code-language",
            severity,
            String::from("Fenced code block has no language label."),
            Some(Edit {
                start: offset,
                end: offset,
                replacement: String::from(label),
            }),
        ));
    }
    return findings;
}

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
    let run: usize = rest
        .chars()
        .take_while(|character| return *character == marker)
        .count();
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
        let Some((marker, outer_length, _)) =
            lines.first().and_then(|line| return fence_parts(line.1))
        else {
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
mod non_closing_fence_delimiter_tests;
