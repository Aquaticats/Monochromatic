//! What:
//! Remove layout spaces and tabs at the starts of ordinary Markdown lines.
//! Why:
//! A list or quote has a content column of its own. A code sample or an embedded
//! comment can depend on its exact whitespace. Only root paragraphs are candidates.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Emit whitespace fixes for plain line prefixes that no join already consumes.
//! ```

/// What:
/// Import the shared finding, severity, edit and fix types.
/// Why:
/// A normal whitespace repair can apply these deletions without opting into content edits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Diagnostic, Severity, Edit, Fix, FixClass } from './lint';
/// ```
use crate::{
    diagnostic::{Diagnostic, Severity},
    edits::{Edit, Fix, FixClass},
    markdown_block_start::starts_block_construct,
    markdown_fragment_joins::FragmentJoin,
    markdown_prose_context::paragraph_line_start,
    markdown_semantic_breaks::ID,
    markdown_source::MarkdownSource,
};
/// Read root and text node kinds directly from the parser.
use satteri_ast::mdast::MdastNodeType;

/// What:
/// A borrowed document and a parser node ID identify a paragraph.
/// Why:
/// The parser owns IDs as unsigned 32-bit numbers. A signed or 64-bit number
/// or a platform-sized index would need conversion before reading the parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ordinaryParagraph(document: MarkdownSource, paragraph: number): boolean;
/// ```
pub(crate) fn ordinary_paragraph(context: &MarkdownSource, paragraph: u32) -> bool {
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
/// Walk the paragraph's lines alongside its immediate children and earlier fragment joins.
/// The returned Vec owns a variable number of findings. A fixed array would need a known count.
/// A borrowed slice of joins lets the caller keep the existing plan.
/// Why:
/// A line inside an inline code span or link can contain literal spacing.
/// Walking both lists forward keeps work linear even with many wrapped lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function paragraphIndents(doc: MarkdownSource, id: number,
///   joins: readonly (FragmentJoin | undefined)[], severity: Severity): Diagnostic[];
/// ```
pub(crate) fn paragraph_indents(
    context: &MarkdownSource,
    paragraph: u32,
    joins: &[Option<FragmentJoin>],
    severity: Severity,
) -> Vec<Diagnostic> {
    // What:
    // Borrow a UTF-8 string view of the original bytes. A String would own a second copy.
    // Why:
    // Every edit refers to a byte range in this source.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const source = context.source;
    // ```
    let source: &str = context.source.as_str();
    // The platform-sized unsigned offsets index the UTF-8 bytes without narrowing a u64 or extending a u32.
    let (start, end): (usize, usize) = context.offsets(paragraph);
    // Start at the physical margin even when the parser skipped initial indentation.
    let mut next: usize = paragraph_line_start(source, start);
    // Inspect each child only until its final line has passed.
    let mut children = context.children(paragraph).iter().copied().peekable();
    // Skip empty slots. Actual joins arrive in the same order as their new breaks.
    let mut consumed = joins.iter().flatten().peekable();
    // Grow the list only when an indentation needs removal.
    let mut findings: Vec<Diagnostic> = Vec::new();
    // Include the terminator in each slice for exact byte offsets. CRLF contributes an empty LF slice.
    for line in source[next..end].split_inclusive(['\r', '\n']) {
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
        // Removing indentation must never expose a heading, fence, list or other block marker.
        if starts_block_construct(source, content) {
            continue;
        }
        // Advance only past joins whose next line has gone by.
        while consumed.peek().is_some_and(|join| return join.end < content) {
            consumed.next();
        }
        // A join replaces this prefix and the preceding line ending with one space.
        if consumed.peek().is_some_and(|join| return join.end == content) {
            continue;
        }
        // Skip children that ended on an earlier line.
        while children.peek().is_some_and(|child| return context.offsets(*child).1 <= left) {
            children.next();
        }
        // Do not edit a line that started inside a non-text inline construct.
        if let Some(&child) = children.peek()
            && context.offsets(child).0 < left
            && context.kind(child) != MdastNodeType::Text
        {
            continue;
        }
        // The finding points at the exact source bytes the fix will remove.
        let mut diagnostic: Diagnostic = Diagnostic::new(
            ID,
            severity,
            String::from("Remove indentation before ordinary top-level prose."),
            context.filename.clone(),
            context.span(left, content - left),
        );
        // The grouped editor owns the replacement, hence an empty String and no borrowed text.
        diagnostic.fix = Some(Fix {
            class: FixClass::Whitespace,
            edits: vec![Edit {
                start: left,
                end: content,
                replacement: String::new(),
            }],
        });
        findings.push(diagnostic);
    }
    return findings;
}
