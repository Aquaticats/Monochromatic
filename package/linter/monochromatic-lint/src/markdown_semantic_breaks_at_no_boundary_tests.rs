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
/// Import the grouped edit application the fix loop uses,
///  and the class that keeps a join out of plain `--fix`.
use crate::edits::{
    Fix,
    FixClass,
    apply_fixes,
};
/// Import the join's own limit,
///  which a fixture is measured against so a control says why it is refused.
use crate::markdown_fragment_joins::JOINED_LINE_LIMIT;
/// Import the native parse the rule reads.
use crate::markdown_source::MarkdownSource;

/// The sentence the message ends with,
///  which says what a join leaves standing and which flag joins the lines.
const MESSAGE_TAIL: &str = ". A dash at the break stays in the joined line, and joining these two lines can leave a later break of the paragraph too long to join. `--fix-content` joins them, and plain `--fix` does not.";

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
        .expect("the message ends with the flag that joins the lines")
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
///  and the same line with a word after the period is,
///  which is the positive control.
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
///  and which flag joins them.
/// The finding itself carries that join.
#[test]
fn the_message_names_the_break_its_two_lines_and_the_flag_that_joins_them() {
    let source: &str = "The runner keeps its record in the folder\n`keep/` holds it.\n";
    let reported: Vec<Diagnostic> = findings(source);
    assert_eq!(reported.len(), 1);
    assert_eq!(
        reported[0].message,
        format!(
            "A line break stands at no semantic boundary, and joining the two lines repairs this break: \"The runner keeps its record in the folder\" and \"`keep/` holds it.\"{MESSAGE_TAIL}"
        )
    );
    assert!(reported[0].fix.is_some());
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

/// The indent the deeper lines of the irregular-indent fixture carry,
///  four columns past the first continuation's two.
const DEEPER_INDENT: &str = "      ";

/// What:
///  The lines of the irregular-indent fixture:
///  a list item whose second line is indented two columns and whose third and fourth are indented six.
/// Why:
///  The bound of a joined line has to count the column the line that stays actually has,
///  and this is the one shape where the paragraph's first continuation indent is not that column.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deeperParagraph(previousLength: number): string;
/// ```
fn deeper_paragraph(previous_length: usize) -> String {
    return format!(
        "- first line words\n  second line words\n{DEEPER_INDENT}{}\n{DEEPER_INDENT}tail words\n",
        "y".repeat(previous_length)
    );
}

/// What:
///  Whether either finding of a fixture names the deeper line as the line the break ends.
/// Why:
///  The control asks about one pair,
///  and the fixture's first pair is reported either way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportsTheDeeperLine(reported: Diagnostic[]): boolean;
/// ```
fn reports_the_deeper_line(reported: &[Diagnostic]) -> bool {
    return reported
        .iter()
        .any(|finding| return quoted_lines(finding).0.starts_with('y'));
}

/// A line indented deeper than the paragraph's first continuation is measured at its own column,
///  so a break whose joined line reaches the bound there is not reported.
/// The second-pass read measured this on `deeper2.md`:
/// the paragraph's first continuation is indented two columns and the deeper line six,
/// and the bound counted the two.
#[test]
fn a_break_whose_joined_line_reaches_the_bound_at_the_deeper_indent_is_not_reported() {
    let tail: usize = "tail words".len();
    let at_limit: Vec<Diagnostic> =
        findings(deeper_paragraph(JOINED_LINE_LIMIT - DEEPER_INDENT.len() - 1 - tail).as_str());
    assert!(
        !reports_the_deeper_line(&at_limit),
        "a joined line of {JOINED_LINE_LIMIT} characters is the bound itself"
    );
    // The positive control: one character less and the same break is reported.
    let under: Vec<Diagnostic> =
        findings(deeper_paragraph(JOINED_LINE_LIMIT - DEEPER_INDENT.len() - 1 - tail - 1).as_str());
    assert!(reports_the_deeper_line(&under));
}

/// Joining the first pair of a three-line paragraph can leave the second break too long to join,
///  so that break's finding goes silent without being repaired,
///  which is what the message says beside the repair it offers.
/// The three lines hold ten words each,
///  so every pair is under the bound and the three together are not.
#[test]
fn a_join_that_leaves_a_later_break_too_long_silences_it_and_the_message_says_so() {
    // No line of the fixture ends at a break point, which is what makes each break this class's own.
    let first: &str = "The record of that run sits in the folder beside it";
    // The second line opens no permitted word, which is what keeps the first break a finding.
    let second: &str = "the next round reads it before it writes one byte";
    let third: &str = "of the report that the same round writes at its end.";
    let source: String = format!("{first}\n{second}\n{third}\n");
    let reported: Vec<Diagnostic> = findings(source.as_str());
    assert_eq!(reported.len(), 2);
    // Each pair is under the bound and the three lines together are not, so the fixture is the shape itself.
    assert!(first.len() + 1 + second.len() < JOINED_LINE_LIMIT);
    assert!(second.len() + 1 + third.len() < JOINED_LINE_LIMIT);
    assert!(first.len() + 1 + second.len() + 1 + third.len() >= JOINED_LINE_LIMIT);
    assert!(
        reported[0]
            .message
            .contains("leave a later break of the paragraph too long to join")
    );
    assert_eq!(
        quoted_lines(&reported[0]),
        (String::from(first), String::from(second))
    );
    // The repair the message offers, applied: one space instead of the first line ending.
    let joined: String = format!("{first} {second}\n{third}\n");
    assert_eq!(
        findings(joined.as_str()),
        Vec::<Diagnostic>::new(),
        "the second break is silenced by the first join and not repaired"
    );
}

/// A sentence end is a boundary in the prose,
///  so a break-point character inside a footnote label,
///  a tag's attribute,
///  a comment or a link's destination hides no sentence end before it.
/// The shapes are the second-pass read's own list,
///  each reported by the release before this round and silent after it.
#[test]
fn a_sentence_end_before_markup_that_holds_a_break_point_is_not_reported() {
    for line in [
        "A first sentence ends here.[^fn:1]",
        "A first sentence ends here.[^note.1]",
        "A first sentence ends here.[^a.b][^c:d]",
        "A first sentence ends here.<sup id=\"fn:1\">1</sup>",
        "A first sentence ends here.<sup class=\"a.b\">1</sup>",
        "A first sentence ends here.<a href=\"#n.1\">1</a>",
        "A first sentence ends here.<a href=\"#n,1\">1</a>",
        "A first sentence ends here.<sup title=\"See note. Two\">1</sup>",
        "A first sentence ends here.<!-- a. b -->",
        "A first sentence ends here.[1](https://x/y)",
    ] {
        let source: String = format!(
            "{line}\nnext line continues the clause.\n\n[^fn:1]: a.\n[^note.1]: a.\n[^a.b]: a.\n[^c:d]: b.\n"
        );
        assert_eq!(
            findings(source.as_str()),
            Vec::<Diagnostic>::new(),
            "{line}"
        );
    }
    // The positive control: a word after the period is the break this class reports.
    let with_a_word: &str =
        "A first sentence ends here. and more words\nnext line continues the clause.\n";
    assert_eq!(findings(with_a_word).len(), 1);
}

/// A tag that never closes hides no word:
///  a void element,
///  a start tag the paragraph never answers with an end tag,
///  and text that only looks like a tag all leave the words after them words a reader reads.
/// Each line was silent in the release before this round and is reported after it.
#[test]
fn a_tag_that_never_closes_hides_no_words_of_the_line() {
    for line in [
        "First sentence.<br>more words trailing here",
        "See the figure.<img src=\"apng\"> and words after it",
        "A badge <img src=\"apng\"> Welcome to the docs. We cover",
        "Start <hr> sentence, ends here. Then words here",
        "A<wbr>b sentence, ends here. Then words here",
        "Done.<span>trailing words here</span>",
        "Open the file notes.<code>txt</code>",
        "Returns an Option<T>. If the value is empty",
        "First sentence.<e\nf> more words, here",
        // A number bounded by markup is one text node holding no letter,
        //  so the tag question decides alone whether it stands inside an element.
        "First sentence.<br>42 <br>",
        "Returns an Option<T>. 42 <br>",
    ] {
        let source: String = format!("{line}\nnext line continues the clause.\n");
        let reported: Vec<Diagnostic> = findings(source.as_str());
        assert_eq!(reported.len(), 1, "{line}");
        assert_eq!(reported[0].code, RULE);
    }
    // The control the answer needs: a marker element carries no word, so its line is no break of this class.
    assert_eq!(
        findings("First sentence.<sup>1</sup>\nnext line continues the clause.\n"),
        Vec::<Diagnostic>::new()
    );
}

/// Words inside an element that does close are words a reader reads,
///  because the record's own sentence about markup was written for a marker
///  and a marker is an element whose text holds no letter.
/// The pick is the session's,
///  with the owner's veto open.
#[test]
fn words_inside_a_closed_element_are_words_of_the_line() {
    for line in [
        "Press the key. <b>Ctrl C copies it</b>",
        "Done.<span>trailing words here</span>",
        "Open the file notes.<code>txt</code>",
    ] {
        let source: String = format!("{line}\nnext line continues the clause.\n");
        assert_eq!(findings(source.as_str()).len(), 1, "{line}");
    }
    // A marker whose text holds no letter stays the boundary the record names,
    //  and the same element holding a word is a line of this class.
    assert_eq!(
        findings("Done.<sup>1</sup>\nnext line continues the clause.\n"),
        Vec::<Diagnostic>::new()
    );
    assert_eq!(
        findings("Done.<sup>see the note</sup>\nnext line continues the clause.\n").len(),
        1
    );
}

/// The fixes of one pass over a fixture,
///  applied as the fix loop applies them.
fn one_pass(source: &str) -> String {
    let mut fixes: Vec<Fix> = Vec::<Fix>::new();
    for finding in findings(source) {
        fixes.extend(finding.fix);
    }
    return apply_fixes(source, fixes.as_slice())
        .expect("the joins of one pass do not overlap")
        .source;
}

/// A clause piece of this many characters that holds no break point and opens no listed word.
fn piece(
    letter: &str,
    width: usize,
) -> String {
    return letter.repeat(width);
}

/// A reported break carries the join of its two lines,
///  and the join is a content-class fix,
///  so the format task's plain `--fix` never applies it (decision 7).
#[test]
fn a_reported_break_carries_the_join_as_a_content_fix() {
    let source: &str = "The runner keeps its record in the folder\n  `keep/` holds it.\n";
    let reported: Vec<Diagnostic> = findings(source);
    assert_eq!(reported.len(), 1);
    let fix: &Fix = reported[0]
        .fix
        .as_ref()
        .expect("the finding carries a join");
    assert_eq!(fix.class, FixClass::Content);
    assert_eq!(
        one_pass(source),
        "The runner keeps its record in the folder `keep/` holds it.\n"
    );
}

/// Two breaks whose own pairs fit the bound can overrun it together,
///  so one pass counts the line the joins before it have already lengthened.
/// Without that count this fixture becomes one line over the bound.
#[test]
fn the_joins_of_one_pass_never_write_a_line_at_the_bound() {
    let half: usize = JOINED_LINE_LIMIT / 2;
    let first: String = piece("a", half);
    let second: String = piece("b", half - 2);
    let third: String = piece("c", half - 2);
    let source: String = format!("{first}\n{second}\n{third}\n");
    assert_eq!(findings(source.as_str()).len(), 2);
    let joined: String = one_pass(source.as_str());
    assert_eq!(joined, format!("{first} {second}\n{third}\n"));
    // The break that stays is one no join may repair, so the next pass reports nothing.
    assert_eq!(findings(joined.as_str()), Vec::<Diagnostic>::new());
}

/// A break the bound keeps starts a new line,
///  and the next break is measured from that line and not from the one before it.
#[test]
fn a_break_the_bound_keeps_starts_the_next_line_s_own_count() {
    let half: usize = JOINED_LINE_LIMIT / 2;
    let first: String = piece("a", half);
    let second: String = piece("b", half - 2);
    let third: String = piece("c", half - 2);
    let fourth: String = piece("d", half - 2);
    let source: String = format!("{first}\n{second}\n{third}\n{fourth}\n");
    assert_eq!(
        one_pass(source.as_str()),
        format!("{first} {second}\n{third} {fourth}\n")
    );
}

/// A break no join may touch ends the count too:
///  the line after a boundary is measured by itself.
#[test]
fn a_boundary_between_two_joins_ends_the_count() {
    let half: usize = JOINED_LINE_LIMIT / 2;
    let first: String = piece("a", half);
    let second: String = piece("b", half - 3);
    let third: String = piece("c", half);
    let fourth: String = piece("d", half - 2);
    let source: String = format!("{first}\n{second},\n{third}\n{fourth}\n");
    assert_eq!(
        one_pass(source.as_str()),
        format!("{first} {second},\n{third} {fourth}\n")
    );
}

/// Chinese and Japanese text writes no space between its characters,
///  so a join between two of them writes none,
///  and a join with a Latin word on either side writes the one space every other join writes.
/// The quoted title is the one such break the tree held,
/// in `doc/decision/translation-repair-work-titles-established-vocabulary.md`.
#[test]
fn a_join_between_two_ideographs_writes_no_space() {
    assert_eq!(
        one_pass("这里标题\n对应的英文词是 dysphoria\n"),
        "这里标题对应的英文词是 dysphoria\n"
    );
    assert_eq!(one_pass("这里标题\ndysphoria\n"), "这里标题 dysphoria\n");
    assert_eq!(one_pass("dysphoria\n这里标题\n"), "dysphoria 这里标题\n");
}
