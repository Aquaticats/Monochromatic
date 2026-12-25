//! What:
//!  Paragraph and delimiter boundaries for semantic prose breaks.
//! Why:
//!  A break must stay within its original container and outside closing emphasis delimiters.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Find prose ancestry, climb co-terminating inline wrappers, and retain the container continuation prefix.
//! ```

/// Import only the native source interface and its typed node catalog.
use crate::markdown_source::MarkdownSource;
/// Import the node kind enum that prose-context checks branch on while walking ancestors.
use satteri_ast::mdast::MdastNodeType;

/// What:
///  Find the enclosing paragraph among a text node's ancestors,
///  unless a non-prose ancestor excludes the text.
/// Why:
///  The caller walks the ancestors once through the bounded `MarkdownSource::ancestors` and passes them in,
/// so this lookup and `delimiter_tail` share one walk and neither can loop.
///  `&[u32]` borrows that list read-only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function paragraphFor(context: MarkdownSource, ancestors: readonly number[]): number | undefined;
/// ```
pub(crate) fn paragraph_for(
    context: &MarkdownSource,
    ancestors: &[u32],
) -> Option<u32> {
    // These ancestors represent content with another syntax or a single-line contract.
    /// Ancestor kinds whose content uses another syntax or a single-line contract.
    const SKIP: &[MdastNodeType] = &[
        MdastNodeType::Heading,
        MdastNodeType::Table,
        MdastNodeType::TableRow,
        MdastNodeType::TableCell,
        MdastNodeType::Link,
        MdastNodeType::LinkReference,
        MdastNodeType::Image,
        MdastNodeType::ImageReference,
        MdastNodeType::Definition,
        MdastNodeType::Html,
        MdastNodeType::FootnoteDefinition,
        MdastNodeType::FootnoteReference,
    ];
    // Option carries a discovered paragraph id, not a synthesized fallback node.
    let mut paragraph: Option<u32> = None;
    // Visit ancestors nearest first; `*parent` reads the id behind each borrowed `&u32` item.
    for parent in ancestors {
        let kind: MdastNodeType = context.kind(*parent);
        if SKIP.contains(&kind) {
            return None;
        }
        // Paragraphs hold only inline content, so at most one ancestor matches and it is also the nearest one.
        if kind == MdastNodeType::Paragraph {
            paragraph = Some(*parent);
        }
    }
    return paragraph;
}

/// What:
///  Whether a paragraph is a direct child of the root in a plain Markdown host.
/// Why:
///  A list or quotation has a content column of its own,
///  and a projected Rust comment preserves its host's prefix and relative indentation;
///  only a root paragraph of a physical Markdown file has a plain left margin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ordinaryParagraph(context: MarkdownSource, paragraph: number): boolean;
/// ```
pub(crate) fn ordinary_paragraph(
    context: &MarkdownSource,
    paragraph: u32,
) -> bool {
    // Projected comments preserve their host's prefix and relative indentation.
    if context.host_prefix_chars != 0 {
        return false;
    }
    // A missing parent means this cannot be a direct child of the root.
    let Some(parent) = context.parent(paragraph) else {
        return false;
    };
    // Inside a list, quotation or footnote the structural parent sets the margin.
    return context.kind(parent) == MdastNodeType::Root;
}

/// What:
///  Climb from text node `id` through inline delimiters whose final child is the current tail.
/// Why:
///  `ancestors` is the same nearest-first list `paragraph_for` reads,
///  from the one bounded walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function delimiterTail(context: MarkdownSource, id: number, ancestors: readonly number[]): number;
/// ```
pub(crate) fn delimiter_tail(
    context: &MarkdownSource,
    id: u32,
    ancestors: &[u32],
) -> u32 {
    let mut tail: u32 = id;
    // Each ancestor is the parent of the current tail, because the list runs upwards from `id` one level per item.
    for ancestor in ancestors {
        let parent: u32 = *ancestor;
        let kind: MdastNodeType = context.kind(parent);
        if kind != MdastNodeType::Strong
            && kind != MdastNodeType::Emphasis
            && kind != MdastNodeType::Delete
        {
            break;
        }
        if context.children(parent).last() != Some(&tail) {
            break;
        }
        tail = parent;
    }
    return tail;
}

/// What:
/// Locate the first byte of a paragraph's physical line past any file signature.
/// Why:
/// The parser can place the paragraph start after leading spaces.
/// Both indentation cleanup and continuation prefixes need the preceding bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function paragraphLineStart(source: string, start: number): number;
/// ```
pub(crate) fn paragraph_line_start(
    source: &str,
    start: usize,
) -> usize {
    // The offset points into this source. LF is the last byte of a CRLF pair.
    if let Some(ending) = source[..start].rfind(['\n', '\r']) {
        return ending + 1;
    }
    // Keep the BOM at the beginning of the document.
    if source.starts_with('\u{feff}') {
        return '\u{feff}'.len_utf8();
    }
    return 0;
}

/// What:
///  The text a broken line starts with:
///  quote markers and indentation kept as written,
/// and every other marker character replaced with a space.
/// Why:
///  A quote marker is a token a later edit needs,
/// and a line without `>` is only a lazy paragraph continuation;
///  re-emitting the markers of the paragraph's own line keeps the broken line at the same depth in the raw text,
///  where an added or removed line cannot move it out of the quotation.
///  A list marker becomes a space because writing it again would open a new item:
///  starting at the item's content column is what continues this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function continuationPrefix(context, paragraph): string; // "> - " becomes ">   ", "- > " becomes "  > "
/// ```
pub(crate) fn continuation_prefix(
    context: &MarkdownSource,
    paragraph: u32,
) -> String {
    // Copy only the paragraph's opening line prefix; usize is the byte-offset type every source slice takes.
    let (start, _): (usize, usize) = context.offsets(paragraph);
    // Share the BOM and physical line handling with the root paragraph fixer.
    let line_start: usize = paragraph_line_start(context.source.as_str(), start);
    let mut prefix: String = String::new();
    for character in context.source[line_start..start].chars() {
        // The quote marker and the spacing around it are copied byte for byte,
        // so the continuation line opens at exactly the depth its paragraph does;
        // every other marker character becomes a space and keeps the same column.
        if character == '>' || character == ' ' || character == '\t' {
            prefix.push(character);
        } else {
            prefix.push(' ');
        }
    }
    return prefix;
}

/// The line ending that opens each paragraph line,
///  as the offset of its first byte and its own length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineEnding(source: string, from: number, end: number): [number, number] | undefined;
/// ```
pub(crate) fn line_ending(
    source: &str,
    from: usize,
    end: usize,
) -> Option<(usize, usize)> {
    let suffix: &str = source.get(from..end)?;
    let index: usize = from + suffix.find(['\n', '\r'])?;
    let length: usize = if source[index..].starts_with("\r\n") {
        "\r\n".len()
    } else {
        "\n".len()
    };
    return Some((index, length));
}

/// What:
///  The prefix a line the fix inserts under a paragraph is written with:
///  the paragraph's container depth and the indent its first continuation line carries.
/// Why:
///  A paragraph the old hard wrap wrote keeps its deeper indent on the lines the author wrote,
///  so a line inserted without it stands beside them written at another depth;
///  copying an indent the paragraph already carries can only raise that line's depth,
///  which keeps every other line of a rustdoc run projected as it was,
///  where removing the deepest indent of the run would re-project all of them.
///  A marker or a shorter line than the paragraph's own depth is written again from the paragraph,
///  because only the spacing past that depth is a line's own indent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function continuationIndent(context, paragraph): string;
/// ```
pub(crate) fn continuation_indent(
    context: &MarkdownSource,
    paragraph: u32,
) -> String {
    let base: String = continuation_prefix(context, paragraph);
    let (start, end): (usize, usize) = context.offsets(paragraph);
    let source: &str = context.source.as_str();
    let Some((ending, length)): Option<(usize, usize)> = line_ending(source, start, end) else {
        return base;
    };
    let rest: &str = &source[ending + length..end];
    let indentation: usize = rest.len() - rest.trim_start_matches([' ', '\t']).len();
    let written: &str = &rest[..indentation];
    // A quote or list marker is written again by the paragraph's own depth, never copied from a later line.
    if !base.chars().all(is_space) {
        return base;
    }
    let Some(own): Option<&str> = written.strip_prefix(base.as_str()) else {
        return base;
    };
    return format!("{base}{own}");
}

/// What:
///  The column the host file shows before the words of the line that holds `at`,
///  counted as the characters that line writes.
/// Why:
///  A join keeps the line its fragment stands on,
///  so the joined line begins at that line's own column;
///  the paragraph's first continuation indent is no answer for a later line,
///  because the old hard wrap left every line its own indent,
///  and a line indented deeper than the first continuation keeps that depth
///  when the line ending after it is joined away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineColumn(context, paragraph, at): number; // "  " then "      " becomes 6 for the deeper line
/// ```
pub(crate) fn line_column(
    context: &MarkdownSource,
    paragraph: u32,
    at: usize,
) -> usize {
    let (start, _): (usize, usize) = context.offsets(paragraph);
    let source: &str = context.source.as_str();
    // What: The physical line holding `at` begins at the last indexed line start at or before it.
    // Why: Reading the paragraph from its start again for every line made a many-line paragraph cost its square,
    //  and the position index already answers a line start by binary search.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const physical = context.lineStart(at);
    // const lineStart = at > start && physical > start ? physical : start;
    // ```
    let physical: usize = context.line_start(at);
    let line_start: usize = if at > start && physical > start {
        physical
    } else {
        start
    };
    if line_start == start {
        // The paragraph's own line carries the marker the host writes before it,
        //  which `continuation_prefix` spells as the column that marker reaches.
        return continuation_prefix(context, paragraph).chars().count();
    }
    return source[line_start..]
        .chars()
        .take_while(is_space_or_tab)
        .count();
}

/// What:
///  Whether this character is a space.
/// Why:
///  A quote or list marker is rebuilt from spaces only,
///  never copied from a later line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isSpace(character: string): boolean { return character === " "; }
/// ```
fn is_space(character: char) -> bool {
    return character == ' ';
}

/// What:
///  Whether this character is a space or a tab.
/// Why:
///  A paragraph continues its line after a run of horizontal whitespace,
///  and the run ends at the first character that is neither.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isSpaceOrTab(character: string): boolean { return character === " " || character === "\t"; }
/// ```
fn is_space_or_tab(character: &char) -> bool {
    return *character == ' ' || *character == '\t';
}

/// Container-prefix and paragraph-ancestry controls are test-only.
#[cfg(test)]
#[path = "markdown_prose_context_tests.rs"]
mod tests;
