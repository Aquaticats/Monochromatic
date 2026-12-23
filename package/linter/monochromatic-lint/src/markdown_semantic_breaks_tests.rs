//! What:
//!  Semantic break integration through actual Markdown/MDX parses.
//! Why:
//!  Lexically plausible insertions must also preserve inline delimiters,
//!  container prefixes and positions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Apply advertised edits once, reparse, and require no remaining semantic-break findings.
//! ```

/// Import production checking,
///  parsing and grouped edits.
use super::semantic_line_breaks;
use crate::diagnostic::{
    Diagnostic,
    Severity,
};
use crate::edits::{
    Fix,
    FixError,
    apply_fixes,
};
use crate::fix_loop::{
    FixStop,
    FixedSource,
    SourceChecker,
    fix_source,
};
use crate::markdown_source::{
    MarkdownSource,
    paragraph_placements,
};
use satteri_ast::mdast::MdastNodeType;

/// Run the rule through its actual native source model.
fn check(source: &str) -> Vec<Diagnostic> {
    let context: MarkdownSource =
        MarkdownSource::new(String::from("prose.md"), String::from(source), false)
            .expect("fixture");
    return semantic_line_breaks(&context, Severity::Error);
}

/// The rule as the fix loop's checker,
/// so a test counts the passes a run of it changes.
struct RuleChecker;

/// Reparse each submitted snapshot and answer the rule's findings on it.
impl SourceChecker for RuleChecker {
    fn check(
        &mut self,
        source: &str,
    ) -> Result<Vec<Diagnostic>, FixError> {
        let context: MarkdownSource =
            match MarkdownSource::new(String::from("prose.md"), String::from(source), false) {
                Ok(parsed) => parsed,
                Err(error) => {
                    return Err(FixError {
                        message: error.message,
                    });
                }
            };
        return Ok(semantic_line_breaks(&context, Severity::Error));
    }
}

/// Run the whole bounded fix loop over one source,
/// as one `--fix` run does.
fn fix_loop(source: &str) -> FixedSource {
    let mut checker: RuleChecker = RuleChecker;
    return fix_source(source, &mut checker).expect("fix");
}

/// Require one-pass convergence for the selected breaks,
/// joins and indentation corrections.
fn fixed(source: &str) -> String {
    let mut fixes: Vec<Fix> = Vec::<Fix>::new();
    for diagnostic in check(source) {
        fixes.push(diagnostic.fix.expect("fix"));
    }
    let output: String = apply_fixes(source, fixes.as_slice()).expect("apply").source;
    assert!(check(output.as_str()).is_empty(), "{output}");
    return output;
}

/// Breaks at inline tails land outside closing delimiters,
///  including nested wrappers.
#[test]
fn breaks_preserve_inline_delimiters_and_paragraph_tails() {
    assert_eq!(
        fixed("**First. Second.** Tail text here.\n"),
        "**First.\nSecond.**\nTail text here.\n"
    );
    assert_eq!(
        fixed("- **_Term._** Explanation continues.\n"),
        "- **_Term._**\n  Explanation continues.\n"
    );
    for source in [
        "**the end.**\n",
        "a lead and **the end.**\n",
        "- **Term.**\n  Explanation continues.\n",
    ] {
        assert!(check(source).is_empty(), "{source}");
    }
    for punctuation in [',', ';', ':', '?', '!'] {
        let source: String = format!("- **Term{punctuation}** rest here.\n");
        assert_eq!(check(source.as_str()).len(), 1);
    }
}

/// Each inline delimiter family and a nested quote/list keeps its own closing and continuation syntax.
#[test]
fn all_delimiter_families_and_nested_prefixes_are_preserved() {
    for source in [
        "~~Term.~~ More here.\n",
        "*Term.* More here.\n",
        "_Term._ More here.\n",
    ] {
        assert_eq!(check(source).len(), 1);
        let output: String = fixed(source);
        assert!(output.contains("\nMore here."), "{output}");
    }
    assert_eq!(
        fixed("- > first, second here.\n"),
        "- > first,\n  > second here.\n"
    );
}

/// Point diagnostics and inserted newlines preserve source units and the incumbent's newline choice.
#[test]
fn diagnostics_and_line_endings_use_original_source_positions() {
    let findings: Vec<Diagnostic> = check("one\ntwo\nthree\nfour, five\n");
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].labels[0].span.line, 4);
    assert_eq!(findings[0].labels[0].span.column, 6);
    assert_eq!(findings[0].labels[0].span.length, 0);
    let rendered: String = crate::diagnostic::render(&findings).expect("JSONL point output");
    let record: serde_json::Value =
        serde_json::from_str::<serde_json::Value>(rendered.trim_end()).expect("one JSONL record");
    assert_eq!(record["labels"][0]["span"]["length"], 0);
    assert_eq!(record["labels"][0]["span"]["line"], 4);
    assert_eq!(
        fixed("First. Second sentence here.\r\n"),
        "First.\r\nSecond sentence here.\r\n"
    );
    assert_eq!(
        fixed("\u{feff}🚀 First. Second here.\n"),
        "\u{feff}🚀 First.\nSecond here.\n"
    );
    assert_eq!(
        fixed("> first, second word.\n"),
        "> first,\n> second word.\n"
    );
    assert_eq!(
        fixed("Sentence.  `code` follows here.\n"),
        "Sentence.\n`code` follows here.\n"
    );
}

/// Non-prose content and ambiguous tokens do not acquire breaks.
#[test]
fn non_prose_and_existing_breaks_are_excluded() {
    for source in [
        "# Title, here\n",
        "use `a, b` here.\n",
        "see [a, b](/p,q) here.\n",
        "```js\nconst a = 1, b = 2;\n```\n",
        "this is e.g. important here.\n",
        "pi is 3.14 and 1,000 here.\n",
        "wait... here.\n",
        "Node.js checker.TupleType here.\n",
        "First.\r\nSecond here.\r\n",
        "| A, B |\n| --- |\n| C, D |\n",
    ] {
        assert!(check(source).is_empty(), "{source}");
    }
    let spaced: String = format!("First.{}\nSecond here.\n", " ".repeat(300));
    assert!(check(spaced.as_str()).is_empty());
}

/// Following prose must not become a heading,
///  nested list,
///  quote,
///  code fence or raw HTML block.
#[test]
fn inserted_breaks_cannot_change_block_structure() {
    for suffix in [
        "# h", "###### h", "- item", "+ item", "* item", "> quote", "1) item", "```js", "~~~",
        "<div>", "---",
    ] {
        let source: String = format!("Intro sentence. {suffix}\n");
        assert!(check(source.as_str()).is_empty(), "{source}");
    }
    assert_eq!(check("Intro sentence. #nothashheading here.\n").len(), 1);
    assert_eq!(
        fixed("one, two. three word.\n"),
        "one,\ntwo.\nthree word.\n"
    );
}

/// Each paragraph with the kinds of the containers around it and its words,
///  which is everything about where text sits that a line break must not change.
///  The extraction itself is shared with the whole-invocation property check.
fn placements(source: &str) -> Vec<(Vec<MdastNodeType>, Vec<String>)> {
    let context: MarkdownSource =
        MarkdownSource::new(String::from("prose.md"), String::from(source), false)
            .expect("fixture");
    return paragraph_placements(&context).expect("an acyclic parse");
}

/// A break inside a quotation re-emits every `>` marker of the line the paragraph opens on,
///  so the continuation line stays at the same quote depth in the raw text and not only
///  through the laziness CommonMark allows,
///  and the text stays in the containers it came from.
#[test]
fn a_break_in_a_quotation_keeps_the_marker_of_every_depth() {
    for (source, expected) in [
        ("> first, second here.\n", "> first,\n> second here.\n"),
        (
            "> > first, second here. And more\n> > text.\n",
            "> > first,\n> > second here.\n> > And more\n> > text.\n",
        ),
        (
            "- > first, second here.\n  > third, fourth here.\n",
            "- > first,\n  > second here.\n  > third,\n  > fourth here.\n",
        ),
        (
            "> - first, second here.\n> - third, fourth here.\n",
            "> - first,\n>   second here.\n> - third,\n>   fourth here.\n",
        ),
        (
            "1. > first, second here.\n",
            "1. > first,\n   > second here.\n",
        ),
        (
            ">>> foo, bar. Then rest\n> bar\n>>baz\n",
            ">>> foo,\n>>> bar.\n>>> Then rest\n> bar\n>>baz\n",
        ),
    ] {
        let output: String = fixed(source);
        assert_eq!(output, expected, "{source:?}");
        assert_eq!(
            placements(output.as_str()),
            placements(source),
            "{output:?}"
        );
    }
}

/// Only the lines the fix inserts carry the copied prefix:
///  those get the paragraph's own depth,
///  while this fixture's author-written lines keep the bytes they were written with,
///  because the fixture's tail holds three words and so carries no join.
///  The tail holds three words so the join of a fragment the old wrap cut does not also apply here.
#[test]
fn inserted_lines_take_the_paragraph_depth_and_existing_lines_keep_their_bytes() {
    let source: &str = "> > deep, words here now\nlazy, line here.\n";
    let output: String = fixed(source);
    assert_eq!(
        output,
        "> > deep,\n> > words here now\nlazy,\n> > line here.\n"
    );
    assert_eq!(
        placements(output.as_str()),
        placements(source),
        "{output:?}"
    );
}

/// The fix leaves the word an old wrap cut off on its own line and joins no authored line.
/// The word is the price of removing joins from the plain `--fix` rule.
#[test]
fn a_fragment_the_old_wrap_cut_stays_alone_and_no_line_is_joined() {
    assert_eq!(
        fixed("Owns the record family, the\nmanaged lock's words, the finder.\n"),
        "Owns the record family,\nthe\nmanaged lock's words,\nthe finder.\n"
    );
    assert_eq!(
        fixed("It naps. It\nwakes by the door.\n"),
        "It naps.\nIt\nwakes by the door.\n"
    );
}

/// A fragment inside a list item stays on its own line at the item's content column.
#[test]
fn a_fragment_in_a_list_item_stays_within_its_item() {
    assert_eq!(
        fixed("- first, the\n  managed words here.\n"),
        "- first,\n  the\n  managed words here.\n"
    );
}

/// A line the rule itself wants to end at a break-point character stays alone,
///  because joining it would only have the rule break it again.
#[test]
fn a_fragment_ending_at_a_break_point_stays_and_the_fix_settles() {
    let source: &str = "The counts were\n4,\n5,\nheld,\nfor the pass.\n";
    assert_eq!(fixed(source), source);
    let broken: &str = "The counts were the words, 4,\n5,\nheld,\nfor the pass.\n";
    let output: String = fixed(broken);
    assert_eq!(
        output,
        "The counts were the words,\n4,\n5,\nheld,\nfor the pass.\n"
    );
    assert!(check(output.as_str()).is_empty(), "{output}");
}

/// A break-point character inside a closing emphasis delimiter is the same ending:
///  the rule wants the line to end after the delimiter,
///  so a joined fragment is broken again on the next pass.
#[test]
fn a_fragment_ending_inside_closing_emphasis_stays_and_the_fix_settles() {
    for (source, expected) in [
        (
            "One two, *held,*\nfour five.\n",
            "One two,\n*held,*\nfour five.\n",
        ),
        (
            "One two, **held,**\nfour five.\n",
            "One two,\n**held,**\nfour five.\n",
        ),
        (
            "One two, ~~held,~~\nfour five.\n",
            "One two,\n~~held,~~\nfour five.\n",
        ),
        (
            "One two, *a b,*\nfour five.\n",
            "One two,\n*a b,*\nfour five.\n",
        ),
        (
            "One two, ***held,***\nfour five.\n",
            "One two,\n***held,***\nfour five.\n",
        ),
        (
            "One two, **_held,_**\nfour five.\n",
            "One two,\n**_held,_**\nfour five.\n",
        ),
        (
            "One two, *held;*\nfour five.\n",
            "One two,\n*held;*\nfour five.\n",
        ),
        (
            "One two, *held.*\nfour five.\n",
            "One two,\n*held.*\nfour five.\n",
        ),
        (
            "One two, ~held,~\nfour five.\n",
            "One two,\n~held,~\nfour five.\n",
        ),
    ] {
        // `fixed` applies exactly one pass and then requires no finding to be left.
        assert_eq!(fixed(source), expected, "{source:?}");
    }
}

/// A star,
///  an underscore or a bracket that closes nothing is not a delimiter the rule breaks past,
///  so the run settles in one pass without joining the line that follows.
///  only the parsed tree tells that star from one that closes an emphasis.
#[test]
fn a_delimiter_that_closes_nothing_settles_in_one_pass_without_a_join() {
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
            fixed(source.as_str()),
            format!("One two,\n{written}\nfour five.\n"),
            "{written}"
        );
        let result: FixedSource = fix_loop(source.as_str());
        assert_eq!(result.changed_passes, 1, "{written}");
        assert_eq!(result.stop, FixStop::Unchanged, "{written}");
        assert!(result.diagnostics.is_empty(), "{written}");
    }
}

/// Two breaks on one line leave each fragment on its own line,
///  and the pass settles in one run.
#[test]
fn two_breaks_sharing_a_line_settle_in_one_pass() {
    for (source, expected) in [
        (
            "clause one, x, y\nnext line here.\n",
            "clause one,\nx,\ny\nnext line here.\n",
        ),
        (
            "clause one, x, y, z w\nnext line here.\n",
            "clause one,\nx,\ny,\nz w\nnext line here.\n",
        ),
    ] {
        assert_eq!(fixed(source), expected, "{source:?}");
    }
}

/// What:
///  The passes one `--fix` run changes on inputs that hold a break inside emphasis and two breaks on one line.
/// Why:
///  A fix the next pass would undo costs a second pass,
///  and a paragraph of fifteen such lines spends the loop's whole budget and leaves a finding after the first run;
///  counting changed passes is what shows one pass settles.
#[test]
fn both_shapes_change_one_pass_and_no_more() {
    // The emphasis-closed fragment, the two breaks on one line, each alone and both in one document.
    for source in [
        "One two, *held,*\nfour five.\n",
        "clause one, x, y\nnext line here.\n",
        "One two, *held,*\nfour five.\n\nclause one, x, y\nnext line here.\n",
        "One two, **held,**\nfour five.\n\nclause one, x, y, z w\nnext line here.\n",
    ] {
        let result: FixedSource = fix_loop(source);
        assert_eq!(result.changed_passes, 1, "{source:?}");
        assert_eq!(result.stop, FixStop::Unchanged, "{source:?}");
        assert!(result.diagnostics.is_empty(), "{source:?}");
    }
    // Fifteen lines that each end inside emphasis: before this control, the loop spent its ten passes.
    let chain: String = format!(
        "One two, *a,*\n{}",
        [
            "*b,*", "*c,*", "*d,*", "*e,*", "*f,*", "*g,*", "*h,*", "*i,*", "*j,*", "*k,*", "*l,*",
            "*m,*", "*n,*", "*o,*"
        ]
        .map(|line| return format!("{line}\n"))
        .concat()
    );
    let result: FixedSource = fix_loop(chain.as_str());
    assert_eq!(result.changed_passes, 1, "{chain:?}");
    assert_eq!(result.stop, FixStop::Unchanged, "{chain:?}");
    assert!(result.diagnostics.is_empty(), "{chain:?}");
}

/// Standalone prose keeps the leading whitespace of its authored lines,
///  while a newly inserted line begins at the left margin.
#[test]
fn top_level_prose_keeps_authored_indentation_and_new_lines_start_at_the_margin() {
    let source: &str = "Owns the record family, the managed lock's words and the finder of\n the pass, and the recipe too.\n";
    assert_eq!(
        fixed(source),
        "Owns the record family,\nthe managed lock's words and the finder of\n the pass,\nand the recipe too.\n"
    );
}

/// A following line that carries a quote marker is a token a whitespace-only fix may not delete,
///  so the marker and the line stand as they are.
#[test]
fn a_quoted_line_keeps_its_marker_and_its_line() {
    assert_eq!(
        fixed("> first, the\n> managed words here.\n"),
        "> first,\n> the\n> managed words here.\n"
    );
}

/// A fragment that would join a fenced block's opening line stays where it is,
///  because the fence marker is not whitespace.
#[test]
fn a_fence_beside_a_fragment_keeps_its_bytes() {
    let source: &str = "Owns the record family, the\n```js\nconst a = 1;\n```\n";
    let output: String = fixed(source);
    assert_eq!(
        output,
        "Owns the record family,\nthe\n```js\nconst a = 1;\n```\n"
    );
    assert!(output.contains("```js\nconst a = 1;\n```"), "{output}");
}

/// A break inside a partially marked lazy line takes the paragraph's full depth,
///  while the author's own shorter line keeps the bytes it was written with.
#[test]
fn a_partially_marked_lazy_line_gets_the_paragraph_depth_on_the_inserted_line() {
    let source: &str = "> > opening words\n> continued, further words.\n";
    let output: String = fixed(source);
    assert_eq!(
        output,
        "> > opening words\n> continued,\n> > further words.\n"
    );
    assert_eq!(
        placements(output.as_str()),
        placements(source),
        "{output:?}"
    );
}

/// A list item's continuation line keeps its item by starting at the item's content column,
///  because writing a list marker there again would open a new block instead of continuing this one:
///  a paragraph's containers offer only list markers and quote markers,
///  and the quote markers are the family that has to be written again.
#[test]
fn a_list_continuation_line_keeps_its_item_by_indentation() {
    for (source, expected) in [
        ("- first, second here.\n", "- first,\n  second here.\n"),
        ("* first, second here.\n", "* first,\n  second here.\n"),
        ("+ first, second here.\n", "+ first,\n  second here.\n"),
        ("1. first, second here.\n", "1. first,\n   second here.\n"),
        (
            "10. first, second here.\n",
            "10. first,\n    second here.\n",
        ),
        (
            "- [ ] first, second here.\n",
            // The task marker sits before the paragraph, so the blank run aligns to the paragraph's own column.
            "- [ ] first,\n      second here.\n",
        ),
        (
            "- - first, second here.\n",
            "- - first,\n    second here.\n",
        ),
        (
            "-\n  first, second here.\n",
            "-\n  first,\n  second here.\n",
        ),
    ] {
        let output: String = fixed(source);
        assert_eq!(output, expected, "{source:?}");
        assert_eq!(
            placements(output.as_str()),
            placements(source),
            "{output:?}"
        );
    }
}

/// A break replaces the space it breaks at,
///  so a continuation line is the block's prefix and nothing more.
#[test]
fn a_break_replaces_the_space_and_leaves_no_stray_indent() {
    assert_eq!(fixed("It naps. It wakes."), "It naps.\nIt wakes.");
    assert_eq!(
        fixed("> She said the cat naps. It wakes.\n"),
        "> She said the cat naps.\n> It wakes.\n"
    );
    assert_eq!(
        fixed("- The cat naps. It wakes.\n- Another, with a clause."),
        "- The cat naps.\n  It wakes.\n- Another,\n  with a clause."
    );
    assert_eq!(
        fixed("1. The cat naps. It wakes.\n"),
        "1. The cat naps.\n   It wakes.\n"
    );
    // A break at the end of a line has no space to replace and nothing else is removed.
    assert_eq!(
        fixed("Left,\nright, word here.\n"),
        "Left,\nright,\nword here.\n"
    );
    // Consume the whole separator when breaking ordinary prose.
    assert_eq!(fixed("Sentence.   Next here.\n"), "Sentence.\nNext here.\n");
    // A horizontal tab in this separator also has no structural role.
    assert_eq!(fixed("Sentence.\tNext here.\n"), "Sentence.\nNext here.\n");
}

/// Leave the nesting of existing quote and list continuations alone,
///  and leave a root line's own leading space as the author wrote it.
#[test]
fn existing_container_and_root_indents_survive_prose_breaks() {
    for settled in [
        "> Personalitywise,\n>  she was clingy.\n",
        "- A list item,\n   with a comma.\n",
    ] {
        assert!(check(settled).is_empty(), "{settled}");
        assert_eq!(fixed(settled), settled);
    }
    assert_eq!(
        fixed("Old shape,\n with the stray space. And more."),
        "Old shape,\n with the stray space.\nAnd more."
    );
}

/// Ordinary tagged prose preserves authored leading whitespace and still breaks after break points.
/// The fixed helper checks that the output needs no second pass.
#[test]
fn top_level_prose_keeps_leading_whitespace_and_breaks_at_prose_points() {
    // The tag is part of the same root paragraph as its instructions.
    assert_eq!(
        fixed("TAG:\n First clause,\nsecond clause.   Third clause,\n  then the last.\n"),
        "TAG:\n First clause,\nsecond clause.\nThird clause,\n  then the last.\n"
    );
    // Preserve the BOM and CRLF on both existing and inserted breaks.
    assert_eq!(
        fixed("\u{feff}  Intro,\r\n   déjà vu. Next.\r\n"),
        "\u{feff}  Intro,\r\n   déjà vu.\r\nNext.\r\n"
    );
    // Existing wraps keep their indentation when no break is called for.
    assert_eq!(
        fixed("  First line\n second line\n   third line.\n"),
        "  First line\n second line\n   third line.\n"
    );
    // Blank lines and the spaces that signal a hard break belong to the source.
    assert_eq!(
        fixed("Intro  \n body\n\n  Tail.\n"),
        "Intro  \n body\n\n  Tail.\n"
    );
}

/// A left shift cannot turn protected content into a new block or rewrite a literal.
#[test]
fn top_level_prose_protects_structural_and_literal_indentation() {
    // Reparse controls include indented markers inside a paragraph that would interrupt it at column zero.
    for source in [
        "    An indented code block, with prose.\n",
        "~~~txt\n  Text, in the fence.\n~~~\n",
        "> A quotation,\n>   continued.\n",
        "- An item,\n  - nested,\n    continued.\n",
        "Lead text\n    # literal title\n",
        "Lead text\n    - literal marker\n",
        "In `one\n  two` there is literal spacing.\n",
        "x `a\n  b` y `c\n  d` z\n",
        "<pre>\n  literal spacing\n</pre>\n",
    ] {
        // Each input must survive exactly, including the bytes inside code.
        assert_eq!(fixed(source), source, "{source:?}");
    }
}

/// A left shift keeps syntax that could otherwise introduce new Markdown structure in place.
#[test]
fn aligning_prose_cannot_introduce_footnotes_or_table_delimiters() {
    // A note definition can interrupt a paragraph when moved out of its four-space margin.
    for text in [
        "Intro\n    [^sample]: inner\n",
        "Alpha | Beta\n    --- | ---\nOne | Two\n",
        "Alpha | Beta\n    :---|---:\nOne | Two\n",
        "Lead <code>text\n  literal</code> tail.\n",
        "Lead [the\n  label](path\n  \"title\") end.\n",
    ] {
        // No indentation change may turn literal text into a new block or touch a protected span.
        let result: FixedSource = fix_loop(text);
        assert!(
            result.source.contains("\n    [^sample]") || !text.contains("[^sample]"),
            "{:?}",
            result.source
        );
        if !text.contains("[^sample]") {
            assert_eq!(result.source, text, "{text:?}");
        }
        assert_eq!(placements(&result.source), placements(text), "{text:?}");
        assert_eq!(result.stop, FixStop::Unchanged);
    }
}

/// A separator wide enough to hide a block must not expose it when the new line moves to the margin.
#[test]
fn new_prose_wraps_cannot_expose_footnotes_or_table_delimiters() {
    // Check the first wrap separately from a legitimate break after the definition-like colon.
    for source in [
        "A trailing line,    [^foot]: test.\n",
        "Alpha | Beta,    --- | ---\n",
        "Alpha | Beta,    :---|---:\n",
    ] {
        let result: FixedSource = fix_loop(source);
        assert!(!result.source.contains(",\n"), "{:?}", result.source);
        assert_eq!(placements(&result.source), placements(source), "{source:?}");
        assert_eq!(result.stop, FixStop::Unchanged);
    }
    // A reference without a definition colon can start a new line.
    assert_eq!(
        fixed("Ordinary,    [^note] follows.\n"),
        "Ordinary,\n[^note] follows.\n"
    );
}

/// Aligning a paragraph must not expose a footnote whose label contains escaped brackets.
#[test]
fn escaped_footnote_labels_keep_their_margin_on_old_and_new_lines() {
    for label in [r"a\]b", r"a\[b", r"a\\", r"a\\\]b", r"a\[\]b"] {
        // The four spaces hide a definition on an existing line.
        let existing: String = format!("Intro\n    [^{label}]: inner\n");
        assert_eq!(fixed(&existing), format!("Intro\n    [^{label}]:\ninner\n"));
        // A new wrap before the label would have the same effect.
        let inserted: String = format!("Intro,    [^{label}]: inner\n");
        assert_eq!(fixed(&inserted), format!("Intro,    [^{label}]:\ninner\n"));
    }
    // Ordinary footnote references remain ordinary text and keep their margin.
    assert_eq!(
        fixed("Intro,\n    [^a\\]b] reference\n"),
        "Intro,\n    [^a\\]b] reference\n"
    );
}

/// An indented document opener is prose even when it resembles a metadata fence,
///  and the fix leaves its indentation as written.
#[test]
fn initial_toml_delimiter_cannot_move_to_the_margin() {
    for text in [
        " +++\nkey = 1\n+++\n",
        "\u{feff}  +++\r\nkey = 1\r\n+++\r\n",
    ] {
        assert_eq!(fixed(text), text);
    }
    assert_eq!(fixed(" +++ text\n"), " +++ text\n");
}

/// What:
/// Run alignment through the actual MDX parser and editor.
/// Why:
/// An import or export at the start of an MDX block can turn prose into JavaScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function alignMdx(source: string): string;
/// ```
fn align_mdx(source: &str) -> String {
    let context: MarkdownSource =
        MarkdownSource::new(String::from("prose.mdx"), String::from(source), true).expect("MDX");
    let mut fixes: Vec<Fix> = Vec::new();
    for finding in semantic_line_breaks(&context, Severity::Error) {
        fixes.push(finding.fix.expect("whitespace fix"));
    }
    return apply_fixes(source, &fixes).expect("MDX edits").source;
}

/// Module keywords at a block start keep their indentation in MDX,
///  and ordinary words starting with the same letters keep their authored indentation too.
#[test]
fn mdx_module_keywords_do_not_turn_prose_into_code() {
    for source in [
        " export of data stays disabled.\n",
        "  import of data stays disabled.\n",
        "Paragraph.\n\n export your work.\n",
        "\u{feff} export\tthis report.\r\n",
        " import\tthis report.\n",
        " export\nmore data.\n",
    ] {
        assert_eq!(align_mdx(source), source, "{source:?}");
    }
    let paragraph: &str = " export of data stays disabled.\n";
    assert_eq!(fixed(paragraph), paragraph);
    for word in ["imported", "exporter"] {
        let source: String = format!("  {word} text.\n");
        assert_eq!(align_mdx(&source), source);
    }
    assert_eq!(
        align_mdx("export const count = 1\n\n  Text.\n"),
        "export const count = 1\n\n  Text.\n"
    );
}

/// Authored indentation stays as written while a new break starts a line at the plain margin.
#[test]
fn aligned_paragraphs_keep_authored_indentation_and_soft_wrapped_emphasis() {
    assert_eq!(
        fixed(" First, the\n   next example.\n"),
        " First,\nthe\n   next example.\n"
    );
    assert_eq!(
        fixed("Lead **whole\n  words** here.\n"),
        "Lead **whole\n  words** here.\n"
    );
    assert_eq!(
        fixed("  This paragraph\r continues\r"),
        "  This paragraph\r continues\r"
    );
}

/// A paragraph that is one tag has no prose to break,
///  whichever grammar failed to claim it as HTML.
#[test]
fn a_tag_like_paragraph_stays_unbroken() {
    for source in [
        "<PhotoScroll photos={[ '${path}/photos/sill.webp',]} />  \n",
        "<PhotoScroll photos={[\n    '${path}/photos/sill.webp', '${path}/photos/nap.webp',\n]} />\n",
        "\u{feff}<Tag a={[ 'x', 'y' ]} />\n",
    ] {
        assert!(check(source).is_empty(), "{source}");
        assert_eq!(fixed(source), source);
    }
    // Prose beside a tag is still prose.
    assert_eq!(check("See <b>this, here</b> now.\n").len(), 1);
    // A paragraph that only opens or only closes like a tag is prose.
    assert_eq!(check("<b>bold</b> then, more words here.\n").len(), 1);
    assert_eq!(check("Words first, then <b>tag</b>\n").len(), 1);
}
