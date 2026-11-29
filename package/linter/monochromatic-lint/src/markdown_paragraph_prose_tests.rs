//! What:
//!  Controls for the paragraph fold:
//!  the text node a break point stands in,
//!  the words after a break point,
//!  and the work a paragraph of many lines costs.
//! Why:
//!  The fold answers two questions the break-point rule asks for every pair of a paragraph's lines,
//!  so a control has to show both answers and the cost of asking them,
//!  and the cost is counted and not timed:
//!  a clock would read this machine's load.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe(ParagraphProse.name, () => { /* holder, words after, and the work count */ });
//! ```

/// Import the fold under test and the parse that builds it.
use super::ParagraphProse;
/// Import the counted work one fold and one set of questions did.
use crate::counted_work;
/// Import the node kinds a fixture's paragraph and text nodes are found by.
use crate::markdown_source::MarkdownSource;
/// Import the node kind catalog the controls compare against.
use satteri_ast::mdast::MdastNodeType;

/// What:
///  One fixture in a parsed source,
///  with the paragraph its first paragraph node is.
/// Why:
///  A control asks its questions of one real parse and one paragraph,
///  because the fold's answer is the tree's and not a line model's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parsed(source: string): [MarkdownSource, number];
/// ```
fn parsed(source: &str) -> (MarkdownSource, u32) {
    let context: MarkdownSource =
        MarkdownSource::new(String::from("prose.md"), String::from(source), false)
            .expect("the fixture parses");
    let paragraph: u32 = context
        .visible_nodes()
        .iter()
        .copied()
        .find(|id| return context.kind(*id) == MdastNodeType::Paragraph)
        .expect("the fixture holds a paragraph");
    return (context, paragraph);
}

/// What:
///  Whether the bytes after a fixture's sentence period carry a word,
///  read with the fold the rule reads.
/// Why:
///  Two fixtures that differ in one thing:
///  a word after the period,
///  show the markup answer and its positive control together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordsAfterThePeriod(source: string): boolean;
/// ```
fn words_after_the_period(source: &str) -> bool {
    let (context, paragraph) = parsed(source);
    let mut prose: ParagraphProse = ParagraphProse::new(&context, paragraph).expect("no cycle");
    let period: usize = source
        .find('.')
        .expect("the fixture holds the sentence's period");
    let end: usize = source.find('\n').expect("the fixture holds a line ending");
    return prose.carries_prose(&context, period + 1, end);
}

/// A break point inside a text node finds that node,
///  and a byte inside a code span finds none,
///  because the rule reads break points from text nodes alone.
#[test]
fn a_break_point_is_answered_by_the_text_node_that_holds_it() {
    let source: &str = "alpha beta, delta `code,` epsilon\n";
    let (context, paragraph) = parsed(source);
    let mut prose: ParagraphProse = ParagraphProse::new(&context, paragraph).expect("no cycle");
    let comma: usize = source.find(',').expect("the fixture holds a comma");
    let holder: u32 = prose.text_at(comma).expect("a text node holds the comma");
    assert_eq!(context.kind(holder), MdastNodeType::Text);
    let inside_code: usize = source.find("code").expect("the fixture holds a code span");
    assert_eq!(prose.text_at(inside_code), None);
}

/// The words after a break point are read from that point alone,
///  so an inline element's own content counts as markup and a following word does not.
#[test]
fn the_words_after_a_break_point_are_read_from_that_point() {
    // The tag and the `1` its element spells are no word of the prose.
    assert!(!words_after_the_period(
        "This ends in html.<sup>1</sup>\nNext sentence words follow\n"
    ));
    // A word on the same line is, which is the positive control this answer needs.
    assert!(words_after_the_period(
        "This ends in html. and then\nNext sentence words follow\n"
    ));
}

/// A paragraph of many lines costs one visit for each of its nodes and one step for each of its runs,
///  and not the square of its length.
/// The count is what the control reads:
///  a clock would read this machine's load.
/// The fold visited no node before the change,
///  so the earlier shape's visits grew with the paragraph squared.
#[test]
fn a_paragraph_of_many_lines_is_folded_once_and_asked_in_one_pass() {
    let line: &str = "alpha *beta* gamma, delta `code` epsilon\n";
    let mut counts: Vec<(usize, usize, usize)> = Vec::<(usize, usize, usize)>::new();
    for lines in [40usize, 80, 160] {
        let source: String = format!("first words here\n{}", line.repeat(lines));
        let (context, paragraph) = parsed(source.as_str());
        counted_work::reset();
        let mut prose: ParagraphProse = ParagraphProse::new(&context, paragraph).expect("no cycle");
        // The rule's own question, asked once for every pair of the paragraph's lines.
        let mut previous: usize = 0;
        while let Some(ending) = source[previous..].find('\n') {
            let end: usize = previous + ending;
            prose.carries_prose(&context, previous, end);
            previous = end + 1;
            if previous >= source.len() {
                break;
            }
        }
        // One fold is one walk of the paragraph's subtree, and no pair of lines asks for another.
        assert_eq!(
            counted_work::subtree_walks(),
            1,
            "{} pairs of lines asked for {} subtree walks",
            lines,
            counted_work::subtree_walks()
        );
        counts.push((
            lines,
            counted_work::folded_nodes(),
            counted_work::asked_runs(),
        ));
    }
    // One fold visits each node once and each question steps each run once, so the work grows with the
    // paragraph and not with its square: doubling the lines may not multiply either count by four.
    for pair in counts.windows(2) {
        let (shorter, longer) = (pair[0], pair[1]);
        assert_eq!(longer.0, shorter.0 * 2);
        assert!(
            longer.1 < shorter.1 * 3,
            "the fold's visits grew from {} to {} when the lines doubled",
            shorter.1,
            longer.1
        );
        assert!(
            longer.2 < shorter.2 * 3,
            "the questions' steps grew from {} to {} when the lines doubled",
            shorter.2,
            longer.2
        );
    }
}

/// The fold's count of a two-line paragraph is its own nodes,
///  which is the positive control of the growth bound above:
///  a count that read nothing would pass every bound.
#[test]
fn a_fold_that_visits_nothing_fails_the_growth_bound() {
    let source: &str = "alpha beta gamma\nepsilon zeta eta\n";
    let (context, paragraph) = parsed(source);
    counted_work::reset();
    let _prose: ParagraphProse = ParagraphProse::new(&context, paragraph).expect("no cycle");
    assert!(
        counted_work::folded_nodes() > 0,
        "the fold visited no node, so its growth bound says nothing"
    );
}
