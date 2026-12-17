//! What:
//! Remove layout spaces and tabs at the starts of ordinary Markdown lines.
//! Why:
//! A list or quote has a content column of its own.
//! A code sample or an embedded comment can depend on its exact whitespace.
//! Only root paragraphs are candidates.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Emit whitespace fixes for plain line prefixes that no join already consumes.
//! ```

/// An indentation edit deletes one horizontal run from the original UTF-8 source.
use crate::edits::Edit;
/// Keep prose that could become block syntax at its existing depth.
use crate::markdown_block_start::starts_block_construct;
/// A fragment join already consumes the indentation after the line ending.
use crate::markdown_fragment_joins::FragmentJoin;
/// Find the physical margin while keeping a byte order mark intact.
use crate::markdown_prose_context::paragraph_line_start;
/// Read original offsets and syntax from the parsed document.
use crate::markdown_source::MarkdownSource;
/// Read root and text node kinds directly from the parser.
use satteri_ast::mdast::MdastNodeType;

/// What:
/// A borrowed document and a parser node ID identify a paragraph.
/// Why:
/// The parser owns IDs as unsigned 32-bit numbers.
/// Other integer sizes need a conversion before reading the parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ordinaryParagraph(document: MarkdownSource, paragraph: number): boolean;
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
/// Recognize the starts of module declarations accepted by Sätteri's MDX scanner.
/// Why:
/// Moving the first words of a paragraph to column zero can make them JavaScript.
/// Keyword prefixes such as "exporter" remain prose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startsMdxModule(body: string): boolean;
/// ```
fn starts_mdx_module(body: &str) -> bool {
    // Sätteri's scan_mdx_esm also accepts a brace after either keyword.
    if let Some(rest) = body.strip_prefix("import") {
        return rest.starts_with([' ', '\t', '{']);
    }
    // An export may start with a star or continue on the next line.
    if let Some(rest) = body.strip_prefix("export") {
        return rest.starts_with([' ', '\t', '{', '*', '\r', '\n']);
    }
    return false;
}

/// What:
/// Walk the paragraph's lines alongside its protected spans and planned joins.
/// The returned Vec owns a variable number of edits.
/// The slice borrows the caller's join plan.
/// Why:
/// A line inside a code span or link can contain literal spacing.
/// Walking all lists forward keeps work linear even with many wrapped lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function indentationEdits(doc: MarkdownSource, id: number, joins: readonly (FragmentJoin | undefined)[]): Edit[];
/// ```
pub(crate) fn indentation_edits(
    context: &MarkdownSource,
    paragraph: u32,
    joins: &[Option<FragmentJoin>],
) -> Vec<Edit> {
    // Borrow the original UTF-8 source. Every edit refers to a byte range in it.
    let source: &str = context.source.as_str();
    // The platform-sized unsigned offsets index the UTF-8 bytes without narrowing a u64 or extending a u32.
    let (start, end): (usize, usize) = context.offsets(paragraph);
    // Start at the physical margin even when the parser skipped initial indentation.
    let first_line: usize = paragraph_line_start(source, start);
    // A byte order mark may precede the first physical line in the file.
    let initial: bool = first_line == 0 || &source[..first_line] == "\u{feff}";
    let mut next: usize = first_line;
    // Inspect just the candidates. A paragraph with no horizontal margin needs no inline scan.
    let written: &str = &source[next..end];
    if !written.starts_with([' ', '\t'])
        && !written
            .as_bytes()
            .windows(2)
            .any(pair_is_line_break_then_margin)
    {
        return Vec::new();
    }
    // A corrupt child index cannot safely distinguish text from code.
    let Ok(ids) = context.subtree(paragraph) else {
        return Vec::new();
    };
    // Any non-prose inline syntax owns the margins inside its delimiters.
    let mut protected: Vec<(usize, usize)> = Vec::new();
    for id in ids {
        match context.kind(id) {
            // These containers can themselves contain protected syntax, visited next.
            MdastNodeType::Paragraph
            | MdastNodeType::Text
            | MdastNodeType::Strong
            | MdastNodeType::Emphasis
            | MdastNodeType::Delete => {}
            // Inline HTML tags can enclose text that the parser labels as ordinary prose.
            MdastNodeType::Html => return Vec::new(),
            // The traversal visits parents before children. Ranges are ordered by start byte.
            _ => protected.push(context.offsets(id)),
        }
    }
    // Indices only increase. Each span and join is retired once.
    let mut span: usize = 0;
    let mut join: usize = 0;
    let mut edits: Vec<Edit> = Vec::new();
    // Include the terminator in each slice for exact byte offsets. CRLF contributes an empty LF slice.
    for line in written.split_inclusive(['\r', '\n']) {
        // Remember this line's first byte before advancing to the next one.
        let left: usize = next;
        next += line.len();
        // Only ASCII horizontal whitespace is layout. Leave hard breaks and blank lines unchanged.
        let body: &str = line.trim_start_matches([' ', '\t']);
        if line.len() == body.len() || body.trim_end().is_empty() {
            continue;
        }
        // The offset of the first visible byte also identifies the target of a fragment join.
        let content: usize = next - body.len();
        // The document opener can become TOML metadata. Only an MDX block opener can start a module.
        if left == first_line
            && ((initial && body.trim_end() == "+++") || (context.mdx && starts_mdx_module(body)))
        {
            continue;
        }
        // Removing indentation must never expose a heading, fence, list or other block marker.
        if starts_block_construct(source, content) {
            continue;
        }
        // Skip past earlier joins and empty slots. The break planner emits them in source order.
        while join < joins.len() {
            let ends_before_content: bool = match joins[join].as_ref() {
                Some(item) => item.end < content,
                None => true,
            };
            if !ends_before_content {
                break;
            }
            join += 1;
        }
        // A join replaces this prefix and the preceding line ending with one space.
        if join < joins.len() {
            let ends_at_content: bool = match joins[join].as_ref() {
                Some(item) => item.end == content,
                None => false,
            };
            if ends_at_content {
                continue;
            }
        }
        // A span starting on this line owns its contents but leaves its leading margin to the paragraph.
        while span < protected.len() && protected[span].1 <= left {
            span += 1;
        }
        if span < protected.len() && protected[span].0 < left {
            continue;
        }
        // The editor owns the replacement, hence an empty String and no borrowed text.
        edits.push(Edit {
            start: left,
            end: content,
            replacement: String::new(),
        });
    }
    return edits;
}

/// What:
///  Whether these two bytes are a line break followed by a horizontal margin.
/// Why:
///  A paragraph with no horizontal margin on its first line needs no inline scan,
///  unless a later line in it starts with a space or a tab.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pairIsLineBreakThenMargin(pair: Uint8Array): boolean {
///   return (pair[0] === 13 || pair[0] === 10) && (pair[1] === 32 || pair[1] === 9);
/// }
/// ```
fn pair_is_line_break_then_margin(pair: &[u8]) -> bool {
    return matches!(pair, [b'\r' | b'\n', b' ' | b'\t']);
}
