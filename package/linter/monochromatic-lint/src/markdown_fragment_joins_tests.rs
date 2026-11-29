//! What:
//!  Fragment-join decisions on literal paragraph sources.
//! Why:
//!  A join must change one line ending and the spaces around it,
//!  and must decline every line the rule itself owns.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Assert each declining reason and one join, then apply the answers as edits.
//! ```

/// Import the join the module builds and its limit.
use super::{
    FragmentJoin,
    JOINED_LINE_LIMIT,
    fragment_joins,
};
/// Import the grouped edit application the rule's fix goes through.
use crate::edits::{
    Edit,
    Fix,
    FixClass,
    apply_fixes,
};
/// Import the paragraph fold the guards ask their break-point question of.
use crate::markdown_paragraph_prose::ParagraphProse;
/// Import the native parse,
///  because the join reads the rule's own tree to answer where a break lands.
use crate::markdown_source::MarkdownSource;
/// Import the node kind the paragraph lookup branches on.
use satteri_ast::mdast::MdastNodeType;

/// The offset a fragment starts at,
///  taken from the source the test writes rather than counted by hand.
fn fragment_at(
    source: &str,
    written: &str,
) -> usize {
    return source.find(written).expect("the test writes this fragment");
}

/// Parse a fixture the way the rule parses a document,
///  so every join answer comes from the tree the rule itself reads.
fn parse(source: &str) -> MarkdownSource {
    return MarkdownSource::new(String::from("joins.md"), String::from(source), false)
        .expect("the fixture parses");
}

/// The paragraph a fragment stands in,
///  which is the unit the rule plans its breaks and joins for.
fn paragraph_holding(
    context: &MarkdownSource,
    at: usize,
) -> u32 {
    for id in context.visible_nodes() {
        if context.kind(*id) != MdastNodeType::Paragraph {
            continue;
        }
        let (start, end): (usize, usize) = context.offsets(*id);
        if start <= at && at < end {
            return *id;
        }
    }
    // `panic!` here reports a fixture that holds no paragraph where the test put its fragment.
    panic!("the fixture holds a paragraph at {at}");
}

/// Apply the answers exactly as the rule's fix does,
///  one space for the ending and indentation of each joined fragment.
fn joined(
    source: &str,
    fragments: &[usize],
) -> String {
    return joined_under_host(source, fragments, 0);
}

/// Apply the answers as a host file of its own prefix width would show them.
fn joined_under_host(
    source: &str,
    fragments: &[usize],
    host_prefix_chars: usize,
) -> String {
    let context: MarkdownSource = parse(source).with_host_prefix_chars(host_prefix_chars);
    // Every fixture here holds one paragraph, and the first fragment names it.
    let paragraph: u32 = paragraph_holding(&context, fragments[0]);
    let mut prose: ParagraphProse = ParagraphProse::new(&context, paragraph).expect("no cycle");
    let answers: Vec<Option<FragmentJoin>> =
        fragment_joins(&context, &mut prose, paragraph, source.len(), fragments);
    let mut edits: Vec<Edit> = Vec::<Edit>::new();
    for answer in answers.into_iter().flatten() {
        edits.push(Edit {
            start: answer.start,
            end: answer.end,
            replacement: String::from(" "),
        });
    }
    let fix: Fix = Fix {
        class: FixClass::Whitespace,
        edits,
    };
    return apply_fixes(source, &[fix]).expect("apply").source;
}

/// The indent the deeper line of the irregular-indent fixture carries,
///  which is the paragraph's first continuation indent plus four more columns.
const DEEPER_INDENT: &str = "      ";

/// The following word that makes a line holding this fragment as wide as it is asked to be,
///  counted as the join counts it:
///  the fragment,
///  one space and the word.
fn following_word_of_width(width: usize) -> String {
    // The fragment every width fixture joins, and the one space the join writes beside it.
    let fragment: &str = "the";
    return "x".repeat(width - fragment.len() - 1);
}

/// A word the old wrap cut off joins the line that continues its clause.
#[test]
fn a_fragment_the_old_wrap_cut_joins_the_clause_that_continues_it() {
    let source: &str = "Owns the record family, the\nmanaged lock's words, the finder.\n";
    let fragment: usize = fragment_at(source, "the\n");
    assert_eq!(
        joined(source, &[fragment]),
        "Owns the record family, the managed lock's words, the finder.\n"
    );
}

/// A fragment ending at a break-point character is where the rule puts the line break,
///  so joining it would only have the rule break it again.
#[test]
fn a_fragment_ending_at_a_break_point_stays_on_its_line() {
    let source: &str = "The counts were\n4,\n5,\nheld,\nfor the pass.\n";
    for written in ["4,\n", "5,\n", "held,\n"] {
        assert_eq!(
            joined(source, &[fragment_at(source, written)]),
            source,
            "{written}"
        );
    }
    // A closing delimiter moves the rule's break past it, so it counts as the same ending.
    let quoted: &str = "The counts were\n\"4.\"\nfor the pass.\n";
    assert_eq!(joined(quoted, &[fragment_at(quoted, "\"4.\"\n")]), quoted);
}

/// A following line that opens a block carries a marker a whitespace-only fix may not delete.
#[test]
fn a_following_line_that_opens_a_block_keeps_its_marker() {
    for source in [
        "Owns the record family, the\n> managed lock's words.\n",
        "Owns the record family, the\n- managed lock's words.\n",
        "Owns the record family, the\n# managed lock's words.\n",
        "Owns the record family, the\n```\nmanaged lock's words.\n",
    ] {
        assert_eq!(
            joined(source, &[fragment_at(source, "the\n")]),
            source,
            "{source}"
        );
    }
}

/// A line ending the author marked as a hard break,
///  and a line that holds no word,
///  are the author's own line structure.
#[test]
fn a_marked_or_empty_line_is_not_a_fragment_to_join() {
    for source in [
        "Owns the record family, the  \nmanaged lock's words.\n",
        "Owns the record family, the\\\nmanaged lock's words.\n",
        "Owns the record family, the\n\nmanaged lock's words.\n",
        "Owns the record family, the\n",
    ] {
        assert_eq!(
            joined(source, &[fragment_at(source, "the")]),
            source,
            "{source:?}"
        );
    }
}

/// A join may not write a line longer than the limit,
///  which counts the indent the line is written with.
#[test]
fn a_join_that_would_pass_the_limit_is_declined() {
    let written: &str = &"x".repeat(JOINED_LINE_LIMIT);
    let source: String = format!("Owns the record family, the\n{written}\n");
    assert_eq!(
        joined(source.as_str(), &[fragment_at(source.as_str(), "the\n")]),
        source
    );
    let short: String = format!("Owns the record family, the\n{}\n", "x".repeat(3));
    assert_ne!(
        joined(short.as_str(), &[fragment_at(short.as_str(), "the\n")]),
        short
    );
}

/// A line exactly as wide as the limit is over it,
///  because the limit is the widest line the rule may write:
///  `width >= JOINED_LINE_LIMIT` declines.
#[test]
fn a_joined_line_exactly_at_the_limit_is_declined() {
    let at_limit: String = format!(
        "Owns the record family, the\n{}\n",
        following_word_of_width(JOINED_LINE_LIMIT)
    );
    assert_eq!(
        joined(
            at_limit.as_str(),
            &[fragment_at(at_limit.as_str(), "the\n")]
        ),
        at_limit
    );
    let under: String = format!(
        "Owns the record family, the\n{}\n",
        following_word_of_width(JOINED_LINE_LIMIT - 1)
    );
    assert_ne!(
        joined(under.as_str(), &[fragment_at(under.as_str(), "the\n")]),
        under
    );
}

/// The indent the fix writes is part of the width,
///  so a line the same length at the limit's own edge passes only by that indent.
#[test]
fn the_indent_a_line_carries_is_part_of_the_width() {
    // A list item whose paragraph begins two columns in, which is where a joined line begins.
    let at_limit: String = format!(
        "- Owns the record family, the\n  {}\n",
        following_word_of_width(JOINED_LINE_LIMIT - 2)
    );
    assert_eq!(
        joined(
            at_limit.as_str(),
            &[fragment_at(at_limit.as_str(), "the\n")]
        ),
        at_limit
    );
    let under: String = format!(
        "- Owns the record family, the\n  {}\n",
        following_word_of_width(JOINED_LINE_LIMIT - 3)
    );
    assert_ne!(
        joined(under.as_str(), &[fragment_at(under.as_str(), "the\n")]),
        under
    );
}

/// A line indented deeper than the paragraph's first continuation keeps its own column in the bound,
///  so a join whose line reaches the limit at that depth is declined.
/// The fixture is the shape the second-pass read measured on `deeper2.md`:
/// a list item whose second line is indented two columns and whose third and fourth are indented six,
/// and the joined line of the third and fourth reaches exactly the limit.
#[test]
fn a_line_indented_deeper_than_the_first_continuation_is_measured_at_its_own_column() {
    // The deeper line's own six columns, the space the join writes, and the following line.
    let column: usize = DEEPER_INDENT.len();
    let following: usize = "tail words".len();
    let previous: String = "y".repeat(JOINED_LINE_LIMIT - column - 1 - following);
    let deeper: String = format!(
        "- first line words\n  {}\n{DEEPER_INDENT}{previous}\n{DEEPER_INDENT}tail words\n",
        "second line words"
    );
    // The fragment is the deeper line itself, and the join would put `tail words` on it.
    assert_eq!(
        joined(deeper.as_str(), &[fragment_at(deeper.as_str(), "yyy")]),
        deeper
    );
    // The positive control: one character less and the same join is offered.
    let under: String = format!(
        "- first line words\n  second line words\n{DEEPER_INDENT}{}\n{DEEPER_INDENT}tail words\n",
        "y".repeat(JOINED_LINE_LIMIT - column - 1 - following - 1)
    );
    assert_ne!(
        joined(under.as_str(), &[fragment_at(under.as_str(), "yyy")]),
        under
    );
}

/// The characters the host writes before the line's text are part of the width,
///  so a Rust doc comment's marker and indent count as the reader counts them.
#[test]
fn the_host_prefix_is_part_of_the_width() {
    // The four characters `//! ` stand before every line of a doc comment written at column zero.
    let host_prefix_chars: usize = 4;
    let at_limit: String = format!(
        "Owns the record family, the\n{}\n",
        following_word_of_width(JOINED_LINE_LIMIT - host_prefix_chars)
    );
    assert_eq!(
        joined_under_host(
            at_limit.as_str(),
            &[fragment_at(at_limit.as_str(), "the\n")],
            host_prefix_chars
        ),
        at_limit
    );
    let under: String = format!(
        "Owns the record family, the\n{}\n",
        following_word_of_width(JOINED_LINE_LIMIT - 1 - host_prefix_chars)
    );
    assert_ne!(
        joined_under_host(
            under.as_str(),
            &[fragment_at(under.as_str(), "the\n")],
            host_prefix_chars
        ),
        under
    );
}

/// A line holding two or more breaks that ends at a sentence end keeps its line,
///  so the sentence after it is not joined onto it.
/// The line is the second-pass read's own,
///  whose fix merged two sentences.
#[test]
fn a_multi_break_line_ending_at_a_sentence_and_a_footnote_keeps_its_line() {
    let source: &str = "alpha, beta, end.[^1]\nSecond sentence starts here.\n\n[^1]: a.\n";
    let fragments: [usize; 2] = [
        fragment_at(source, "beta, end.[^1]\n"),
        fragment_at(source, "end.[^1]\n"),
    ];
    assert_eq!(joined(source, &fragments), source);
}

/// The same line with an element after its sentence end keeps its line too,
///  and so does a line holding three breaks.
#[test]
fn a_multi_break_line_ending_at_a_sentence_and_a_marker_keeps_its_line() {
    let source: &str = "alpha, beta, end.<sup>1</sup>\nSecond sentence starts here.\n";
    let fragments: [usize; 2] = [
        fragment_at(source, "beta, end.<sup>1</sup>\n"),
        fragment_at(source, "end.<sup>1</sup>\n"),
    ];
    assert_eq!(joined(source, &fragments), source);
    let three: &str = "alpha, beta, gamma, end.[^1]\nSecond sentence starts here.\n\n[^1]: a.\n";
    let three_fragments: [usize; 3] = [
        fragment_at(three, "beta, gamma, end.[^1]\n"),
        fragment_at(three, "gamma, end.[^1]\n"),
        fragment_at(three, "end.[^1]\n"),
    ];
    assert_eq!(joined(three, &three_fragments), three);
}

/// A line ending at a sentence end and then markup keeps its line,
///  because the fix's own break-point answer reads the sentence end in the prose.
/// A footnote label holding a break-point character,
///  a tag's attribute and a comment,
///  each left the release before this round joining the next sentence onto the line;
///  the plain two-word fragment below is the positive control that this fixer still joins.
#[test]
fn a_sentence_end_before_markup_that_holds_a_break_point_keeps_its_line() {
    for source in [
        "alpha, end.[^note.1]\nSecond sentence starts here.\n\n[^note.1]: a.\n",
        "alpha, end.[^fn:1]\nSecond sentence starts here.\n\n[^fn:1]: a.\n",
        "alpha, end.<sup id=\"fn:1\">1</sup>\nSecond sentence starts here.\n",
        "alpha, end.<!--- a. b --->\nSecond sentence starts here.\n",
    ] {
        assert_eq!(
            joined(source, &[fragment_at(source, "end")]),
            source,
            "{source}"
        );
    }
    let plain: &str = "alpha, end here\nSecond sentence starts here.\n";
    assert_ne!(joined(plain, &[fragment_at(plain, "end here")]), plain);
}

/// One line ending takes one join:
///  two breaks on one line leave two fragments that answer the same range,
///  and the grouped editor refuses a whole fix that starts where an accepted one starts.
#[test]
fn two_fragments_ending_at_one_line_ending_give_one_join() {
    let source: &str = "clause one, x, y\nnext line here.\n";
    let fragments: [usize; 2] = [fragment_at(source, "x, y\n"), fragment_at(source, "y\n")];
    let context: MarkdownSource = parse(source);
    let paragraph: u32 = paragraph_holding(&context, fragments[0]);
    let mut prose: ParagraphProse = ParagraphProse::new(&context, paragraph).expect("no cycle");
    let answers: Vec<Option<FragmentJoin>> =
        fragment_joins(&context, &mut prose, paragraph, source.len(), &fragments);
    assert_eq!(answers.len(), 2);
    let first: &FragmentJoin = answers[0].as_ref().expect("the first fragment joins");
    assert!(answers[1].is_none(), "one line ending takes one join");
    assert_eq!(&source[first.start..first.end], "\n");
    assert_eq!(
        joined(source, &fragments),
        "clause one, x, y next line here.\n"
    );
}

/// A fragment the rule wants to end its line stays alone even inside closing emphasis,
///  because the break lands after that delimiter and joining it would break it again.
#[test]
fn an_emphasis_closed_break_point_ends_its_line() {
    for written in [
        "*held,*\n",
        "**held,**\n",
        "_held,_\n",
        "~~held,~~\n",
        "*a b,*\n",
        "***held,***\n",
        "**_held,_**\n",
        "*held;*\n",
        "*held.*\n",
        "~held,~\n",
    ] {
        let source: String = format!("One two, {written}four five.\n");
        let fragment: usize = fragment_at(source.as_str(), written);
        assert_eq!(joined(source.as_str(), &[fragment]), source, "{written}");
    }
}

/// A fragment holding two words is one the old wrap cut,
///  and one holding three is a whole clause the rule leaves alone.
#[test]
fn two_words_are_a_fragment_and_three_are_a_clause() {
    let two: &str = "Owns the record family, two words\nmanaged lock's words and the finder.\n";
    assert_eq!(
        joined(two, &[fragment_at(two, "two words\n")]),
        "Owns the record family, two words managed lock's words and the finder.\n"
    );
    let three: &str = "Owns the record family, three whole words\nmanaged lock's words.\n";
    assert_eq!(
        joined(three, &[fragment_at(three, "three whole words\n")]),
        three
    );
}

/// One trailing space is not a hard break,
///  so the fragment joins and the join takes that space with the ending.
#[test]
fn one_trailing_space_still_joins() {
    let source: &str = "Owns the record family, the \nmanaged lock's words.\n";
    assert_eq!(
        joined(source, &[fragment_at(source, "the \n")]),
        "Owns the record family, the managed lock's words.\n"
    );
}

/// One answer arrives per fragment,
///  and a CRLF ending loses both of its bytes.
#[test]
fn each_answer_belongs_to_its_fragment_and_crlf_is_removed_whole() {
    let source: &str =
        "One clause, the\r\nnext clause here\r\nand the rest, the\r\nlast clause.\r\n";
    let first: usize = fragment_at(source, "the\r");
    let second: usize = fragment_at(&source[first + 1..], "the\r") + first + 1;
    let context: MarkdownSource = parse(source);
    let paragraph: u32 = paragraph_holding(&context, first);
    let mut prose: ParagraphProse = ParagraphProse::new(&context, paragraph).expect("no cycle");
    let answers: Vec<Option<FragmentJoin>> = fragment_joins(
        &context,
        &mut prose,
        paragraph,
        source.len(),
        &[first, second],
    );
    assert_eq!(answers.len(), 2);
    let joined_first: &FragmentJoin = answers[0].as_ref().expect("the first fragment joins");
    assert_eq!(&source[joined_first.start..joined_first.end], "\r\n");
    assert_eq!(
        joined(source, &[first, second]),
        "One clause, the next clause here\r\nand the rest, the last clause.\r\n"
    );
}

/// A star,
///  an underscore or a bracket that closes nothing is not where the rule breaks,
///  so the fragment joins the line that continues its clause,
///  which is what a run of delimiter characters alone cannot tell.
#[test]
fn a_delimiter_that_closes_nothing_leaves_the_fragment_joinable() {
    for written in [
        "(*held,*)",
        "\"*held,*\"",
        "held,*",
        "held,__",
        "snake_case,_",
        "x*,*",
        "**held**,**",
    ] {
        let source: String = format!("One two, {written}\nfour five.\n");
        assert_eq!(
            joined(source.as_str(), &[fragment_at(source.as_str(), written)]),
            format!("One two, {written} four five.\n"),
            "{written}"
        );
    }
}
