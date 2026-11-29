//! What:
//!  Controls for the paragraph fold:
//!  the text node a break point stands in,
//!  the words after a break point,
//!  the answers a question asked out of order still gets,
//!  and the work a paragraph of many lines costs.
//! Why:
//!  The fold answers the questions the break-point rule asks for every pair of a paragraph's lines,
//!  so a control has to show every answer and the cost of asking them,
//!  and the cost is counted and not timed:
//!  a clock would read this machine's load.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe(ParagraphProse.name, () => { /* holder, words after, out-of-order answers, and the work count */ });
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
///  Whether the bytes after a fixture's first sentence period carry a word,
///  read with the fold the rule reads.
/// Why:
///  Two fixtures that differ in one thing:
///  what stands after the period,
///  show the markup answer and its positive control together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordsAfterThePeriod(source: string): boolean;
/// ```
fn words_after_the_period(source: &str) -> bool {
    let (context, paragraph) = parsed(source);
    let prose: ParagraphProse = ParagraphProse::new(&context, paragraph).expect("no cycle");
    let period: usize = source
        .find('.')
        .expect("the fixture holds the sentence's period");
    let end: usize = source.find('\n').expect("the fixture holds a line ending");
    return prose.carries_prose(&context, period + 1, end);
}

/// What:
///  Whether the bytes after a one-line fixture's sentence period carry a word,
///  measured to the paragraph's own end.
/// Why:
///  A number between two tags is one text node,
///  and a fixture whose remainder runs to the paragraph's end keeps that node from merging with a later line's words,
///  which is what lets the tag question decide alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordsToTheParagraphEnd(source: string): boolean;
/// ```
fn words_to_the_paragraph_end(source: &str) -> bool {
    let (context, paragraph) = parsed(source);
    let prose: ParagraphProse = ParagraphProse::new(&context, paragraph).expect("no cycle");
    let period: usize = source
        .find('.')
        .expect("the fixture holds the sentence's period");
    return prose.carries_prose(&context, period + 1, source.trim_end_matches('\n').len());
}

/// A break point inside a text node finds that node,
///  and a byte inside a code span finds none,
///  because the rule reads break points from text nodes alone.
#[test]
fn a_break_point_is_answered_by_the_text_node_that_holds_it() {
    let source: &str = "alpha beta, delta `code,` epsilon\n";
    let (context, paragraph) = parsed(source);
    let prose: ParagraphProse = ParagraphProse::new(&context, paragraph).expect("no cycle");
    let comma: usize = source.find(',').expect("the fixture holds a comma");
    let holder: u32 = prose.text_at(comma).expect("a text node holds the comma");
    assert_eq!(context.kind(holder), MdastNodeType::Text);
    let inside_code: usize = source.find("code").expect("the fixture holds a code span");
    assert_eq!(prose.text_at(inside_code), None);
}

/// The words after a break point are read from that point alone,
///  so a marker an inline element carries counts as markup and a following word does not.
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

/// A closed element whose own text holds letters carries words a reader reads,
///  so the prose after the period continues into it.
/// The second-pass read's own line is the first,
///  where the release before this round counted those words as markup.
#[test]
fn a_closed_element_that_holds_letters_carries_words() {
    assert!(words_after_the_period(
        "Press the key. <b>Ctrl C copies it</b>\nnext line continues the clause.\n"
    ));
    assert!(words_after_the_period(
        "Open the file notes.<code>txt</code>\nnext line continues the clause.\n"
    ));
    // The control that the element's own tag is still no word: the same line with no text inside it.
    assert!(!words_after_the_period(
        "Press the key. <b></b>\nnext line continues the clause.\n"
    ));
}

/// A void element holds no end tag,
/// so the words after it stand outside every element.
/// The tag list is the HTML standard's own.
#[test]
fn a_void_element_leaves_the_words_after_it_outside() {
    for source in [
        "See the figure.<img src=\"apng\"> and words after it\nnext line continues the clause.\n",
        "First sentence.<br>more words trailing here\nnext line continues the clause.\n",
        "Start <hr> sentence, ends here. Then words here\nnext line continues the clause.\n",
        "A<wbr>b sentence, ends here. Then words here\nnext line continues the clause.\n",
    ] {
        assert!(
            words_after_the_period(source),
            "a void tag silenced the words after it: {source}"
        );
    }
    // A number after a void tag is one text node that holds no letter,
    //  so the tag question decides alone whether that node stands inside an element:
    //  with a void tag counted as an element, the number is markup.
    for source in [
        "First sentence.<br>42",
        "See the figure.<img src=\"apng\"> 7",
    ] {
        assert!(
            words_to_the_paragraph_end(source),
            "a void tag silenced the mark after it: {source}"
        );
    }
}

/// A start tag no end tag of the paragraph closes opens no element,
///  so text that only looks like a tag hides no word.
#[test]
fn a_start_tag_that_never_closes_leaves_the_words_after_it_outside() {
    for source in [
        "Returns an Option<T>. If the value is empty\nreturns nothing here at all.\n",
        "Done.<span>trailing words here</span>\nnext line continues the clause.\n",
    ] {
        assert!(
            words_after_the_period(source),
            "an unclosed tag silenced the words after it: {source}"
        );
    }
    // Text that only looks like a tag, then a number that stands to the paragraph's end.
    assert!(
        words_to_the_paragraph_end("Returns an Option<T>. 42"),
        "a tag that never closes silenced the mark after it"
    );
    // A tag split across two physical lines puts a line ending inside itself,
    //  so this fixture is measured to the end of its second physical line.
    let split: &str = "First sentence.<e\nf> more words, here\nnext line continues the clause.\n";
    let (context, paragraph) = parsed(split);
    let prose: ParagraphProse = ParagraphProse::new(&context, paragraph).expect("no cycle");
    let period: usize = split.find('.').expect("the fixture ends a sentence");
    let first_ending: usize = split.find('\n').expect("the fixture holds a line ending");
    let second_ending: usize = split[first_ending + 1..]
        .find('\n')
        .expect("the fixture holds a second line ending")
        + first_ending
        + 1;
    assert!(
        prose.carries_prose(&context, period + 1, second_ending),
        "a tag split across lines silenced the words after it: {split}"
    );
    // The control: an element the paragraph does close still makes the mark it carries no word.
    assert!(!words_after_the_period(
        "This ends in html.<sup>1</sup>\nNext sentence words follow\n"
    ));
    // The same element holding a word is prose, which is what makes the answer above discriminate.
    assert!(words_after_the_period(
        "This ends in html.<sup>see the note</sup>\nNext sentence words follow\n"
    ));
}

/// The same question asked twice,
///  and a question about an earlier byte than the one before it,
///  answer exactly what the first ask answered.
/// The release before this round moved one forward-only cursor from both questions,
///  so a second question about a line's own break point found no text node there,
///  and the fixer joined a second sentence onto a line that ends at one.
#[test]
fn a_question_asked_again_or_earlier_gets_the_same_answer() {
    let source: &str = "alpha, beta, end.[^1]\nSecond sentence starts here.\n\n[^1]: a.\n";
    let (context, paragraph) = parsed(source);
    let prose: ParagraphProse = ParagraphProse::new(&context, paragraph).expect("no cycle");
    // The line's own last break point, which is the period before the footnote reference.
    let period: usize =
        source.find("end.").expect("the fixture ends a sentence") + "end.".len() - 1;
    let comma: usize = source.find(',').expect("the fixture holds a comma");
    let line_end: usize = source.find('\n').expect("the fixture holds a line ending");
    let holder: Option<u32> = prose.text_at(period);
    assert_eq!(
        holder,
        Some(prose.text_at(period).expect("a text node holds the period")),
        "{holder:?}"
    );
    // The words question moves nothing the break-point question reads.
    assert!(!prose.carries_prose(&context, period + 1, line_end));
    assert_eq!(
        prose.text_at(period),
        holder,
        "the same offset asked twice answered differently"
    );
    // An earlier byte than the one just asked about finds its own word, and its own text node.
    assert!(prose.carries_prose(&context, comma + 1, line_end));
    assert_eq!(
        prose.text_at(comma),
        holder,
        "an earlier offset answered differently after a later one"
    );
    // The control: a byte no text node holds answers `None`, so `Some` above is an answer and not a stuck cursor.
    let outside: usize = source
        .find("[^1]")
        .expect("the fixture holds a footnote reference");
    assert_eq!(prose.text_at(outside), None);
}

/// The last break point of a line is read from the paragraph's prose,
///  so a break-point character inside a footnote label,
///  a tag's attribute,
///  a comment,
///  or a link's destination is no sentence end and hides none.
#[test]
fn the_last_break_point_of_a_line_is_read_from_the_prose() {
    for (source, ends_at) in [
        (
            "A first sentence ends here.[^fn:1]\nnext line\n\n[^fn:1]: a.\n",
            "here.",
        ),
        (
            "A first sentence ends here.<sup id=\"fn:1\">1</sup>\nnext line\n",
            "here.",
        ),
        (
            "A first sentence ends here.<a href=\"#n.1\">1</a>\nnext line\n",
            "here.",
        ),
        (
            "A first sentence ends here.<!-- a. b -->\nnext line\n",
            "here.",
        ),
        ("A first sentence ends here. `code.x`\nnext line\n", "here."),
    ] {
        let (context, paragraph) = parsed(source);
        let prose: ParagraphProse = ParagraphProse::new(&context, paragraph).expect("no cycle");
        let line_end: usize = source.find('\n').expect("the fixture holds a line ending");
        let found: Option<usize> =
            prose.last_break_point(&context, 0, line_end, |character: char| {
                return character == '.';
            });
        let expected: usize =
            source.find(ends_at).expect("the fixture ends here") + ends_at.len() - 1;
        assert_eq!(found, Some(expected), "{source}");
    }
}

/// A paragraph of many lines costs one visit for each of its nodes,
///  one step for each run the words question reads,
///  and one comparison for each halving a search reads,
///  and not the square of its length.
/// The count is what the control reads:
///  a clock would read this machine's load.
/// The fold visited no node before the change,
///  so the earlier shape's visits grew with the paragraph squared,
///  and a search that read every run from the first one grows the same way.
#[test]
fn a_paragraph_of_many_lines_is_folded_once_and_asked_in_one_pass() {
    let line: &str = "alpha *beta* gamma, delta `code` epsilon\n";
    let mut counts: Vec<(usize, usize, usize, usize)> = Vec::<(usize, usize, usize, usize)>::new();
    for lines in [40usize, 80, 160] {
        let source: String = format!("first words here\n{}", line.repeat(lines));
        let (context, paragraph) = parsed(source.as_str());
        counted_work::reset();
        let prose: ParagraphProse = ParagraphProse::new(&context, paragraph).expect("no cycle");
        // The rule's own question, asked once for every pair of the paragraph's lines.
        let mut previous: usize = 0;
        while let Some(ending) = source[previous..].find('\n') {
            let end: usize = previous + ending;
            prose.carries_prose(&context, previous, end);
            prose.text_at(previous);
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
            counted_work::searched_runs(),
        ));
    }
    // One fold visits each node once, each question steps each run once, and each search halves the runs,
    // so the work grows with the paragraph and not with its square:
    // doubling the lines may not multiply a count by four.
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
        assert!(
            longer.3 < shorter.3 * 3,
            "the searches' comparisons grew from {} to {} when the lines doubled",
            shorter.3,
            longer.3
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
    let prose: ParagraphProse = ParagraphProse::new(&context, paragraph).expect("no cycle");
    assert!(
        counted_work::folded_nodes() > 0,
        "the fold visited no node, so its growth bound says nothing"
    );
    // The search's own count is the second positive control: a question that searched nothing sits at run zero.
    prose.carries_prose(&context, 0, source.len());
    assert!(
        counted_work::searched_runs() > 0,
        "the search compared no run, so its growth bound says nothing"
    );
}
