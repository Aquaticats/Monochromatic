//! What:
//!     Large and hostile Markdown inputs for the passage extractor.
//! Why:
//!     The scanner reads text of any length,
//!     so it must finish on a large document and keep its stack and memory bounded on malformed blocks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // hostile-markdown.test.ts
//! ```

use monochromatic_empty_home as _;

/// Import the public passage extractor.
/// What:
///     `passages_of_markdown` turns one Markdown text into its passages.
/// Why:
///     The large and hostile cases call the same extraction the command calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { passagesOfMarkdown } from '../src/passages.ts';
/// ```
use monochromatic_duplicate_prose::passages_of_markdown;

/// What:
///     How many paragraphs the large document holds.
/// Why:
///     Enough paragraphs to cross buffer growth and show a leak or quadratic scan,
///     while still quick in every test run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LARGE_PARAGRAPH_COUNT = 2_000;
/// ```
const LARGE_PARAGRAPH_COUNT: usize = 2_000;

/// What:
///     How many words each generated paragraph holds.
/// Why:
///     It exceeds the named minimum so every paragraph becomes a passage and the count can be checked exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LARGE_WORDS_PER_PARAGRAPH = MINIMUM_PASSAGE_WORDS + 4;
/// ```
const LARGE_WORDS_PER_PARAGRAPH: usize = monochromatic_duplicate_prose::MINIMUM_PASSAGE_WORDS + 4;

/// What:
///     How many nested list items the deep-list case builds.
/// Why:
///     A deep nested chain must not recurse or lose the innermost item's own passage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEEP_LIST_DEPTH = 64;
/// ```
const DEEP_LIST_DEPTH: usize = 64;

/// What:
///     Builds a document with the requested number of long paragraphs separated by CRLF blank lines.
/// Why:
///     The large case exercises many blocks and both line endings without a giant hand-written fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function largeDocument(paragraphs: number): string { ... }
/// ```
fn large_document(paragraphs: usize) -> String {
    // Each paragraph uses the same numbered words, so every paragraph is over the minimum.
    let paragraph: String = (0..LARGE_WORDS_PER_PARAGRAPH)
        .map(|index| return format!("word{index}"))
        .collect::<Vec<String>>()
        .join(" ");
    // An HTML comment sits between paragraphs to exercise the skip rule on alternating items.
    let comment: String = format!(
        "<!-- {} -->\r\n\r\n",
        (0..LARGE_WORDS_PER_PARAGRAPH)
            .map(|index| return format!("hidden{index}"))
            .collect::<Vec<String>>()
            .join(" ")
    );
    let mut text: String = String::new();
    for index in 0..paragraphs {
        text.push_str(paragraph.as_str());
        text.push_str("\r\n\r\n");
        // Every other paragraph follows a comment that must not become a passage.
        if index % 2 == 0 {
            text.push_str(comment.as_str());
        }
    }
    return text;
}

/// What:
///     Checks that a large mixed-line-ending document yields exactly one passage per long paragraph.
/// Why:
///     A wrong skip rule or a quadratic accumulator either changes the count or takes too long here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a large document keeps every long paragraph and skips comments', () => {
///   expect(passagesOfMarkdown(largeDocument(LARGE_PARAGRAPH_COUNT))).toHaveLength(LARGE_PARAGRAPH_COUNT);
/// });
/// ```
#[test]
fn a_large_document_keeps_every_long_paragraph_and_skips_comments() {
    let text: String = large_document(LARGE_PARAGRAPH_COUNT);
    let passages = passages_of_markdown(text.as_str());
    assert_eq!(passages.len(), LARGE_PARAGRAPH_COUNT);
}

/// What:
///     Checks that an unclosed HTML comment and an unclosed code fence do not panic or produce passages.
/// Why:
///     A truncated file can end in the middle of a block;
///     the parser must still terminate cleanly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('unclosed blocks terminate without passages', () => { ... });
/// ```
#[test]
fn unclosed_blocks_terminate_without_passages() {
    let words: String = (0..LARGE_WORDS_PER_PARAGRAPH)
        .map(|index| return format!("word{index}"))
        .collect::<Vec<String>>()
        .join(" ");
    let unclosed_comment: String = format!("<!-- {words}\n");
    assert!(passages_of_markdown(unclosed_comment.as_str()).is_empty());
    let unclosed_fence: String = format!("```text\n{words}\n");
    assert!(passages_of_markdown(unclosed_fence.as_str()).is_empty());
}

/// What:
///     Checks that a deeply nested list keeps one passage for every item and does not overflow the stack.
/// Why:
///     Nested list items are their own passages,
///     and a deep chain is hostile input for recursive walks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a deep list gives every item its own passage', () => { ... });
/// ```
#[test]
fn a_deep_list_gives_every_item_its_own_passage() {
    let mut source: String = String::new();
    for depth in 0..DEEP_LIST_DEPTH {
        // Two spaces per depth indent the item as a child of the previous item.
        let indent: String = " ".repeat(depth * 2);
        let words: String = (0..LARGE_WORDS_PER_PARAGRAPH)
            .map(|index| return format!("deep{depth}word{index}"))
            .collect::<Vec<String>>()
            .join(" ");
        source.push_str(indent.as_str());
        source.push_str("- ");
        source.push_str(words.as_str());
        source.push('\n');
    }
    let passages = passages_of_markdown(source.as_str());
    assert_eq!(passages.len(), DEEP_LIST_DEPTH);
    assert!(passages[0].text.starts_with(&format!("deep{}word", 0)));
    assert!(
        passages[DEEP_LIST_DEPTH - 1]
            .text
            .starts_with(&format!("deep{}word", DEEP_LIST_DEPTH - 1))
    );
}
