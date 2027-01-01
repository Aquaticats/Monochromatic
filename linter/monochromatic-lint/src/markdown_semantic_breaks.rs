//! What:
//!  Semantic line breaks at verified prose boundaries.
//! Why:
//!  Text-node tails must be interpreted through their inline delimiters and surrounding block syntax,
//!  and only lines that are certainly prose may receive a break.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Plan prose breaks in source order, leaving authored breaks and other syntax alone.
//! ```

/// Import the established diagnostic/fix model and native source.
use crate::diagnostic::{
    Diagnostic,
    Severity,
};
/// Import the edit and fix types that a semantic line-break repair is expressed as.
use crate::edits::{
    Edit,
    Fix,
    FixClass,
};
/// Import byte-oriented lexical guards and AST boundary helpers.
use crate::markdown_block_start::starts_block_construct;
/// Import the planner that picks where a paragraph may break without changing its meaning.
use crate::markdown_break_points::break_offsets;
/// Import the certain-prose guard that skips paragraphs holding other programs' syntax.
use crate::markdown_certain_prose::{
    CertainParagraph,
    certain_paragraph,
};
/// Import the processing-failure finding a rule reports when the document's structure cannot be walked.
use crate::markdown_finding::structure_failure;
/// Import the prose-context helpers that locate each paragraph and the prefix its lines are written with.
use crate::markdown_prose_context::{
    continuation_indent,
    delimiter_tail,
    ordinary_paragraph,
    paragraph_for,
};
/// Import the parsed Markdown source that paragraphs are read from.
use crate::markdown_source::MarkdownSource;
/// Import the node kind catalog the rule reads paragraphs and text nodes by.
use satteri_ast::mdast::MdastNodeType;

/// The rule's own identifier,
///  which the host's projection reads so a quoted listing reports no finding of it.
pub(crate) const ID: &str = "markdown/semantic-line-breaks";

/// Whether a character is whitespace to a JavaScript `trim`,
///  which the rule this one replaces used:
///  the byte order mark counts as whitespace there and the next-line control does not.
fn is_script_whitespace(character: char) -> bool {
    return (character.is_whitespace() && character != '\u{85}') || character == '\u{feff}';
}

/// Whether a paragraph's whole source is one tag-like element,
/// such as a component written with JSX braces.
///  CommonMark does not read such a tag as HTML,
/// so it parses as prose that has nothing to break.
fn is_tag_like_paragraph(
    context: &MarkdownSource,
    paragraph: u32,
) -> bool {
    let text: &str = context.slice(paragraph).trim_matches(is_script_whitespace);
    return text.starts_with('<') && text.ends_with('>');
}

/// Report missing line breaks at their insertion points,
///  not at the paragraph's beginning.
pub fn semantic_line_breaks(
    context: &MarkdownSource,
    severity: Severity,
) -> Vec<Diagnostic> {
    // Match the incumbent's CRLF preference; existing breaks of either kind remain untouched.
    let newline: &str = if context.source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let mut findings: Vec<Diagnostic> = Vec::<Diagnostic>::new();
    // One paragraph's breaks,
    //  each with the separator space the break replaces;
    //  paragraphs arrive in document order and their breaks in source order.
    let mut planned: Vec<(u32, Vec<(usize, usize)>)> = Vec::<(u32, Vec<(usize, usize)>)>::new();
    // Preorder keeps the inline nodes of one paragraph together, so the guard is read once per paragraph.
    let mut guarded_paragraph: Option<u32> = None;
    let mut certainty: Option<CertainParagraph> = None;
    for id in context.visible_nodes() {
        if context.kind(*id) != MdastNodeType::Text {
            continue;
        }
        // Walk the ancestors once, bounded; `Err` means the parent index has a cycle and nothing here can be trusted.
        let ancestors: Vec<u32> = match context.ancestors(*id) {
            Ok(chain) => chain,
            Err(error) => {
                findings.push(structure_failure(context, ID, error));
                return findings;
            }
        };
        let Some(paragraph): Option<u32> = paragraph_for(context, ancestors.as_slice()) else {
            continue;
        };
        if guarded_paragraph != Some(paragraph) {
            guarded_paragraph = Some(paragraph);
            certainty = if is_tag_like_paragraph(context, paragraph) {
                None
            } else {
                certain_paragraph(context, paragraph)
            };
        }
        let Some(paragraph_certainty) = &certainty else {
            continue;
        };
        let tail: u32 = delimiter_tail(context, *id, ancestors.as_slice());
        let (_, tail_end): (usize, usize) = context.offsets(tail);
        let (_, paragraph_end): (usize, usize) = context.offsets(paragraph);
        let (start, _): (usize, usize) = context.offsets(*id);
        let is_paragraph_tail: bool = context.children(paragraph).last() == Some(&tail);
        // Borrow the complete trailing source instead of limiting whitespace lookahead.
        let trailing: &str = &context.source[tail_end..paragraph_end];
        let written: &str = context.slice(*id);
        for relative in break_offsets(written, trailing, is_paragraph_tail) {
            // A text-tail break belongs after all actual closing delimiters, never inside them.
            let at: usize = if relative == written.len() {
                tail_end
            } else {
                start + relative
            };
            if starts_block_construct(context.source.as_str(), at) {
                continue;
            }
            // Horizontal spacing after punctuation would become indentation on the new line.
            // Nested and projected sources still consume only the original separator.
            let separator: usize = if ordinary_paragraph(context, paragraph) {
                // Read only the horizontal run. A hard line ending is never consumed.
                let rest: &str = &context.source[at..];
                rest.len() - rest.trim_start_matches([' ', '\t']).len()
            } else {
                // Preserve the existing container and host behavior.
                usize::from(context.source.as_bytes().get(at) == Some(&b' '))
            };
            // A break must not move another program's opening marker to column zero.
            if !paragraph_certainty.tail_starts_prose(context, at, separator, paragraph_end) {
                continue;
            }
            match planned.last_mut() {
                Some((last_paragraph, breaks)) if *last_paragraph == paragraph => {
                    breaks.push((at, separator));
                }
                _ => planned.push((paragraph, vec![(at, separator)])),
            }
        }
    }
    for (paragraph, breaks) in planned {
        // Root text starts at the left margin. Preserve structural prefixes and embedded host indentation.
        let ordinary: bool = ordinary_paragraph(context, paragraph);
        if breaks.is_empty() {
            continue;
        }
        // Only containers and embedded comments need a continuation prefix.
        let prefix: String = if ordinary {
            String::new()
        } else {
            continuation_indent(context, paragraph)
        };
        for (at, separator) in breaks {
            // Replace exactly the separator measured at this break point.
            let edits: Vec<Edit> = vec![Edit {
                start: at,
                end: at + separator,
                replacement: format!("{newline}{prefix}"),
            }];
            let mut diagnostic: Diagnostic = Diagnostic::new(
                ID,
                severity,
                String::from("A line break belongs here, after a prose break-point character."),
                context.filename.clone(),
                context.span(at, 0),
            );
            diagnostic.fix = Some(Fix {
                class: FixClass::Whitespace,
                edits,
            });
            findings.push(diagnostic);
        }
    }
    return findings;
}

/// Structural and lexical integration controls are test-only.
#[cfg(test)]
#[path = "markdown_semantic_breaks_tests.rs"]
mod tests;
