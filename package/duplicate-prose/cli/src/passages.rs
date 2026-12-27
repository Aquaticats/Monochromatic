//! What:
//!     Turns one Markdown document into the passages the duplicate-prose tool compares:
//!     one paragraph or one list item at a time,
//!     with every line break joined by a single space.
//! Why:
//!     The same extraction feeds the printed passage list now and the comparison steps later,
//!     so both read the same text and line numbers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // passagesOfMarkdown(source: string): Passage[]
//! ```

/// Import the step that takes mail addresses out of a text.
/// What:
///     `without_addresses` puts a stand-in where each address stood.
/// Why:
///     Every later step takes its text from here,
///     so no address reaches Voyage or the report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { withoutAddresses } from './addresses.ts';
/// ```
use crate::addresses::without_addresses;
/// Import the type for a stretch of the source.
/// What:
///     `Range` belongs to Rust's standard library and holds where something starts and where it ends,
///     the end not included.
///     `1..4` in Rust makes one.
/// Why:
///     The Markdown parser hands out such a range with every event,
///     and a passage takes its first and last line from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import.
/// const range = { start: 1, end: 4 };
/// ```
use std::ops::Range;

/// Import the event stream and parser options of the Markdown parser the repository linter uses.
/// What:
///     `satteri-pulldown-cmark` is a fork of pulldown-cmark with byte ranges and MDX support;
///     `Event`,
/// `Parser`,
/// `Options` and `Tag` are its event stream and feature flags.
///     Its sibling is the arena API,
/// which keeps every node in memory for tree walks;
///     events need no tree and release each piece after it is read.
/// Why:
///     The parser reports source byte ranges and the block structure,
///     so passage line numbers and the skip rules for headings,
/// code and HTML come from the parser itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Event, Options, Parser, Tag } from 'satteri-pulldown-cmark';
/// ```
use satteri_pulldown_cmark::{
    Event,
    Options,
    Parser,
    Tag,
};

/// What:
///     The smallest number of words a passage must hold to be listed.
///     `usize` is the pointer-sized unsigned integer,
///     the sibling of `u32` and `u64`,
///     and it matches the length type of strings and slices.
/// Why:
///     The owner set it on 2026-12-26:
///     "Minimum:
///     At least 40 words."
///     Of the reported groups with a paragraph of 12 to 15 words only 60 percent were right,
///     and 93 percent of those where every paragraph had 40 or more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MINIMUM_PASSAGE_WORDS = 40;
/// ```
pub const MINIMUM_PASSAGE_WORDS: usize = 40;

/// What:
///     One passage with its inclusive source line numbers and normalized text.
/// Why:
///     The command prints these fields,
///     and tests compare them without reading JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Passage = { startLine: number; endLine: number; text: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Passage {
    /// First line of the paragraph or list item in the source file,
    /// counted from 1.
    pub start_line: usize,
    /// Last line that holds text of the passage in the source file,
    /// counted from 1.
    pub end_line: usize,
    /// Passage text with its lines joined by single spaces,
    /// surrounding whitespace removed and mail addresses replaced by a stand-in.
    pub text: String,
}

/// What:
///     One passage that is still being read.
/// Why:
///     A block's text arrives in several events before its end event gives the final line,
///     so the partially built passage lives on the parser stack.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenPassage = { startOffset: number; lastContentEnd: number; text: string };
/// ```
struct OpenPassage {
    /// Byte offset of the block's opening token in the source.
    start_offset: usize,
    /// Byte offset just past the last accepted text or line-break event.
    last_content_end: usize,
    /// Text collected so far,
    /// before whitespace normalization.
    text: String,
}

/// What:
///     One open parser tag on the stack.
///     Its siblings are open passages and tags such as emphasis and links that hold no passage of their own.
/// Why:
///     We need to know whether an outer block is ignored,
///     and which open passage should collect text events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Frame = { kind: 'passage'; passage: OpenPassage } | { kind: 'other' } | { kind: 'ignored' };
/// ```
enum Frame {
    /// An open paragraph or list item collecting text.
    Passage {
        /// The open passage whose text this frame collects.
        passage: OpenPassage,
    },
    /// An open tag that neither collects text itself nor hides its children.
    Other,
    /// An open heading,
    /// code block,
    /// HTML block,
    /// metadata block or table whose content is not a passage.
    Ignored,
}

/// What:
///     The parser flags that match the Markdown this repository writes.
/// Why:
///     Tables,
///     strikethrough,
///     task lists,
///     footnotes and both front matter forms must parse as blocks rather than becoming ordinary paragraph text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPTIONS = Options.ENABLE_GFM | Options.ENABLE_TABLES | Options.ENABLE_STRIKETHROUGH
///   | Options.ENABLE_TASKLISTS | Options.ENABLE_FOOTNOTES
///   | Options.ENABLE_YAML_STYLE_METADATA_BLOCKS | Options.ENABLE_PLUSES_DELIMITED_METADATA_BLOCKS;
/// ```
pub(crate) fn parser_options() -> Options {
    // `|` combines the bit flags into one option set.
    return Options::ENABLE_GFM
        | Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS
        | Options::ENABLE_PLUSES_DELIMITED_METADATA_BLOCKS;
}

/// What:
///     Whether a block tag's whole content is left out of passages.
/// Why:
///     Headings,
///     fenced and indented code,
///     HTML blocks,
///     front matter and tables are named as non-passages,
///     and their inner text events must not reach an enclosing paragraph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tagIsIgnored(tag: Tag): boolean
/// ```
fn tag_is_ignored(tag: &Tag<'_>) -> bool {
    // `matches!` checks the tag's variant without opening a long match expression.
    return matches!(
        tag,
        Tag::Heading { .. }
            | Tag::CodeBlock(_)
            | Tag::HtmlBlock
            | Tag::MetadataBlock(_)
            | Tag::Table(_)
            | Tag::TableHead
            | Tag::TableRow
            | Tag::TableCell
    );
}

/// What:
///     The line starts of a source file,
///     used to turn byte offsets into 1-based line numbers.
/// Why:
///     One linear scan per file makes every passage's line lookup binary search instead of a repeated count from the start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineStartsOf(source: string): number[]
/// ```
pub(crate) fn line_starts_of(source: &str) -> Vec<usize> {
    // Starting at byte 0 makes line 1 exist even for an empty file.
    let mut starts: Vec<usize> = vec![0];
    // `bytes().enumerate()` gives each byte with its offset.
    for (index, byte) in source.bytes().enumerate() {
        // LF and a lone CR each end one source line; CRLF ends at its LF.
        if byte == b'\n' || (byte == b'\r' && source.as_bytes().get(index + 1) != Some(&b'\n')) {
            starts.push(index + 1);
        }
    }
    return starts;
}

/// What:
///     The 1-based line number of a byte offset in a source file.
/// Why:
///     Passage records carry lines,
///     not offsets,
///     and line numbers let a reader find the passage in an editor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lineNumberAt(starts: number[], offset: number): number
/// ```
pub(crate) fn line_number_at(
    starts: &[usize],
    offset: usize,
) -> usize {
    // `partition_point` counts how many line starts are at or before the offset.
    return starts.partition_point(|start| return *start <= offset);
}

/// What:
///     Joins collected text fragments and collapses every run of whitespace to one space.
/// Why:
///     This repository breaks prose lines at every clause,
///     and the comparison needs one text per passage rather than the source line breaks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normalizedText(raw: string): string {
///   return raw.split(/\s+/).filter((word) => word.length > 0).join(' ');
/// }
/// ```
pub(crate) fn normalized_text(raw: &str) -> String {
    // `split_whitespace` yields every non-whitespace word and drops empty pieces.
    let words: Vec<&str> = raw.split_whitespace().collect();
    // `join` puts one space between the words.
    return words.join(" ");
}

/// What:
///     Turns one open passage into a finished `Passage` when it holds enough words.
/// Why:
///     The command leaves out short fragments,
///     and this is the one place that applies the named minimum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishPassage(passage: OpenPassage, source: string, starts: number[], minimumWords: number): Passage | undefined
/// ```
fn finish_passage(
    passage: OpenPassage,
    source: &str,
    starts: &[usize],
    minimum_words: usize,
) -> Option<Passage> {
    let text: String = without_addresses(normalized_text(passage.text.as_str()).as_str());
    // `split_whitespace().count()` counts the words of the already normalized text.
    let word_count: usize = text.split_whitespace().count();
    if text.is_empty() || word_count < minimum_words {
        return None;
    }
    let start_line: usize = line_number_at(starts, passage.start_offset);
    // The last accepted content byte is one before the exclusive end offset.
    let last_byte: usize = passage
        .last_content_end
        .saturating_sub(1)
        .min(source.len().saturating_sub(1));
    let end_line: usize = line_number_at(starts, last_byte);
    // `Some(...)` wraps the finished passage as the present case of Option.
    return Some(Passage {
        start_line,
        end_line,
        text,
    });
}

/// What:
///     Appends one text fragment to the nearest open passage.
/// Why:
///     Inline tags such as emphasis and links sit between the event and the paragraph or list item that owns the text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appendText(frames: Frame[], text: string, range: { start: number; end: number }): void
/// ```
fn append_text(
    frames: &mut [Frame],
    text: &str,
    range: &Range<usize>,
) {
    // `iter_mut().rev()` walks from the innermost open tag outward.
    for frame in frames.iter_mut().rev() {
        // An ignored frame stops the walk, though callers already check it before appending.
        if matches!(frame, Frame::Ignored) {
            return;
        }
        // `if let` binds the open passage and lets us change its text in place.
        if let Frame::Passage {
            passage,
        } = frame
        {
            // The first text after a block inside the item starts a new passage, which begins where that text does.
            if passage.text.trim().is_empty() {
                passage.start_offset = range.start;
            }
            passage.text.push_str(text);
            passage.last_content_end = range.end;
            return;
        }
    }
}

/// What:
///     Says whether a tag opens a block that can stand inside a list item.
///     Its siblings are the tags inside a sentence,
///     such as emphasis and links.
/// Why:
///     Such a block ends the text before it,
///     while a link in the middle of a sentence does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endsTheTextBefore(tag: Tag): boolean
/// ```
fn ends_the_text_before(tag: &Tag<'_>) -> bool {
    // `matches!` is true when the tag is one of the listed kinds; `{ .. }` and `(..)` ignore what the kind carries.
    return matches!(
        tag,
        Tag::Paragraph
            | Tag::Heading { .. }
            | Tag::BlockQuote(..)
            | Tag::CodeBlock(..)
            | Tag::HtmlBlock
            | Tag::List(..)
            | Tag::Table(..)
    );
}

/// What:
///     Takes the text a list item has collected so far out of its open passage,
///     and leaves that passage empty for text that follows.
/// Why:
///     In an item without blank lines the parser reports the text before and after a code block without any mark
///     between them,
///     so the tool has to end the first text itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeTextSoFar(frames: Frame[]): OpenPassage | undefined
/// ```
fn take_text_so_far(frames: &mut [Frame]) -> Option<OpenPassage> {
    // `last_mut()` lends the innermost open tag so that it can be changed;
    // `let ... else` leaves the function when that tag collects no text.
    let Some(Frame::Passage {
        passage,
    }) = frames.last_mut()
    else {
        return None;
    };
    if passage.text.trim().is_empty() {
        return None;
    }
    // `std::mem::take` moves the text out and puts an empty `String` in its place, without copying it.
    let text: String = std::mem::take(&mut passage.text);
    return Some(OpenPassage {
        start_offset: passage.start_offset,
        last_content_end: passage.last_content_end,
        text,
    });
}

/// What:
///     Extracts every passage of one Markdown document that holds at least `MINIMUM_PASSAGE_WORDS` words.
/// Why:
///     The passage list and the later comparison both need the same paragraphs and list items in source order,
///     and their filter keeps the owner's threshold of 40 words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function passagesOfMarkdown(source: string): Passage[] {
///   return passagesOfMarkdownWithMinimumWords(source, MINIMUM_PASSAGE_WORDS);
/// }
/// ```
pub fn passages_of_markdown(source: &str) -> Vec<Passage> {
    // What:     `passages_of_markdown_with_minimum_words` is the sibling extractor that takes the minimum as a parameter.
    // Why:      Calling it with the named default keeps this caller's behavior unchanged while places can ask for 12 words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return passagesOfMarkdownWithMinimumWords(source, MINIMUM_PASSAGE_WORDS);
    // ```
    return passages_of_markdown_with_minimum_words(source, MINIMUM_PASSAGE_WORDS);
}

/// What:
///     Extracts every passage of one Markdown document that holds at least `minimum_words` words.
///     `minimum_words` is a `usize`,
///     the pointer-sized unsigned integer,
///     the sibling of `u32` and `u64`,
///     and it matches the count returned by `split_whitespace().count()`.
/// Why:
///     Places need paragraphs from 12 words up,
///     while the existing passage list keeps the 40-word default;
///     one body serves both callers so their extraction rules cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function passagesOfMarkdownWithMinimumWords(source: string, minimumWords: number): Passage[]
/// ```
pub fn passages_of_markdown_with_minimum_words(
    source: &str,
    minimum_words: usize,
) -> Vec<Passage> {
    let starts: Vec<usize> = line_starts_of(source);
    // `Vec::new()` makes an empty growable list of passages paired with their source start offsets.
    let mut found: Vec<(usize, Passage)> = Vec::new();
    // `Vec::new()` also makes the empty parser tag stack.
    let mut frames: Vec<Frame> = Vec::new();
    // `Parser::new_ext` builds the event parser with the repository's Markdown options.
    let parser = Parser::new_ext(source, parser_options());
    // `into_offset_iter` pairs each event with its source byte range.
    for (event, range) in parser.into_offset_iter() {
        // `match` handles each event kind.
        match event {
            Event::Start(tag) => {
                // A tag inside an ignored block stays ignored.
                let parent_ignored: bool = matches!(frames.last(), Some(Frame::Ignored));
                // A block inside a tight item ends the text that stands before it in that item.
                if ends_the_text_before(&tag)
                    && let Some(earlier) = take_text_so_far(frames.as_mut_slice())
                {
                    let start_offset: usize = earlier.start_offset;
                    if let Some(finished) =
                        finish_passage(earlier, source, starts.as_slice(), minimum_words)
                    {
                        found.push((start_offset, finished));
                    }
                }
                if parent_ignored || tag_is_ignored(&tag) {
                    frames.push(Frame::Ignored);
                    continue;
                }
                // `match` on the tag decides whether this block opens a passage.
                match tag {
                    Tag::Item => {
                        // A tight list item's text stands in no paragraph,
                        // so the item itself collects that text,
                        // one passage for each stretch between blocks.
                        frames.push(Frame::Passage {
                            passage: OpenPassage {
                                start_offset: range.start,
                                last_content_end: range.start,
                                // `String::new()` creates empty owned text for this passage.
                                text: String::new(),
                            },
                        });
                    }
                    Tag::Paragraph => {
                        // Every paragraph is its own passage,
                        // whether it stands inside a list item or not,
                        // so two paragraphs of one item never glue their text together.
                        frames.push(Frame::Passage {
                            passage: OpenPassage {
                                start_offset: range.start,
                                last_content_end: range.start,
                                // `String::new()` gives this paragraph its own text buffer.
                                text: String::new(),
                            },
                        });
                    }
                    _ => frames.push(Frame::Other),
                }
            }
            Event::End(_) => {
                // The parser guarantees balanced start and end events, so a pop always has a matching frame.
                let Some(frame) = frames.pop() else {
                    continue;
                };
                // Only an open passage produces output when its block ends.
                if let Frame::Passage {
                    passage,
                } = frame
                {
                    // A parent list item ends after its nested items, so keep its start offset to restore source order.
                    let start_offset: usize = passage.start_offset;
                    if let Some(finished) =
                        finish_passage(passage, source, starts.as_slice(), minimum_words)
                    {
                        found.push((start_offset, finished));
                    }
                }
            }
            Event::Text(text) => {
                if !matches!(frames.last(), Some(Frame::Ignored)) {
                    append_text(frames.as_mut_slice(), text.as_ref(), &range);
                }
            }
            Event::Code(code) => {
                if !matches!(frames.last(), Some(Frame::Ignored)) {
                    append_text(frames.as_mut_slice(), code.as_ref(), &range);
                }
            }
            Event::SoftBreak | Event::HardBreak => {
                if !matches!(frames.last(), Some(Frame::Ignored)) {
                    append_text(frames.as_mut_slice(), " ", &range);
                }
            }
            Event::InlineHtml(_) => {
                // Inline HTML tags and comments are not prose; a space keeps words on either side apart.
                if !matches!(frames.last(), Some(Frame::Ignored)) {
                    append_text(frames.as_mut_slice(), " ", &range);
                }
            }
            Event::FootnoteReference(_) | Event::Rule | Event::TaskListMarker(_) => {}
            Event::Html(_) | Event::InlineMath(_) | Event::DisplayMath(_) => {}
        }
    }
    // `sort_by_key` puts a parent item before its nested items, matching the order a reader sees in the source.
    found.sort_by_key(|entry| return entry.0);
    return found.into_iter().map(|entry| return entry.1).collect();
}

/// What:
///     The unit controls of passage extraction.
/// Why:
///     They check each Markdown block kind and the text rules without building a Git fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // passages.test.ts
/// ```
#[cfg(test)]
#[path = "passages_tests.rs"]
mod tests;
