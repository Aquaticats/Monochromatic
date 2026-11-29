//! What:
//!  Controls for the class of a line break at no boundary:
//!  one per reported kind,
//!  one per permitted kind,
//!  one where the join's guards refuse,
//!  one where a permitted and a reported kind meet,
//!  and the message a reader meets.
//! Why:
//!  Each fixture is a real break of the tree,
//!  quoted from the file the proposal or the survey names,
//!  so a control that passes says what the rule does to text the repository holds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe(lineBreakAtNoBoundary.name, () => { /* one test per kind, per guard, per message */ });
//! ```

/// Import the rule under test and its identifier.
use super::{
    RULE,
    semantic_line_breaks_at_no_boundary,
};
/// Import the reported finding and the severity the class ships at.
use crate::diagnostic::{
    Diagnostic,
    Severity,
};
/// Import the join's own limit,
///  which a fixture is measured against so a control says why it is refused.
use crate::markdown_fragment_joins::JOINED_LINE_LIMIT;
/// Import the native parse the rule reads.
use crate::markdown_source::MarkdownSource;

/// The sentence the message ends with,
///  which says what a join leaves standing and that no fix ships yet.
const MESSAGE_TAIL: &str = ". A dash at the break stays in the joined line, and joining these two lines can leave a later break of the paragraph too long to join. This rule has no fix yet.";

/// What:
///  Run the rule over one Markdown fixture the way a document reaches it.
/// Why:
///  The class is decided by the parse and by the byte offsets,
///  so a control must read a real parse and not a line model of the test's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findings(source: string): Diagnostic[];
/// ```
fn findings(source: &str) -> Vec<Diagnostic> {
    return findings_under_host(source, 0);
}

/// Run the rule over one fixture as a host file of this prefix width would show it.
fn findings_under_host(
    source: &str,
    host_prefix_chars: usize,
) -> Vec<Diagnostic> {
    let context: MarkdownSource =
        MarkdownSource::new(String::from("prose.md"), String::from(source), false)
            .expect("the fixture parses")
            .with_host_prefix_chars(host_prefix_chars);
    return semantic_line_breaks_at_no_boundary(&context, Severity::Warn);
}

/// The text of every line a finding names,
///  read from the message the rule writes.
fn quoted_lines(finding: &Diagnostic) -> (String, String) {
    let quoted: &str = finding
        .message
        .strip_prefix(
            "A line break stands at no semantic boundary, and joining the two lines repairs this break: \"",
        )
        .expect("the message opens with the break")
        .strip_suffix(MESSAGE_TAIL)
        .expect("the message ends with the missing fix")
        .strip_suffix('"')
        .expect("the second line is quoted");
    let (previous, next) = quoted
        .split_once("\" and \"")
        .expect("the message quotes two lines");
    return (String::from(previous), String::from(next));
}

/// A break before a parenthesis is never reported.
/// The quoted break is the proposal's own,
/// at `.agents/skills/choosing-technology/SKILL.md` line 151.
#[test]
fn a_break_before_a_parenthesis_is_not_reported() {
    let source: &str = "because the user may delegate the enumeration to a cheaper model of their choosing\n(not necessarily Haiku)\n";
    assert_eq!(findings(source), Vec::<Diagnostic>::new());
}

/// A break before a listed word is never reported,
///  which is the owner's second permitted kind.
/// The quotation is the proposal's own,
/// at `.agents/skills/css/SKILL.md` line 170.
#[test]
fn a_break_before_a_listed_word_is_not_reported() {
    let source: &str =
        " user-configurable properties\nwhere the fallback represents the default user choice.\n";
    assert_eq!(findings(source), Vec::<Diagnostic>::new());
}

/// A break of a permitted and a reported kind at once is reported,
///  which is the session's pick with the veto open.
/// The example is the survey's closer-ended one,
/// a line ending in `)` whose next line opens the listed word `or`,
/// at `.agents/skills/choosing-technology/SKILL.md` line 152.
/// The way not taken lets the permitted kind silence the reported one.
#[test]
fn a_break_of_a_permitted_and_a_reported_kind_at_once_is_reported() {
    let source: &str = "(not necessarily Haiku)\nor run it themselves.\n";
    let reported: Vec<Diagnostic> = findings(source);
    assert_eq!(reported.len(), 1);
    assert_eq!(
        quoted_lines(&reported[0]),
        (
            String::from("(not necessarily Haiku)"),
            String::from("or run it themselves.")
        )
    );
}

/// The same precedence holds where the reported kind is a dash
///  and the permitted kind is a parenthesis.
#[test]
fn a_dash_and_a_parenthesis_at_once_are_reported() {
    let source: &str = "The runner keeps its record in the folder --\n(`keep/` holds it.)\n";
    assert_eq!(findings(source).len(), 1);
}

/// A break whose next line opens a code span is reported,
///  on a real break at `.agents/skills/pi-as-subagent/SKILL.md:633`.
#[test]
fn a_break_before_a_code_span_is_reported() {
    let source: &str = "A round that ended by itself has `summary.json` in its run folder and its report under its\n`keep/`.\n";
    let reported: Vec<Diagnostic> = findings(source);
    assert_eq!(reported.len(), 1);
    assert_eq!(reported[0].code, RULE);
    assert_eq!(reported[0].severity, Severity::Warn);
    assert_eq!(
        quoted_lines(&reported[0]),
        (
            String::from(
                "A round that ended by itself has `summary.json` in its run folder and its report under its"
            ),
            String::from("`keep/`.")
        )
    );
}

/// A break whose next line opens a span is reported whatever word stands inside the span,
///  because the survey classes such a line `inline-span` before it compares the first word,
///  and the record's answer reports that kind.
/// The four shapes are the second-pass read's fixture `permit.md`.
#[test]
fn a_break_before_a_span_around_a_listed_word_is_reported() {
    for next in [
        "`and` something follows",
        "`for` loops are used",
        "*which* follows",
        "**or** follows",
    ] {
        let source: String = format!("Tag words here\n{next}\n");
        let reported: Vec<Diagnostic> = findings(source.as_str());
        assert_eq!(reported.len(), 1, "{next}");
        assert_eq!(quoted_lines(&reported[0]).1, String::from(next));
    }
    // The positive control: a listed word outside a span is the permitted kind.
    assert_eq!(
        findings("Tag words here\nand something follows\n"),
        Vec::<Diagnostic>::new()
    );
}

/// A break whose line ends in a closing bracket is reported,
///  on a real break at `.agents/skills/css/SKILL.md:187`,
///  whose paragraph the sibling rule reports nothing in and whose earlier breaks
///  end at a comma and so stand at a boundary.
#[test]
fn a_break_whose_line_ends_in_a_closing_bracket_is_reported() {
    let source: &str = "Prefer fluid approaches (`clamp()`,\n container queries,\n `calc()` with viewport units)\nover breakpoints.\n";
    let reported: Vec<Diagnostic> = findings(source);
    assert_eq!(reported.len(), 1);
    assert_eq!(
        quoted_lines(&reported[0]),
        (
            String::from("`calc()` with viewport units)"),
            String::from("over breakpoints.")
        )
    );
}

/// A sentence end is a boundary whatever markup follows the period on that line,
///  so a line ending in a period and then a footnote reference is not reported.
/// The two lines are the second-pass read's real instance,
///  at `doc/planning/music-player-repository-extraction.md` lines 550 and 551,
///  and the definition below is what makes the reference a footnote and not literal text.
#[test]
fn a_line_that_ends_a_sentence_then_carries_a_footnote_reference_is_not_reported() {
    let source: &str = "Cargo's documentation recommends package verification\n before upload.[^cargo-publish]\nMaven Central requires controlled coordinates and supports either reverse-DNS\n or GitHub-account namespace verification.[^maven-namespace]\n\n[^cargo-publish]: The Cargo Book, \"Publishing on crates.io\".\n[^maven-namespace]: Sonatype's own documentation.\n";
    assert_eq!(findings(source), Vec::<Diagnostic>::new());
}

/// A sentence end is a boundary whatever markup follows the period on that line,
///  so a line ending in a period and then an inline element is not reported,
///  and the same line with a word after the period is, which is the positive control.
#[test]
fn a_line_that_ends_a_sentence_then_carries_inline_html_is_not_reported() {
    let source: &str = "This ends in html.<sup>1</sup>\nNext sentence words follow\n";
    assert_eq!(findings(source), Vec::<Diagnostic>::new());
    let with_a_word: &str = "This ends in html. and then\nNext sentence words follow\n";
    assert_eq!(findings(with_a_word).len(), 1);
}

/// A break whose line ends in a dash is reported,
///  on a real break at `.agents/skills/source-audited-report/SKILL.md:35`,
///  because `AGENTS.md` rule WR2 forbids the dash in prose at all.
#[test]
fn a_break_whose_line_ends_in_a_dash_is_reported() {
    let source: &str = "Third-party blog data and primary sources are not equal --\nsay so when citing weaker sources.\n";
    let reported: Vec<Diagnostic> = findings(source);
    assert_eq!(reported.len(), 1);
    assert_eq!(
        quoted_lines(&reported[0]),
        (
            String::from("Third-party blog data and primary sources are not equal --"),
            String::from("say so when citing weaker sources.")
        )
    );
}

/// An ordinary break is reported,
///  on the proposal's own quoted break at `.agents/skills/css/SKILL.md:54`.
#[test]
fn an_ordinary_break_is_reported() {
    let source: &str = "Anything supported in evergreen Firefox but not ESR 140\nis off-limits without a feature query.\n";
    let reported: Vec<Diagnostic> = findings(source);
    assert_eq!(reported.len(), 1);
    assert_eq!(
        quoted_lines(&reported[0]),
        (
            String::from("Anything supported in evergreen Firefox but not ESR 140"),
            String::from("is off-limits without a feature query.")
        )
    );
}

/// A break whose joined line reaches the bound is not reported,
///  on the proposal's own quoted break at `doc/philosophy/agents.md:180`,
///  which the proposal names as one the join's width refuses.
#[test]
fn a_break_whose_joined_line_reaches_the_bound_is_not_reported() {
    let previous: &str = "Any competent agent or developer already knows how to use `ripgrep` or when to reach for official documentation";
    let next: &str = "over source code.";
    // The control says why it is refused, so a shorter quotation cannot pass it by accident.
    assert!(previous.len() + 1 + next.len() >= JOINED_LINE_LIMIT);
    let source: String = format!("{previous}\n{next}\n");
    assert_eq!(findings(source.as_str()), Vec::<Diagnostic>::new());
}

/// A break an authored hard break marks is not reported,
///  which is the kind the survey counts apart and every predicate leaves alone.
#[test]
fn a_break_a_hard_break_marks_is_not_reported() {
    let source: &str = "A line ending in two spaces  \nholds a hard break.\n";
    assert_eq!(findings(source), Vec::<Diagnostic>::new());
    let escaped: &str = "A line ending in a backslash \\\nholds a hard break.\n";
    assert_eq!(findings(escaped), Vec::<Diagnostic>::new());
}

/// The proposal's own fixture reports both of its breaks at no boundary,
///  and each of them is one a join can repair:
///  the first line ends in a word and not in a comma,
///  so the comma inside it is not the break this class reads.
#[test]
fn a_break_inside_a_line_at_a_comma_is_not_the_break_this_class_reads() {
    let source: &str = "Aaa bbb, ccc ddd eee\nthe\nfff ggg hhh.\n";
    let reported: Vec<Diagnostic> = findings(source);
    assert_eq!(reported.len(), 2);
    assert_eq!(
        quoted_lines(&reported[0]),
        (String::from("Aaa bbb, ccc ddd eee"), String::from("the"))
    );
    assert_eq!(
        quoted_lines(&reported[1]),
        (String::from("the"), String::from("fff ggg hhh."))
    );
}

/// A line that ends at a prose break point is where the sibling rule wants it to end,
///  so the break after it is not this class.
#[test]
fn a_break_after_a_line_that_ends_at_a_prose_break_point_is_not_reported() {
    let source: &str = "Aaa bbb,\nccc ddd eee\n";
    assert_eq!(findings(source), Vec::<Diagnostic>::new());
}

/// The host line's bound decides a Rust doc comment's break,
///  because a join counts the marker and indent the host file writes,
///  and the byte count of the joined line is what the survey's model asks about.
#[test]
fn the_host_line_s_bound_decides_a_rust_doc_comment_s_break() {
    let next: &str = "holds the tail.";
    // A joined line one character under the limit, measured as the rule measures it.
    let previous: String = "x".repeat(JOINED_LINE_LIMIT - 1 - next.len() - 1);
    let source: String = format!("{previous}\n{next}\n");
    assert_eq!(findings(source.as_str()).len(), 1);
    // The same lines under a host that writes four characters before each line reach it.
    assert_eq!(
        findings_under_host(source.as_str(), 4),
        Vec::<Diagnostic>::new()
    );
}

/// The message names the break,
///  the two lines a join would put on one line,
///  and that the rule has no fix yet.
/// The finding itself carries no fix.
#[test]
fn the_message_names_the_break_its_two_lines_and_the_missing_fix() {
    let source: &str = "The runner keeps its record in the folder\n`keep/` holds it.\n";
    let reported: Vec<Diagnostic> = findings(source);
    assert_eq!(reported.len(), 1);
    assert_eq!(
        reported[0].message,
        format!(
            "A line break stands at no semantic boundary, and joining the two lines repairs this break: \"The runner keeps its record in the folder\" and \"`keep/` holds it.\"{MESSAGE_TAIL}"
        )
    );
    assert!(reported[0].fix.is_none());
    assert_eq!(reported[0].labels.len(), 1);
    // The break itself is the position: the end of the line that ends at no boundary.
    assert_eq!(reported[0].labels[0].span.line, 1);
    assert_eq!(reported[0].labels[0].span.length, 0);
}

/// A document whose paragraph boundaries are its own.
///  A list item's continuation and a quotation report what the class holds,
///  and so does a fenced listing.
#[test]
fn a_quotation_and_a_fence_report_only_their_own_breaks() {
    let quoted: &str = "> The runner keeps its record in the folder\n> `keep/` holds it.\n";
    // The next line's `>` opens a block, so the join's own guard refuses it.
    assert_eq!(findings(quoted), Vec::<Diagnostic>::new());
    let fenced: &str =
        "```text\nThe runner keeps its record in the folder\n`keep/` holds it.\n```\n";
    assert_eq!(findings(fenced), Vec::<Diagnostic>::new());
}
