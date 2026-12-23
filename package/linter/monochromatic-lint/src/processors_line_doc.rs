//! What:
//!  Authored line-doc token coordinates,
//!  margin arithmetic and layout facts.
//! Why:
//!  A line-doc run is one virtual Markdown input,
//!  so its prefix and common margin are read before its layout is recorded.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Copy line-doc tokens after stripping conventional spacing and the run's common margin.
//! ```

/// Import immutable source snapshots used by the layout reader.
use crate::processors_model::Mapping;
/// Import exact physical line copying shared by processor adapters.
use crate::processors_lines::copy_line;

/// Native comment coordinates,
///  owned so no parser borrow escapes extraction.
pub(super) struct DocToken {
    /// Inclusive byte start of the comment token.
    pub(super) start: usize,
    /// Exclusive byte end of the comment token.
    pub(super) end: usize,
    /// Native comment prefix,
    ///  including inner/outer placement.
    pub(super) prefix: String,
}

/// Borrow the physical start containing a comment token.
pub(super) fn line_start(
    source: &str,
    offset: usize,
) -> usize {
    // A backward search is bounded to the current physical line.
    if let Some(index) = source[..offset].rfind(['\r', '\n']) {
        return index + 1;
    }
    return 0;
}

/// What:
///  The first byte of a physical line that the file's own code owns,
///  which is past a byte-order mark where the file starts with one.
/// Why:
///  A byte-order mark is no code and no token any Rust rule reads,
///  so the mark must neither refuse a doc comment that starts the file
///  nor be carried into a line a fix inserts or deleted with the line it marks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function codeStart(source: string, physical: number): number;
/// ```
pub(super) fn code_start(
    source: &str,
    physical: usize,
) -> usize {
    // Only the file's own first line can carry the mark.
    if physical != 0 {
        return physical;
    }
    let mark: &str = "\u{feff}";
    if !source.starts_with(mark) {
        return physical;
    }
    return mark.len();
}

/// Copy a line-doc token,
///  excluding conventional spacing and its run's common margin.
pub(super) fn line_doc(
    child: &mut Mapping,
    source: &str,
    token: &DocToken,
    margin: usize,
    physical: usize,
) {
    // The mark a file starts with is no code, so the line's own bytes begin after it.
    let code: usize = code_start(source, physical);
    let mut payload: usize = token.start + 3;
    if source[payload..token.end].starts_with(' ') {
        payload += 1;
    }
    let body: &str = &source[payload..token.end];
    let indent: usize = body.len() - body.trim_start_matches([' ', '\t']).len();
    payload += indent.min(margin);
    let mut end: usize = token.end;
    // The native lexer ends a line comment at LF or EOF, so a CRLF's carriage return is already inside the token.
    if source[end..].starts_with('\n') {
        end += 1;
    }
    // Preserve indentation and the exact outer/inner prefix spelling, and never the mark.
    let prefix: String = String::from(&source[code..payload]);
    copy_line(child, source, code, payload, end, prefix);
}

/// Compute the common indentation of nonempty authored line-doc bodies.
pub(super) fn run_margin(
    source: &str,
    comments: &[DocToken],
) -> usize {
    let mut margin: usize = usize::MAX;
    for comment in comments {
        let mut body: &str = &source[comment.start + 3..comment.end];
        if body.starts_with(' ') {
            body = &body[1..];
        }
        if body.trim().is_empty() {
            continue;
        }
        margin = margin.min(body.len() - body.trim_start_matches([' ', '\t']).len());
    }
    return if margin == usize::MAX { 0 } else { margin };
}

/// What:
///  The written content of one line before its line ending.
/// Why:
///  A CRLF ending is removed once as a pair,
///  and a lone LF or CR is removed only when the pair does not match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineContent(written: string): string;
/// ```
fn line_content(written: &str) -> &str {
    if let Some(content) = written.strip_suffix("\r\n") {
        return content;
    }
    if let Some(content) = written.strip_suffix('\n') {
        return content;
    }
    if let Some(content) = written.strip_suffix('\r') {
        return content;
    }
    return written;
}

/// What:
///  Count the nonempty zero-indent lines of a line-doc run before each line.
/// Why:
///  The count proves a projected edit leaves at least one zero-indent line,
///  so the run margin stays zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineDocLayout(mapping: Mapping, margin: number): LineDocLayout;
/// ```
pub(super) fn line_doc_layout(
    mapping: &Mapping,
    margin: usize,
) -> crate::processors_model::LineDocLayout {
    let mut zero_prefix: Vec<usize> = Vec::with_capacity(mapping.lines.len() + 1);
    zero_prefix.push(0);
    for line in &mapping.lines {
        let written: &str = &mapping.text[line.start..line.end];
        let content: &str = line_content(written);
        let zero: bool = !content.trim().is_empty() && !content.starts_with([' ', '\t']);
        let last: usize = zero_prefix.last().copied().unwrap_or(0);
        zero_prefix.push(last + usize::from(zero));
    }
    return crate::processors_model::LineDocLayout {
        margin,
        zero_prefix,
    };
}
