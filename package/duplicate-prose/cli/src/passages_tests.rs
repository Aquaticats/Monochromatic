//! What:
//!     Unit controls for extracting passages from Markdown text.
//! Why:
//!     They name each Markdown block kind and source edge case without Git or a fixture folder,
//!     so a wrong skip rule or line number fails on the smallest input that shows it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // passages.test.ts
//! ```

/// Import the extraction code and its named minimum from the parent module.
/// What:
///     `super::*` brings `passages_of_markdown`,
/// `Passage` and `MINIMUM_PASSAGE_WORDS` into the test module.
/// Why:
///     These tests call the same function the command calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { passagesOfMarkdown, type Passage, MINIMUM_PASSAGE_WORDS } from './passages.ts';
/// ```
use super::*;

/// What:
///     Builds enough distinct words for one passage.
/// Why:
///     Tests must not guess a magic word count;
///     the named minimum decides how many words are enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function enoughWords(label: string): string {
///   return Array.from({ length: MINIMUM_PASSAGE_WORDS }, (_, index) => `${label}${index}`).join(' ');
/// }
/// ```
fn enough_words(label: &str) -> String {
    // `format!` gives each word a unique suffix so a word count cannot merge two equal words by mistake.
    return (0..MINIMUM_PASSAGE_WORDS)
        .map(|index| return format!("{label}{index}"))
        .collect::<Vec<String>>()
        .join(" ");
}

/// What:
///     Builds a fixed count of numbered words.
/// Why:
///     A line-range test splits the minimum word count into two source lines without naming either count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordsFrom(start: number, count: number): string {
///   return Array.from({ length: count }, (_, index) => `word${start + index}`).join(' ');
/// }
/// ```
fn words_from(
    start: usize,
    count: usize,
) -> String {
    // `start + index` numbers every word once across the whole line split.
    return (start..start + count)
        .map(|index| return format!("word{index}"))
        .collect::<Vec<String>>()
        .join(" ");
}

/// What:
///     Checks that a heading of enough words is not a passage.
/// Why:
///     A heading names a section rather than making a claim to compare,
///     even when it holds enough words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('headings are not passages', () => { expect(passagesOfMarkdown(`# ${enoughWords('title')}\n`)).toEqual([]); });
/// ```
#[test]
fn headings_are_not_passages() {
    // The heading starts with one `#` marker and holds enough words to pass the minimum if it were prose.
    let source: String = format!("# {}\n", enough_words("heading"));
    assert!(passages_of_markdown(source.as_str()).is_empty());
}

/// What:
///     Checks that a fenced code block is not a passage.
/// Why:
///     Code lines can hold enough words but are not prose this tool should compare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('fenced code is not a passage', () => { expect(passagesOfMarkdown('```text\n...\n```\n')).toEqual([]); });
/// ```
#[test]
fn fenced_code_is_not_a_passage() {
    // Fences around a long line make a fenced code block.
    let source: String = format!("```text\n{}\n```\n", enough_words("code"));
    assert!(passages_of_markdown(source.as_str()).is_empty());
}

/// What:
///     Checks that an indented code block is not a passage.
/// Why:
///     An indented code block has no fence and must still be skipped by its block tag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('indented code is not a passage', () => { expect(passagesOfMarkdown('    ...\n')).toEqual([]); });
/// ```
#[test]
fn indented_code_is_not_a_passage() {
    // Four leading spaces make the line an indented code block.
    let source: String = format!("    {}\n", enough_words("indented"));
    assert!(passages_of_markdown(source.as_str()).is_empty());
}

/// What:
///     Checks that HTML comments are not passages,
///     both as blocks and inside prose.
/// Why:
///     Comments often hold draft notes or generated annotations that should never be compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('HTML comments are not passages', () => {
///   expect(passagesOfMarkdown(`<!-- ${enoughWords('hidden')} -->\n`)).toEqual([]);
/// });
/// ```
#[test]
fn html_comments_are_not_passages() {
    // A whole-block comment is an HTML block, which the parser tags as ignored.
    let block_comment: String = format!("<!-- {} -->\n", enough_words("hidden"));
    assert!(passages_of_markdown(block_comment.as_str()).is_empty());
    // An inline comment inside a paragraph must not add its words to the paragraph's text.
    let paragraph: String = format!(
        "{} <!-- {} -->\n",
        enough_words("visible"),
        enough_words("hidden_inline")
    );
    let found: Vec<Passage> = passages_of_markdown(paragraph.as_str());
    assert_eq!(found.len(), 1);
    assert!(found[0].text.contains("visible"));
    assert!(!found[0].text.contains("hidden_inline"));
}

/// What:
///     Checks that front matter is not a passage.
/// Why:
///     YAML front matter lines can hold enough words and must be consumed as metadata.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('front matter is not a passage', () => { expect(passagesOfMarkdown('---\ntitle: ...\n---\n')).toEqual([]); });
/// ```
#[test]
fn front_matter_is_not_a_passage() {
    // Three dashes before and after a YAML line make a front matter metadata block.
    let source: String = format!("---\ntitle: {}\n---\n", enough_words("frontmatter"));
    assert!(passages_of_markdown(source.as_str()).is_empty());
}

/// What:
///     Checks that a link definition is not a passage.
/// Why:
///     A link definition's title may hold enough words but it defines a link destination instead of prose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('link definitions are not passages', () => {
///   expect(passagesOfMarkdown(`[ref]: https://example.com "${enoughWords('title')}"\n`)).toEqual([]);
/// });
/// ```
#[test]
fn link_definitions_are_not_passages() {
    // A reference link definition with a long quoted title must produce no paragraph event.
    let source: String = format!(
        "[reference]: https://example.com \"{}\"\n",
        enough_words("linktitle")
    );
    assert!(passages_of_markdown(source.as_str()).is_empty());
}

/// What:
///     Checks that a paragraph is one passage with its line range and joined text.
/// Why:
///     This is the core output the command prints for ordinary prose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a paragraph is one passage with its line range', () => { ... });
/// ```
#[test]
fn a_paragraph_is_one_passage_with_its_line_range() {
    // Splitting the minimum word count in half puts the same passage on two source lines.
    let first_half: usize = MINIMUM_PASSAGE_WORDS / 2;
    let first_line: String = words_from(0, first_half);
    let second_line: String = words_from(first_half, MINIMUM_PASSAGE_WORDS - first_half);
    // The heading is on line 1, the blank line is line 2, and the paragraph starts on line 3.
    let source: String = format!("# Section\n\n{first_line}\n{second_line}\n");
    let found: Vec<Passage> = passages_of_markdown(source.as_str());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].start_line, 3);
    assert_eq!(found[0].end_line, 4);
    assert_eq!(found[0].text, format!("{first_line} {second_line}"));
}

/// What:
///     Checks that a list item is a passage and a nested item is its own passage.
/// Why:
///     Nested lists are common in Markdown and each item carries its own prose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('list items and nested items are separate passages', () => { ... });
/// ```
#[test]
fn list_items_and_nested_items_are_separate_passages() {
    let parent: String = enough_words("parent");
    let child: String = enough_words("child");
    let after: String = enough_words("after");
    // The parent item is line 1, the nested item line 2, and the paragraph after a blank line is line 4.
    let source: String = format!("- {parent}\n  - {child}\n\n{after}\n");
    let found: Vec<Passage> = passages_of_markdown(source.as_str());
    assert_eq!(found.len(), 3);
    assert_eq!(found[0].text, parent);
    assert_eq!(found[0].start_line, 1);
    assert_eq!(found[0].end_line, 1);
    assert_eq!(found[1].text, child);
    assert_eq!(found[1].start_line, 2);
    assert_eq!(found[1].end_line, 2);
    assert_eq!(found[2].text, after);
    assert_eq!(found[2].start_line, 4);
}

/// What:
///     Checks that passages below the minimum word count are dropped and one at the minimum is kept.
/// Why:
///     The threshold is one named setting and both sides of it must be exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('short passages are dropped at the named minimum', () => { ... });
/// ```
#[test]
fn short_passages_are_dropped_at_the_named_minimum() {
    let short: String = words_from(0, MINIMUM_PASSAGE_WORDS - 1);
    let exact: String = enough_words("exact");
    let source: String = format!("{short}\n\n{exact}\n");
    let found: Vec<Passage> = passages_of_markdown(source.as_str());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].text, exact);
}

/// What:
///     Checks that non-ASCII text is kept and line breaks become single spaces.
/// Why:
///     This repository writes non-English words and wraps every clause onto its own line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('non-ASCII text is kept with single spaces between lines', () => { ... });
/// ```
#[test]
fn non_ascii_text_is_kept_and_line_breaks_join_with_single_spaces() {
    let mut pieces: Vec<String> = vec![
        "naïve".to_string(),
        "café".to_string(),
        "東京".to_string(),
        "اشتیاق".to_string(),
        "🙂".to_string(),
    ];
    while pieces.len() < MINIMUM_PASSAGE_WORDS {
        pieces.push(format!("filler{}", pieces.len()));
    }
    let expected: String = pieces.join(" ");
    // Tabs and double spaces around newlines must collapse to one space.
    let source: String = format!("{expected}\n").replace(' ', "  \n\t");
    let found: Vec<Passage> = passages_of_markdown(source.as_str());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].text, expected);
}

/// What:
///     Checks that a file without a final line break still ends its last passage.
/// Why:
///     A final line break is not guaranteed in fixtures or hand-written files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a file without a final line break still has its last passage', () => { ... });
/// ```
#[test]
fn a_file_without_a_final_line_break_still_ends_its_last_passage() {
    let text: String = enough_words("ending");
    // No trailing newline is appended after the paragraph.
    let found: Vec<Passage> = passages_of_markdown(text.as_str());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].end_line, 1);
    assert_eq!(found[0].text, text);
}

/// What:
///     Checks that an empty file has no passages.
/// Why:
///     The parser must produce no passages for zero bytes rather than an error or an empty record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an empty file has no passages', () => { expect(passagesOfMarkdown('')).toEqual([]); });
/// ```
#[test]
fn an_empty_file_has_no_passages() {
    assert!(passages_of_markdown("").is_empty());
}

/// What:
///     Checks that CRLF lines get line numbers like LF lines.
/// Why:
///     Git checkouts on other systems may keep CRLF line endings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('CRLF line endings keep line numbers', () => { ... });
/// ```
#[test]
fn crlf_line_endings_keep_line_numbers() {
    let text: String = enough_words("crlf");
    let source: String = format!("# Heading\r\n\r\n{text}\r\n");
    let found: Vec<Passage> = passages_of_markdown(source.as_str());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].start_line, 3);
    assert_eq!(found[0].end_line, 3);
    assert_eq!(found[0].text, text);
}
