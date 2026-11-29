//! What:
//!  A line break at no prose break point that a join can repair,
//!  reported as a class of its own and repaired by no fix here.
//! Why:
//!  The owner lifted the hold on the semantic line break findings on 2026-11-28,
//!  and let this class be built,
//!  with two kinds never reported
//!  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
//!  "The hold on the semantic line break findings is lifted" and
//!  "Which kinds of line break may stay unreported").
//!  The class reports only the breaks the shipped join's guards allow,
//!  which is predicate `B` of
//!  `doc/planning/monochromatic-lint-a-line-break-at-no-semantic-boundary-is-or-is-not-a-finding.md`,
//!  so every finding is one a later release's join can repair.
//!  The fix that joins the two lines ships one release after the report,
//!  so this rule attaches no fix and says so in its message.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for each paragraph: for each pair of lines,
//! // report the break when a join is offered and the next line opens no permitted kind.
//! ```

/// Import the reported finding and its severity.
use crate::diagnostic::{
    Diagnostic,
    Severity,
};
/// Import the diagnostic a document whose structure cannot be read reports.
use crate::markdown_finding::structure_failure;
/// Import the shipped join's guards,
///  which decide whether a later fix can repair the two lines.
use crate::markdown_fragment_joins::join_offered_by_guards;
/// Import the kinds that decide a report:
///  the two the owner permitted,
///  the reported kind the line before the break can make,
///  and the reader of a line's prose.
use crate::markdown_line_break_kinds::{
    ends_in_a_reported_kind,
    permitted,
    prose,
};
/// Import the paragraph's folded inline nodes,
///  which answer the break-point question once for every pair of its lines.
use crate::markdown_paragraph_prose::ParagraphProse;
/// Import the line-ending reader that walks a paragraph.
use crate::markdown_prose_context::line_ending;
/// Import the native document this rule reads.
use crate::markdown_source::MarkdownSource;
/// Import the node kind a paragraph is read by.
use satteri_ast::mdast::MdastNodeType;

/// What:
///  The rule identifier of the class of a break at no boundary.
/// Why:
///  The class carries an identifier of its own (decision 9).
///  Its severity and its allow lists then move apart from that rule's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RULE = 'markdown/semantic-line-breaks-at-no-boundary';
/// ```
pub(crate) const RULE: &str = "markdown/semantic-line-breaks-at-no-boundary";

/// What:
///  One authored line of a paragraph:
///  the byte it starts at and the byte the line ending before it starts at.
/// Why:
///  A break is a pair of adjacent lines,
///  and a paragraph is walked once into these so no pair is found twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Line = { from: number; to: number };
/// ```
struct Line {
    /// First byte of the line.
    from: usize,
    /// First byte of the line ending after the line.
    to: usize,
}

/// What:
///  Each authored line of one paragraph,
///  in source order.
/// Why:
///  A paragraph's own bytes are the only place two adjacent lines can be joined,
///  and a line ending is the parser's own,
///  so the walk reads the line endings the rest of the crate reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function authoredLines(source: string, start: number, end: number): Line[];
/// ```
fn authored_lines(
    source: &str,
    start: usize,
    end: usize,
) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::<Line>::new();
    let mut from: usize = start;
    while from < end {
        let Some((ending, length)): Option<(usize, usize)> = line_ending(source, from, end) else {
            lines.push(Line {
                from,
                to: end,
            });
            break;
        };
        lines.push(Line {
            from,
            to: ending,
        });
        from = ending + length;
    }
    return lines;
}

/// What:
///  The message of one finding.
///  It says the break is at no semantic boundary and that joining the two lines repairs this break,
///  names the two lines,
///  says what a join leaves standing,
///  and says the rule has no fix yet.
/// Why:
///  A reader meets this class before any command can clear it,
///  so the message says what the repair would be and that none ships yet;
///  the repair is one line ending at a time,
///  so it also says the two ways it leaves work behind:
///  a dash at the break stays in the joined line,
///  and a following break of the same paragraph can be left too long to join,
///  which would silence that break's own finding rather than repair it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function message(previous: string, next: string): string;
/// ```
fn message(
    previous: &str,
    next: &str,
) -> String {
    return format!(
        "A line break stands at no semantic boundary, and joining the two lines repairs this break: \"{}\" and \"{}\". A dash at the break stays in the joined line, and joining these two lines can leave a later break of the paragraph too long to join. This rule has no fix yet.",
        prose(previous),
        prose(next)
    );
}

/// What:
///  Every break of one paragraph this class reports.
/// Why:
///  The three predicates are the owner's decisions and the shipped join's:
///  no prose break point before the break,
///  no permitted kind after it,
///  and a join the shipped guards allow within the host line's bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function paragraphFindings(context, paragraph, prose, severity): Diagnostic[];
/// ```
fn paragraph_findings(
    context: &MarkdownSource,
    paragraph: u32,
    prose: &mut ParagraphProse,
    severity: Severity,
) -> Vec<Diagnostic> {
    let source: &str = context.source.as_str();
    let (start, end): (usize, usize) = context.offsets(paragraph);
    let lines: Vec<Line> = authored_lines(source, start, end);
    let mut findings: Vec<Diagnostic> = Vec::<Diagnostic>::new();
    for pair in lines.windows(2) {
        let previous: &Line = &pair[0];
        let next: &Line = &pair[1];
        let previous_text: &str = &source[previous.from..previous.to];
        let next_text: &str = &source[next.from..next.to];
        // A line holding only spacing has nothing to join,
        //  and the blank line between two blocks is not a break of this class.
        if previous_text.trim().is_empty() || next_text.trim().is_empty() {
            continue;
        }
        // A break of a reported kind and of a permitted kind at once is reported,
        //  which is the session's pick with the veto open,
        //  so the reported kind is asked first and the permitted kinds only settle the rest.
        if !ends_in_a_reported_kind(previous_text) && permitted(next_text) {
            continue;
        }
        // A break the join's guards refuse is not one a later fix could repair,
        //  and the host line's bound is one of those guards.
        if join_offered_by_guards(context, prose, paragraph, end, previous.from).is_none() {
            continue;
        }
        let mut diagnostic: Diagnostic = Diagnostic::new(
            RULE,
            severity,
            message(previous_text, next_text),
            context.filename.clone(),
            context.span(previous.to, 0),
        );
        // The repair is a later release's, so the finding carries no fix and no fixer joins these lines.
        diagnostic.fix = None;
        findings.push(diagnostic);
    }
    return findings;
}

/// What:
///  Report every break at no semantic boundary a join can repair,
///  except the two kinds the owner permitted,
///  and except none of them where the break is of a reported kind too.
/// Why:
///  The class starts at `warn` (decision 10) and carries an identifier of its own (decision 9),
///  and every paragraph is walked,
///  including one `markdown/semantic-line-breaks` also reports a break in:
///  the class is the shape of a break and what a join can do with it,
///  which that rule's own paragraphs do not change,
///  and the proposal prints a finding of this class in exactly such a paragraph
///  (`doc/planning/monochromatic-lint-a-line-break-at-no-semantic-boundary-is-or-is-not-a-finding.md`,
///  "A finding as an author meets it").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineBreakAtNoBoundary(context: MarkdownSource, severity: Severity): Diagnostic[];
/// ```
pub fn semantic_line_breaks_at_no_boundary(
    context: &MarkdownSource,
    severity: Severity,
) -> Vec<Diagnostic> {
    let mut findings: Vec<Diagnostic> = Vec::<Diagnostic>::new();
    for id in context.visible_nodes() {
        if context.kind(*id) != MdastNodeType::Paragraph {
            continue;
        }
        // One fold of the paragraph answers every pair of its lines,
        //  and a child-index cycle is a defect of this crate rather than a property of the file.
        let mut prose: ParagraphProse = match ParagraphProse::new(context, *id) {
            Ok(folded) => folded,
            Err(error) => {
                findings.push(structure_failure(context, RULE, error));
                return findings;
            }
        };
        findings.extend(paragraph_findings(context, *id, &mut prose, severity));
    }
    return findings;
}

/// Kind and paragraph controls are test-only.
#[cfg(test)]
#[path = "markdown_semantic_breaks_at_no_boundary_tests.rs"]
mod tests;
