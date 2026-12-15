//! What:
//!  A line break at no prose break point that a join can repair,
//!  reported as a class of its own with the join as its fix.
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
//!  so every finding is one the join it carries can repair.
//!  The join is a content-class fix though it changes only whitespace,
//!  because the format task runs plain `--fix` over the whole tree
//!  and the project decided that task joins no line (decision 7 of the same page).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for each paragraph: for each pair of lines,
//! // report the break when a join is offered and the next line opens no permitted kind,
//! // and attach the join while the line it lengthens stays under the bound.
//! ```

/// Import the reported finding and its severity.
use crate::diagnostic::{
    Diagnostic,
    Severity,
};
/// Import the edit a join is written as,
///  and the class that keeps it out of plain `--fix`.
use crate::edits::{
    Edit,
    Fix,
    FixClass,
};
/// Import the diagnostic a document whose structure cannot be read reports.
use crate::markdown_finding::structure_failure;
/// Import the shipped join's guards,
///  which decide whether a join can repair the two lines,
///  and the bound every joined line stays under.
use crate::markdown_fragment_joins::{
    GuardedJoin,
    JOINED_LINE_LIMIT,
    join_offered_by_guards,
};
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
/// Import the sibling rule's identifier,
///  which the two line-break rules are told from every other rule by.
use crate::markdown_semantic_breaks;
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
///  Whether a rule identifier names one of the two line-break rules.
/// Why:
///  Both have the document's own prose as their subject,
///  so the host drops the findings of either inside a fenced listing,
///  and asks this one place which rules those are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isLineBreakRule(code: string): boolean;
/// ```
pub(crate) fn is_line_break_rule(code: &str) -> bool {
    return code == markdown_semantic_breaks::ID || code == RULE;
}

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
///  and names the flag that joins them.
/// Why:
///  Plain `--fix` leaves these lines alone,
///  so a reader who ran it is told which flag does not;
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
        "A line break stands at no semantic boundary, and joining the two lines repairs this break: \"{}\" and \"{}\". A dash at the break stays in the joined line, and joining these two lines can leave a later break of the paragraph too long to join. `--fix-content` joins them, and plain `--fix` does not.",
        prose(previous),
        prose(next)
    );
}

/// What:
///  Whether a character belongs to a script that writes no space between its words:
///  the Chinese and Japanese ideographs,
///  the kana,
///  and the punctuation and full-width forms set with them.
/// Why:
///  A line ending between two of them is no word boundary,
///  so a join that wrote a space would put one where the text has none;
///  Hangul is left out because Korean does write spaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writesNoSpace(character: string): boolean;
/// ```
fn writes_no_space(character: char) -> bool {
    return matches!(
        character,
        '\u{3000}'..='\u{30ff}'
            | '\u{3400}'..='\u{4dbf}'
            | '\u{4e00}'..='\u{9fff}'
            | '\u{f900}'..='\u{faff}'
            | '\u{ff00}'..='\u{ff60}'
            | '\u{20000}'..='\u{3ffff}'
    );
}

/// What:
///  The edit that puts the two lines of one join on one line.
/// Why:
///  The range holds only the first line's trailing spacing,
///  its line ending and the next line's indentation,
///  so what replaces it is the one space a reader sees there now,
///  or nothing between two characters whose script writes none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function joinEdit(source: string, join: FragmentJoin): Edit;
/// ```
fn join_edit(
    source: &str,
    start: usize,
    end: usize,
) -> Edit {
    let before: Option<char> = source[..start].chars().next_back();
    let after: Option<char> = source[end..].chars().next();
    let separator: &str =
        if before.is_some_and(writes_no_space) && after.is_some_and(writes_no_space) {
            ""
        } else {
            " "
        };
    return Edit {
        start,
        end,
        replacement: String::from(separator),
    };
}

/// What:
///  Every break of one paragraph this class reports,
///  each with its join while the line the join lengthens stays under the bound.
/// Why:
///  The three predicates are the owner's decisions and the shipped join's:
///  no prose break point before the break,
///  no permitted kind after it,
///  and a join the shipped guards allow within the host line's bound.
///  The guards measure one pair of lines,
///  and one pass applies every join it is given,
///  so two joins that each fit can write one line over the bound together;
///  the walk therefore carries the width the joins before this one already reached,
///  and a break that would overrun it is reported with no join,
///  for the next pass to read beside the line as it then stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function paragraphFindings(context, paragraph, prose, severity): Diagnostic[];
/// ```
fn paragraph_findings(
    context: &MarkdownSource,
    paragraph: u32,
    prose: &ParagraphProse,
    severity: Severity,
) -> Vec<Diagnostic> {
    let source: &str = context.source.as_str();
    let (start, end): (usize, usize) = context.offsets(paragraph);
    let lines: Vec<Line> = authored_lines(source, start, end);
    let mut findings: Vec<Diagnostic> = Vec::<Diagnostic>::new();
    // The width of the line before the next break, where a join of this pass already lengthened it.
    let mut lengthened: Option<usize> = None;
    for pair in lines.windows(2) {
        // Taking the width here ends the count at every break that gets no join.
        let carried: Option<usize> = lengthened.take();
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
        // A break the join's guards refuse is not one a join could repair,
        //  and the host line's bound is one of those guards.
        let offered: Option<GuardedJoin> =
            join_offered_by_guards(context, prose, paragraph, end, previous.from);
        let Some(guarded) = offered else {
            continue;
        };
        let width: usize = match carried {
            Some(reached) => reached + 1 + guarded.following,
            None => guarded.width,
        };
        let mut diagnostic: Diagnostic = Diagnostic::new(
            RULE,
            severity,
            message(previous_text, next_text),
            context.filename.clone(),
            context.span(previous.to, 0),
        );
        if width < JOINED_LINE_LIMIT {
            diagnostic.fix = Some(Fix {
                class: FixClass::Content,
                edits: vec![join_edit(source, guarded.join.start, guarded.join.end)],
            });
            lengthened = Some(width);
        }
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
        let prose: ParagraphProse = match ParagraphProse::new(context, *id) {
            Ok(folded) => folded,
            Err(error) => {
                findings.push(structure_failure(context, RULE, error));
                return findings;
            }
        };
        findings.extend(paragraph_findings(context, *id, &prose, severity));
    }
    return findings;
}

/// Kind and paragraph controls are test-only.
#[cfg(test)]
#[path = "markdown_semantic_breaks_at_no_boundary_tests.rs"]
mod tests;
