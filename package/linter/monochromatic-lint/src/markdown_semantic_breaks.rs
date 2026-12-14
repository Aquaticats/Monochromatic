//! What:
//!  Semantic line breaks at verified prose boundaries,
//! removing unnecessary indentation in ordinary top-level paragraphs.
//! Why:
//!  Text-node tails must be interpreted through their inline delimiters and surrounding block syntax.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Plan prose breaks, fragment joins and root paragraph indentation edits in source order.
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
/// Import the processing-failure finding a rule reports when the document's structure cannot be walked.
use crate::markdown_finding::structure_failure;
/// Import the fragment joins that put a word the old hard wrap cut back with its clause.
use crate::markdown_fragment_joins::{
    FragmentJoin,
    fragment_joins,
};
/// Import the paragraph's folded inline nodes,
///  which answer the break-point question once per paragraph.
use crate::markdown_paragraph_prose::ParagraphProse;
/// Import the prose-context helpers that locate each paragraph and the prefix its lines are written with.
use crate::markdown_prose_context::{
    continuation_indent,
    delimiter_tail,
    paragraph_for,
};
/// Import the root paragraph checks shared by existing and new lines.
use crate::markdown_prose_indent::{
    indentation_edits,
    ordinary_paragraph,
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

/// What:
/// Group a root paragraph's deletions under the location of its first extra indent.
/// Why:
/// A paragraph that copied one bad default needs one finding even when every line inherited the space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function indentFinding(context: MarkdownSource, edits: Edit[], severity: Severity): Diagnostic | undefined;
/// ```
fn indent_finding(
    context: &MarkdownSource,
    edits: Vec<Edit>,
    severity: Severity,
) -> Option<Diagnostic> {
    // No deletion means no finding. Borrow the first edit to report its original location.
    let first: &Edit = edits.first()?;
    let mut diagnostic: Diagnostic = Diagnostic::new(
        ID,
        severity,
        String::from("Remove unnecessary indentation from this top-level paragraph with --fix."),
        context.filename.clone(),
        context.span(first.start, first.end - first.start),
    );
    // The grouped fix now owns the deletions and leaves each line ending intact.
    diagnostic.fix = Some(Fix {
        class: FixClass::Whitespace,
        edits,
    });
    return Some(diagnostic);
}

/// Report missing line breaks at their insertion points,
///  not at the paragraph's beginning,
///  and join a fragment the old hard wrap cut back with the clause it belongs to.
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
    for id in context.visible_nodes() {
        // Existing indentation also matters in paragraphs with no missing wrap.
        if context.kind(*id) == MdastNodeType::Paragraph
            && ordinary_paragraph(context, *id)
            && !is_tag_like_paragraph(context, *id)
        {
            // The paragraph's text nodes append their breaks to this entry.
            planned.push((*id, Vec::new()));
            continue;
        }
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
        if is_tag_like_paragraph(context, paragraph) {
            continue;
        }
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
            // With no new break there can be no join competing for the same whitespace.
            let edits: Vec<Edit> = indentation_edits(context, paragraph, &[]);
            findings.extend(indent_finding(context, edits, severity));
            continue;
        }
        // Only containers and embedded comments need a continuation prefix.
        let prefix: String = if ordinary {
            String::new()
        } else {
            continuation_indent(context, paragraph)
        };
        let (_, paragraph_end): (usize, usize) = context.offsets(paragraph);
        // One fold of the paragraph answers the rule's own break-point question for every fragment it holds,
        //  where asking the tree once for each walked the paragraph's whole subtree again per fragment.
        let Ok(prose) = ParagraphProse::new(context, paragraph) else {
            // A child-index cycle is a defect in this crate, and the fix abstains rather than guess a join.
            continue;
        };
        // A fragment starts past the whole separator the break replaces.
        let fragments: Vec<usize> = breaks
            .iter()
            .map(|(at, separator)| return at + separator)
            .collect::<Vec<usize>>();
        let joins: Vec<Option<FragmentJoin>> = fragment_joins(
            context,
            &prose,
            paragraph,
            paragraph_end,
            fragments.as_slice(),
        );
        if ordinary {
            // Do not ask the editor to remove an indent a fragment join already consumes.
            let edits: Vec<Edit> = indentation_edits(context, paragraph, joins.as_slice());
            findings.extend(indent_finding(context, edits, severity));
        }
        for (index, (at, separator)) in breaks.iter().enumerate() {
            // Replace exactly the separator measured at this break point.
            let mut edits: Vec<Edit> = vec![Edit {
                start: *at,
                end: *at + separator,
                replacement: format!("{newline}{prefix}"),
            }];
            // The join belongs to the break that cut the fragment,
            //  so a fix that is refused takes its join with it and leaves the text as it was.
            if let Some(join) = &joins[index] {
                edits.push(Edit {
                    start: join.start,
                    end: join.end,
                    replacement: String::from(" "),
                });
            }
            let mut diagnostic: Diagnostic = Diagnostic::new(
                ID,
                severity,
                String::from("A line break belongs here, after a prose break-point character."),
                context.filename.clone(),
                context.span(*at, 0),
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
